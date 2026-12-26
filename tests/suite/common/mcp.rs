//! A minimal MCP client for the integration tests. It starts `zban mcp` from
//! the executable under test and speaks the MCP stdio transport to it:
//! JSON-RPC messages, one per line, after the `initialize` handshake. It also
//! holds the fixture of the parity tests in `tests/suite/mcp.rs`, which compare both surfaces.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Instant;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::{
    CONFIG, DEADLINE, exit_status_by, kill, stderr, temp_dir, write_files, zban, zban_bin,
};

pub struct Client {
    child: Child,
    /// The messages to write to the server, written on another thread so
    /// that a server that stops reading cannot block a request beyond
    /// [`DEADLINE`]. Dropping it closes the server's input.
    messages: Option<Sender<String>>,
    /// The lines the server writes, read on another thread so that a wait
    /// for them can end at [`DEADLINE`]. It disconnects when the server
    /// closes its output.
    lines: Receiver<String>,
    next_id: u64,
    /// The result of `initialize`.
    pub initialized: Value,
}

/// The result of a tool call.
#[derive(Debug)]
pub struct Called {
    pub is_error: bool,
    /// The structured content.
    pub document: Value,
    /// The text content.
    pub text: String,
}

impl Client {
    /// Starts `zban [args] mcp` in `dir` and initializes the session.
    pub fn start(dir: &Path, args: &[&str]) -> Self {
        let mut child = Command::new(zban_bin())
            .current_dir(dir)
            .args(args)
            .arg("mcp")
            .env_remove("ZBAN_TEST_PAUSE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("zban mcp starts");
        let mut stdin = child.stdin.take().unwrap();
        let (messages, to_write) = mpsc::channel::<String>();
        thread::spawn(move || {
            for message in to_write {
                if writeln!(stdin, "{message}")
                    .and_then(|()| stdin.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            loop {
                let mut line = String::new();
                match stdout.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        if sender.send(line).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        let mut client = Self {
            child,
            messages: Some(messages),
            lines,
            next_id: 0,
            initialized: Value::Null,
        };
        client.initialized = client.request(
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "zban-tests", "version": "0"},
            }),
        );
        client.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        client
    }

    /// The server's instructions.
    pub fn instructions(&self) -> &str {
        self.initialized["instructions"]
            .as_str()
            .expect("the server sends instructions")
    }

    /// Hands `message` to the writing thread. A server that cannot take it
    /// fails the wait for its response instead.
    fn send(&mut self, message: &Value) {
        let messages = self.messages.as_ref().expect("the session is open");
        let _ = messages.send(message.to_string());
    }

    /// Sends a request and returns its response: `Ok` with the result, or
    /// `Err` with the JSON-RPC error.
    pub fn try_request(&mut self, method: &str, params: Value) -> Result<Value, Value> {
        self.next_id += 1;
        let id = self.next_id;
        let deadline = Instant::now() + DEADLINE;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let line = match self
                .lines
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(line) => line,
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("the server closed its output during {method}")
                }
                Err(RecvTimeoutError::Timeout) => {
                    kill(&mut self.child);
                    panic!(
                        "the server did not answer {method} within {DEADLINE:?}, so it was killed"
                    );
                }
            };
            let message: Value = serde_json::from_str(&line)
                .unwrap_or_else(|error| panic!("not JSON-RPC: {error}: {line:?}"));
            if message.get("method").is_some() || message["id"] != json!(id) {
                continue; // a notification or a request from the server
            }
            return match message.get("error") {
                Some(error) => Err(error.clone()),
                None => Ok(message["result"].clone()),
            };
        }
    }

    pub fn request(&mut self, method: &str, params: Value) -> Value {
        self.try_request(method, params)
            .unwrap_or_else(|error| panic!("{method} failed: {error}"))
    }

    /// The tools the server lists.
    pub fn tools(&mut self) -> Vec<Value> {
        let listed = self.request("tools/list", json!({}));
        assert!(listed.get("nextCursor").is_none(), "{listed}");
        listed["tools"].as_array().unwrap().clone()
    }

    /// Calls a tool and checks that its text content carries the same JSON
    /// document as its structured content.
    pub fn call(&mut self, tool: &str, arguments: Value) -> Called {
        let result = self.request("tools/call", json!({"name": tool, "arguments": arguments}));
        let content = result["content"].as_array().unwrap();
        assert_eq!(content.len(), 1, "{result}");
        assert_eq!(content[0]["type"], "text", "{result}");
        let text = content[0]["text"].as_str().unwrap().to_owned();
        let document = result["structuredContent"].clone();
        assert_eq!(
            serde_json::from_str::<Value>(&text).unwrap(),
            document,
            "{tool}: the text and the structured content differ"
        );
        Called {
            is_error: result["isError"] == json!(true),
            document,
            text,
        }
    }

    /// Closes the session and waits for the server to exit.
    pub fn finish(mut self) -> ExitStatus {
        self.end().unwrap_or_else(|| {
            panic!(
                "the server did not exit within {DEADLINE:?} of the session's end, so it was killed"
            )
        })
    }

    /// Closes the session and waits for the server to exit. Kills it and
    /// returns `None` when it has not exited within [`DEADLINE`].
    fn end(&mut self) -> Option<ExitStatus> {
        self.messages = None;
        let deadline = Instant::now() + DEADLINE;
        // The server closes its output when it exits.
        while let Ok(_unread) = self
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {}
        let status = exit_status_by(&mut self.child, deadline);
        if status.is_none() {
            kill(&mut self.child);
        }
        status
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // A drop while a failed test unwinds only ends the server: a second
        // panic would abort the test run.
        if self.end().is_none() && !thread::panicking() {
            panic!(
                "the server did not exit within {DEADLINE:?} of the session's end, so it was killed"
            );
        }
    }
}

pub const A: &str = "zb-aaaaaa"; // low task, blocks B
pub const B: &str = "zb-bbbbbb"; // task with an unchecked item, blocked by A
pub const E: &str = "zb-eeeeee"; // epic

/// Writes the project of the IDs above into `root`.
pub fn fixture(root: &Path) {
    write_files(
        root,
        &[
            (".zban/config.toml", CONFIG),
            (
                ".zban/zb-aaaaaa.md",
                "---\ntitle: Existing task\nstatus: todo\ntype: task\npriority: low\n\
                 created_at: 2026-01-01T00:00:01Z\n---\n",
            ),
            (
                ".zban/zb-bbbbbb.md",
                "---\ntitle: Blocked task\nstatus: in-progress\ntype: task\nblocked_by:\n  - zb-aaaaaa\n\
                 created_at: 2026-01-01T00:00:02Z\n---\n\n- [ ] Step\n",
            ),
            (
                ".zban/zb-eeeeee.md",
                "---\ntitle: Epic\nstatus: todo\ntype: epic\ncreated_at: 2026-01-01T00:00:03Z\n---\n",
            ),
        ],
    );
}

/// The same fixture twice: one project for the command line and one for an
/// MCP server started in it.
pub struct Surfaces {
    /// The root of the project for the command line.
    pub cli: PathBuf,
    /// The root of the project of the MCP server.
    pub mcp: PathBuf,
    pub client: Client,
    /// The IDs of the issues created in both projects, as (CLI, MCP).
    created: Vec<(String, String)>,
    /// The directories of both projects. Fields drop in order, so these are
    /// deleted after `client` has waited for the server to exit.
    _dirs: [TempDir; 2],
}

impl Surfaces {
    pub fn new() -> Self {
        let dirs = [temp_dir(), temp_dir()];
        let [cli, mcp] = dirs.each_ref().map(|dir| dir.path().to_owned());
        fixture(&cli);
        fixture(&mcp);
        let client = Client::start(&mcp, &[]);
        Self {
            cli,
            mcp,
            client,
            created: Vec::new(),
            _dirs: dirs,
        }
    }

    /// Runs `args` with `--json` and the tool call with `arguments`, which
    /// name created issues by their CLI IDs, and checks that both give the
    /// same document. Returns the CLI's exit status and document.
    pub fn both(&mut self, args: &[&str], tool: &str, arguments: Value) -> (i32, Value) {
        let output = zban(&self.cli, &[&["--json"], args].concat());
        let status = output.status.code().unwrap();
        let document: Value = serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|error| panic!("{args:?}: {error}: {}", stderr(&output)));

        let mut arguments = arguments.to_string();
        for (cli, mcp) in &self.created {
            arguments = arguments
                .replace(cli.as_str(), mcp)
                .replace(&cli.to_uppercase(), &mcp.to_uppercase());
        }
        let called = self
            .client
            .call(tool, serde_json::from_str(&arguments).unwrap());
        // Only failures are tool errors, not a check that finds errors.
        let failed = document.get("error").is_some();
        assert_eq!(called.is_error, failed, "{args:?}: {called:?}");

        if tool == "create_issue" && status == 0 {
            let id = |document: &Value| document["id"].as_str().unwrap().to_owned();
            self.created.push((id(&document), id(&called.document)));
        }
        let mut text = called
            .text
            .replace(self.mcp.to_str().unwrap(), self.cli.to_str().unwrap());
        for (cli, mcp) in &self.created {
            text = text.replace(mcp.as_str(), cli);
        }
        let mut from_mcp: Value = serde_json::from_str(&text).unwrap();
        let mut from_cli = document.clone();
        // Issues created or closed during the test carry their own times.
        unify_times(&mut from_mcp);
        unify_times(&mut from_cli);
        if from_cli["error"]["code"] == "usage" {
            // The command line and MCP parse arguments differently, so only
            // the code is the same.
            assert_eq!(from_mcp["error"]["code"], "usage", "{args:?}: {text}");
        } else {
            assert_eq!(from_mcp, from_cli, "{args:?} and {tool}");
        }
        (status, document)
    }

    /// The CLI ID of the `n`th issue created.
    pub fn created(&self, n: usize) -> String {
        self.created[n].0.clone()
    }
}

/// `value` with every time, including the one in a handoff heading,
/// replaced by `<time>`.
pub fn unify_times(value: &mut Value) {
    match value {
        Value::Object(object) => {
            for (key, value) in object.iter_mut() {
                let time = ["created_at", "closed_at", "written_at", "handoff_at"];
                if time.contains(&key.as_str()) && value.is_string() {
                    *value = json!("<time>");
                } else if let (Value::String(body), "body") = (&mut *value, key.as_str()) {
                    *body = without_handoff_time(body);
                } else {
                    unify_times(value);
                }
            }
        }
        Value::Array(values) => values.iter_mut().for_each(unify_times),
        _ => {}
    }
}

/// `body` with the time in its handoff heading replaced.
fn without_handoff_time(body: &str) -> String {
    match body.split_once("## Handoff (") {
        Some((before, rest)) => {
            let after = &rest[rest.find(')').unwrap()..];
            format!("{before}## Handoff (<time>{after}")
        }
        None => body.to_owned(),
    }
}

/// The error code of a call that must have failed.
pub fn error_code(called: &Called) -> &str {
    assert!(called.is_error, "{called:?}");
    called.document["error"]["code"].as_str().unwrap()
}
