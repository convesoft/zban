//! Helpers shared by the integration tests.

// The tests that pause a write exist only in debug builds.
#![cfg_attr(not(debug_assertions), allow(dead_code))]

use std::collections::BTreeMap;
use std::fs;
use std::io::{ErrorKind, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use tempfile::TempDir;
use zban::{Id, IssueFile, Project};

pub mod cli;
pub mod mcp;

/// The configuration of a project with the default prefix `zb`.
pub const CONFIG: &str = "format_version = 1\nprefix = \"zb\"\n";

/// How long a test waits for one `zban` process to end or for the MCP
/// server to answer. A run that takes longer has hung: the test kills the
/// process and fails, instead of hanging the whole test run.
pub const DEADLINE: Duration = Duration::from_secs(60);

/// A fresh empty directory with a random name, for one test only: the test
/// builds its fixture project in it. It lies under the system's temporary
/// directory, outside any project, and its path is canonical like the
/// absolute paths zban prints (on macOS the temporary directory is reached
/// through a symbolic link). Dropping it deletes the directory, so a test
/// creates it before it starts any `zban` process there, such as an MCP
/// client, which then ends first.
pub fn temp_dir() -> TempDir {
    let base = fs::canonicalize(std::env::temp_dir()).unwrap();
    tempfile::Builder::new()
        .prefix("zban-test-")
        .tempdir_in(base)
        .unwrap()
}

/// Copies this repository's `.zban/` into `root`.
pub fn copy_repository_backlog(root: &Path) {
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(".zban"),
        &root.join(".zban"),
    );
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Writes `files`, given as paths relative to `root` and their content.
pub fn write_files(root: &Path, files: &[(&str, &str)]) {
    for (path, content) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

/// The names of the files directly inside `dir`.
pub fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The executable under test: the one that `ZBAN_BIN` names by absolute path,
/// such as a port to another language, or else the binary of this build. Every
/// test that starts zban gets it here. A `ZBAN_BIN` that names no file fails
/// the test, so that no run tests the wrong executable unnoticed.
pub fn zban_bin() -> PathBuf {
    let Some(named) = std::env::var_os("ZBAN_BIN") else {
        return PathBuf::from(env!("CARGO_BIN_EXE_zban"));
    };
    let path = PathBuf::from(named);
    assert!(
        path.is_absolute() && path.is_file(),
        "ZBAN_BIN must be the absolute path of an existing executable, not {path:?}"
    );
    path
}

fn zban_command(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(zban_bin());
    command.current_dir(dir).args(args).stdin(Stdio::null());
    command
}

/// Runs the executable under test in `dir`, with standard input closed.
pub fn zban(dir: &Path, args: &[&str]) -> Output {
    Running::start(dir, None, args).finish()
}

/// Runs the executable under test in `dir` with `input` on standard input.
pub fn zban_with_input(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut running = Running::spawn(zban_command(dir, args).stdin(Stdio::piped()), None);
    // Written from another thread, so that a `zban` that hangs without
    // reading cannot block the test before the deadline applies.
    let mut stdin = running.child.stdin.take().unwrap();
    let input = input.to_owned();
    let writer = thread::spawn(move || match stdin.write_all(input.as_bytes()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(error),
        _ => Ok(()),
    });
    let output = running.finish();
    writer.join().unwrap().expect("the input is written");
    output
}

/// Dropping the guard kills and reaps the child, even if the test panics.
pub struct Running {
    child: Child,
    marker: Option<PathBuf>,
    command: String,
}

impl Running {
    pub fn start(dir: &Path, pauses: Option<&Path>, args: &[&str]) -> Self {
        Self::spawn(&mut zban_command(dir, args), pauses)
    }

    /// Only tests that supply a pause directory may set the write pause.
    pub fn spawn(command: &mut Command, pauses: Option<&Path>) -> Self {
        match pauses {
            Some(dir) => command.env("ZBAN_TEST_PAUSE", dir),
            None => command.env_remove("ZBAN_TEST_PAUSE"),
        };
        Self {
            command: format!("{command:?}"),
            marker: pauses.map(|dir| dir.join("paused")),
            child: command
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("zban runs"),
        }
    }

    pub fn is_running(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }

    /// Waits for the marker and returns the staged file or move source.
    pub fn paused(&mut self) -> PathBuf {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if let Ok(contents) = fs::read_to_string(self.marker.as_ref().unwrap()) {
                return PathBuf::from(contents);
            }
            assert!(self.is_running(), "zban ended without pausing");
            assert!(Instant::now() < deadline, "zban did not pause");
            thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn resume(&self) {
        fs::remove_file(self.marker.as_ref().unwrap()).unwrap();
    }

    pub fn interrupt(mut self) {
        self.child.kill().unwrap();
        self.finish();
    }

    pub fn finish(self) -> Output {
        self.finish_by(Instant::now() + DEADLINE)
    }

    pub fn finish_by(mut self, deadline: Instant) -> Output {
        output_by(&mut self.child, deadline).unwrap_or_else(|| {
            panic!("{} did not end by the deadline", self.command);
        })
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        kill(&mut self.child);
    }
}

/// The output of `child`, whose standard output and error are piped, once
/// it ends, if it ends by `deadline`.
fn output_by(child: &mut Child, deadline: Instant) -> Option<Output> {
    let stdout = read_to_end(child.stdout.take().unwrap());
    let stderr = read_to_end(child.stderr.take().unwrap());
    // `zban` starts no other process, so its pipes close when it ends.
    let stdout = receive_by(&stdout, deadline)?;
    let stderr = receive_by(&stderr, deadline)?;
    let status = exit_status_by(child, deadline)?;
    Some(Output {
        status,
        stdout,
        stderr,
    })
}

/// Reads all of `pipe` on another thread, and sends what it read.
fn read_to_end(mut pipe: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).expect("the output is read");
        let _ = sender.send(bytes);
    });
    receiver
}

/// The value `receiver` gets by `deadline`, if any.
fn receive_by<T>(receiver: &Receiver<T>, deadline: Instant) -> Option<T> {
    receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()
}

/// The exit status of `child` once it has ended, if it ends by `deadline`.
pub fn exit_status_by(child: &mut Child, deadline: Instant) -> Option<ExitStatus> {
    loop {
        if let Some(status) = child.try_wait().expect("the status is read") {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        thread::sleep(Duration::from_millis(1));
    }
}

/// Ends `child` and waits for it, ignoring a process that already ended.
pub fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Every file under `dir` with its content, by path relative to `dir`,
/// leaving out the directories named in `skip`.
pub fn snapshot(dir: &Path, skip: &[&str]) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(base: &Path, dir: &Path, skip: &[&str], files: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let relative = path.strip_prefix(base).unwrap().to_path_buf();
            if entry.file_type().unwrap().is_dir() {
                if !skip.iter().any(|skipped| relative == Path::new(skipped)) {
                    files.push((relative, Vec::new()));
                    walk(base, &path, skip, files);
                }
            } else {
                files.push((relative, fs::read(&path).unwrap()));
            }
        }
    }
    let mut files = Vec::new();
    walk(dir, dir, skip, &mut files);
    files.sort();
    files
}

/// Updates issue `id` from several `zban` processes at once, each appending
/// its own line with `--json update ID --append -`, in rounds until a run
/// fails with `conflict` because another run replaced the file after its
/// read. Returns that round: each run's line and output. Each process waits
/// for its standard input to end, which starts a round's runs together. Every
/// run must succeed or fail with `conflict`.
pub fn racing_updates(dir: &Path, id: &str) -> Vec<(String, Output)> {
    const RUNS: usize = 8;
    const ROUNDS: usize = 50;
    let args = ["--json", "update", id, "--append", "-"];
    for round in 0..ROUNDS {
        // One deadline for the round's runs, from their start.
        let deadline = Instant::now() + DEADLINE;
        // A failure to start a later run still ends the earlier ones.
        let mut command = zban_command(dir, &args);
        command.stdin(Stdio::piped());
        let mut running: Vec<_> = (0..RUNS)
            .map(|_| Running::spawn(&mut command, None))
            .collect();
        let lines: Vec<_> = (0..RUNS)
            .map(|run| format!("Round {round}, run {run}."))
            .collect();
        let mut inputs: Vec<_> = running
            .iter_mut()
            .map(|run| run.child.stdin.take().unwrap())
            .collect();
        for (input, line) in inputs.iter_mut().zip(&lines) {
            input.write_all(line.as_bytes()).unwrap();
        }
        drop(inputs);
        // On a timeout or any panic, `running` kills and reaps every run of
        // this round.
        let runs: Vec<_> = lines
            .into_iter()
            .zip(running)
            .map(|(line, run)| (line, run.finish_by(deadline)))
            .collect();
        for (line, output) in &runs {
            let code = json_error_code(output);
            assert!(
                output.status.success() || code.as_deref() == Some("conflict"),
                "{line}: {code:?}"
            );
        }
        if runs
            .iter()
            .any(|(_, output)| json_error_code(output).as_deref() == Some("conflict"))
        {
            return runs;
        }
    }
    panic!("no run failed with conflict in {ROUNDS} rounds");
}

/// The code of the JSON error that `output` prints, if it prints one.
pub fn json_error_code(output: &Output) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    value["error"]["code"].as_str().map(str::to_owned)
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

/// A project with [`CONFIG`] and then `files`, given by path relative to
/// the project root, in a directory that lasts as long as the returned
/// [`TempDir`], and its root.
pub fn project<P: AsRef<str>, C: AsRef<str>>(files: &[(P, C)]) -> (TempDir, PathBuf) {
    let dir = temp_dir();
    let root = dir.path().to_owned();
    write_files(&root, &[(".zban/config.toml", CONFIG)]);
    for (path, content) in files {
        write_files(&root, &[(path.as_ref(), content.as_ref())]);
    }
    (dir, root)
}

/// A project with [`CONFIG`] and no issues, as [`project`] makes it.
pub fn empty_project() -> (TempDir, PathBuf) {
    project::<&str, &str>(&[])
}

/// [`project`] opened through the core library.
pub fn library_project(files: &[(&str, &str)]) -> (TempDir, Project) {
    let (dir, root) = project(files);
    let project = Project::open(&root).unwrap();
    (dir, project)
}

/// A hand-written issue file created `second` seconds into 2026, with extra
/// `header` lines and `body`. A closed status gets `closed_at`.
pub fn issue(
    title: &str,
    status: &str,
    kind: &str,
    header: &str,
    second: u32,
    body: &str,
) -> String {
    let closed = if matches!(status, "done" | "cancelled") {
        "closed_at: 2026-02-01T00:00:00Z\n"
    } else {
        ""
    };
    let body = if body.is_empty() {
        String::new()
    } else {
        format!("\n{body}")
    };
    format!(
        "---\ntitle: {title}\nstatus: {status}\ntype: {kind}\n{header}created_at: 2026-01-01T00:00:{second:02}Z\n{closed}---\n{body}"
    )
}

/// A hand-written task titled `Issue` with `status`, extra `header` lines
/// and `body`. A closed status gets `closed_at`.
pub fn file_text(status: &str, header: &str, body: &str) -> String {
    let closed = if matches!(status, "done" | "cancelled") {
        "closed_at: 2026-11-12T08:00:00Z\n"
    } else {
        ""
    };
    let body = if body.is_empty() {
        String::new()
    } else {
        format!("\n{body}")
    };
    format!(
        "---\ntitle: Issue\nstatus: {status}\ntype: task\n{header}created_at: 2026-11-11T20:00:00Z\n{closed}---\n{body}"
    )
}

/// The path of open issue `id`, relative to the project root.
pub fn open(id: &str) -> String {
    format!(".zban/{id}.md")
}

/// The path of archived issue `id`, relative to the project root.
pub fn archived(id: &str) -> String {
    format!(".zban/archive/{id}.md")
}

/// The text of the file at `path`, relative to `root`.
pub fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

/// Every file and directory under `root` with its bytes, by relative path.
pub fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    snapshot(root, &[]).into_iter().collect()
}

/// The current time in whole seconds since the Unix epoch.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// Checks that `time` is a time from `start` to now, written the way issue
/// files hold it. Independent of the library, so that it can judge any
/// executable.
pub fn assert_time_since(time: &str, start: u64) {
    let now = unix_now();
    assert!(
        (start..=now).any(|second| utc(second) == time),
        "{time:?} is not between {} and {}",
        utc(start),
        utc(now)
    );
}

/// `seconds` after the Unix epoch as `YYYY-MM-DDTHH:MM:SSZ`.
fn utc(seconds: u64) -> String {
    let is_leap = |year: u64| {
        year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
    };
    let (mut day, second) = (seconds / 86_400, seconds % 86_400);
    let mut year = 1970;
    while day >= 365 + u64::from(is_leap(year)) {
        day -= 365 + u64::from(is_leap(year));
        year += 1;
    }
    let february = 28 + u64::from(is_leap(year));
    let mut month = 1;
    for days in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30] {
        if day < days {
            break;
        }
        day -= days;
        month += 1;
    }
    format!(
        "{year:04}-{month:02}-{:02}T{:02}:{:02}:{:02}Z",
        day + 1,
        second / 3600,
        second / 60 % 60,
        second % 60
    )
}

/// `value` parsed as an ID with the default prefix.
pub fn id(value: &str) -> Id {
    Id::parse(&Default::default(), value).unwrap()
}

/// The file of issue `id`, loaded through the core library.
pub fn load_one(project: &Project, id: &str) -> IssueFile {
    project
        .load()
        .unwrap()
        .into_iter()
        .find(|file| file.id.as_ref().map(Id::as_str) == Some(id))
        .unwrap_or_else(|| panic!("{id} is loaded"))
}

/// Runs zban with `--json` and returns the exit status and the one JSON
/// document it printed.
pub fn run_json(dir: &Path, args: &[&str]) -> (i32, Value) {
    run_json_with(dir, args, None)
}

/// [`run_json`] with `input`, if any, on standard input.
pub fn run_json_with(dir: &Path, args: &[&str], input: Option<&str>) -> (i32, Value) {
    let args = [&["--json"], args].concat();
    let output = match input {
        Some(input) => zban_with_input(dir, &args, input),
        None => zban(dir, &args),
    };
    document(&args, &output)
}

/// The exit status of a run with `args` and the one JSON document it
/// printed.
pub fn document(args: &[&str], output: &Output) -> (i32, Value) {
    let value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!("{args:?}: {error}: {:?} {}", stdout(output), stderr(output))
    });
    (output.status.code().unwrap(), value)
}

/// Runs a command that must succeed and returns its JSON document.
pub fn ok(dir: &Path, args: &[&str]) -> Value {
    let (status, value) = run_json(dir, args);
    assert_eq!(status, 0, "{args:?}: {value}");
    value
}

/// Runs a command that must fail and returns its error code, after checking
/// the error object and the exit status.
pub fn error_code(dir: &Path, args: &[&str]) -> String {
    let (status, value) = run_json(dir, args);
    error_of(args, status, &value)
}

/// The error code of the document `value` that a run with `args` printed
/// with exit status `status`, after checking the error object and the
/// status.
pub fn error_of(args: &[&str], status: i32, value: &Value) -> String {
    assert_eq!(keys(value), ["error"], "{args:?}: {value}");
    let error = &value["error"];
    assert_eq!(keys(error), ["code", "message"], "{args:?}: {value}");
    assert!(!error["message"].as_str().unwrap().is_empty());
    let code = error["code"].as_str().unwrap().to_owned();
    let expected = if code == "usage" { 2 } else { 1 };
    assert_eq!(status, expected, "{args:?}: {value}");
    code
}

/// The keys of a JSON object, sorted.
pub fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<_> = value
        .as_object()
        .unwrap_or_else(|| panic!("an object: {value}"))
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

/// The IDs of the issues in a `list` or `show` document.
pub fn ids(value: &Value) -> Vec<String> {
    value["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["id"].as_str().unwrap().to_owned())
        .collect()
}

/// The IDs that `list` with `args` prints.
pub fn listed(dir: &Path, args: &[&str]) -> Vec<String> {
    ids(&ok(dir, &[&["list"], args].concat()))
}

/// The one issue `show` prints for `id`.
pub fn shown(dir: &Path, id: &str) -> Value {
    let value = ok(dir, &["show", id]);
    assert_eq!(ids(&value), [id]);
    value["issues"][0].clone()
}

/// Runs `zban check --json` with `args` in `root` and returns its exit
/// status and the one JSON document it prints.
pub fn check_json(root: &Path, args: &[&str]) -> (i32, Value) {
    let output = zban(root, &[&["check", "--json"], args].concat());
    assert_eq!(stderr(&output), "", "check --json {args:?}");
    let document = serde_json::from_slice(&output.stdout).expect("one JSON document");
    (output.status.code().expect("an exit status"), document)
}
