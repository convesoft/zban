//! `VER-CLI`: an issue whose hand-written file names itself as parent is not
//! its own child in `child_counts` (`DES-CLI`), and the result of a `create`
//! or `update` describes the project as written: it matches the fields it
//! shares with the issue in a `show` that follows, for ordinary issues and
//! for self-references alike. Every request goes through the real binary and
//! the MCP server. The tools refuse to write a self-reference, so the fixture
//! files are hand-written.

mod common;

use common::mcp::Client;
use common::{stderr, temp_dir, write_files, zban};
use serde_json::{Value, json};
use tempfile::TempDir;

const CONFIG: &str = "format_version = 1\nprefix = \"zb\"\n";

/// An open task that names itself as parent.
const SELF_PARENTED: &str = "zb-ssssss";
/// A closed child of `SELF_PARENTED`, in the archive.
const CHILD: &str = "zb-cccccc";
/// A closed task that names itself as blocker, in the archive.
const SELF_BLOCKED: &str = "zb-bbbbbb";
/// An ordinary open task under `PARENT`, with a closed child and a tag.
const TASK: &str = "zb-kkkkkk";
/// An open epic, the first parent of `TASK`.
const PARENT: &str = "zb-pppppp";
/// Another open epic.
const OTHER_PARENT: &str = "zb-qqqqqq";
/// An open task that can block `TASK`.
const BLOCKER: &str = "zb-mmmmmm";
/// An open task that stores a `related` link to `TASK`.
const RELATED: &str = "zb-rrrrrr";

fn fixture() -> TempDir {
    let dir = temp_dir();
    write_files(
        dir.path(),
        &[
            (".zban/config.toml", CONFIG),
            (
                ".zban/zb-ssssss.md",
                "---\ntitle: Own parent\nstatus: todo\ntype: task\nparent: zb-ssssss\n\
                 created_at: 2026-01-01T00:00:01Z\n---\n",
            ),
            (
                ".zban/archive/zb-cccccc.md",
                "---\ntitle: Closed child\nstatus: done\ntype: task\nparent: zb-ssssss\n\
                 created_at: 2026-01-01T00:00:02Z\nclosed_at: 2026-01-02T00:00:00Z\n---\n",
            ),
            (
                ".zban/archive/zb-bbbbbb.md",
                "---\ntitle: Own blocker\nstatus: done\ntype: task\nblocked_by:\n  - zb-bbbbbb\n\
                 created_at: 2026-01-01T00:00:03Z\nclosed_at: 2026-01-02T00:00:00Z\n---\n",
            ),
            (
                ".zban/zb-kkkkkk.md",
                "---\ntitle: Ordinary task\nstatus: todo\ntype: task\ntags:\n  - old\n\
                 parent: zb-pppppp\ncreated_at: 2026-01-01T00:00:04Z\n---\n\n- [x] Step\n",
            ),
            (
                ".zban/archive/zb-jjjjjj.md",
                "---\ntitle: Closed child of the task\nstatus: done\ntype: task\n\
                 parent: zb-kkkkkk\ncreated_at: 2026-01-01T00:00:05Z\n\
                 closed_at: 2026-01-02T00:00:00Z\n---\n",
            ),
            (
                ".zban/zb-pppppp.md",
                "---\ntitle: Parent\nstatus: todo\ntype: epic\n\
                 created_at: 2026-01-01T00:00:06Z\n---\n",
            ),
            (
                ".zban/zb-qqqqqq.md",
                "---\ntitle: Other parent\nstatus: todo\ntype: epic\n\
                 created_at: 2026-01-01T00:00:07Z\n---\n",
            ),
            (
                ".zban/zb-mmmmmm.md",
                "---\ntitle: Blocker\nstatus: todo\ntype: task\n\
                 created_at: 2026-01-01T00:00:08Z\n---\n",
            ),
            (
                ".zban/zb-rrrrrr.md",
                "---\ntitle: Related\nstatus: todo\ntype: task\nrelated:\n  - zb-kkkkkk\n\
                 created_at: 2026-01-01T00:00:09Z\n---\n",
            ),
        ],
    );
    dir
}

/// The two ways to send a request: the real binary and the MCP server.
enum Surface {
    Cli(TempDir),
    /// The client comes first, so the server stops before the fixture goes.
    Mcp {
        client: Client,
        _dir: TempDir,
    },
}

impl Surface {
    fn cli() -> Self {
        Self::Cli(fixture())
    }

    fn mcp() -> Self {
        let dir = fixture();
        let client = Client::start(dir.path(), &[]);
        Self::Mcp { client, _dir: dir }
    }

    /// Runs a successful request, given as command-line arguments and as
    /// the equivalent MCP tool call, and returns its document.
    fn run(&mut self, args: &[&str], tool: &str, arguments: Value) -> Value {
        match self {
            Self::Cli(dir) => {
                let output = zban(dir.path(), &[&["--json"], args].concat());
                assert!(output.status.success(), "{args:?}: {}", stderr(&output));
                serde_json::from_slice(&output.stdout).unwrap()
            }
            Self::Mcp { client, .. } => {
                let called = client.call(tool, arguments);
                assert!(!called.is_error, "{tool}: {called:?}");
                called.document
            }
        }
    }

    /// The issue `id` as `show` returns it.
    fn show(&mut self, id: &str) -> Value {
        let shown = self.run(&["show", id], "show_issues", json!({"ids": [id]}));
        shown["issues"][0].clone()
    }

    /// The issue `id` as `list --all` returns it.
    fn listed(&mut self, id: &str) -> Value {
        let listed = self.run(&["list", "--all"], "list_issues", json!({"all": true}));
        let issues = listed["issues"].as_array().unwrap();
        issues
            .iter()
            .find(|issue| issue["id"] == id)
            .unwrap()
            .clone()
    }

    /// Runs a mutation and checks that its result matches the fields it
    /// shares with the issue in a `show` that follows. Returns the result.
    fn mutate(&mut self, args: &[&str], tool: &str, arguments: Value) -> Value {
        let result = self.run(args, tool, arguments);
        let mut shown = self.show(result["id"].as_str().unwrap());
        let detail = shown.as_object_mut().unwrap();
        for key in [
            "body",
            "handoff",
            "children",
            "blocks",
            "related_from",
            "discovered",
        ] {
            detail.remove(key);
        }
        assert_eq!(
            result, shown,
            "{args:?}: the result is not the written state"
        );
        result
    }

    fn finish(self) {
        if let Self::Mcp { client, .. } = self {
            assert!(client.finish().success());
        }
    }
}

fn surfaces() -> [Surface; 2] {
    [Surface::cli(), Surface::mcp()]
}

/// `list` and `show` count the closed child but not the issue itself.
// @mara implements VER-CLI
#[test]
fn a_self_parented_issue_is_not_its_own_child() {
    let counts = json!({"closed": 1, "total": 1});
    for mut surface in surfaces() {
        let shown = surface.show(SELF_PARENTED);
        assert_eq!(shown["child_counts"], counts, "{shown}");
        // `show` still lists what the files say, in listing order.
        assert_eq!(shown["children"], json!([SELF_PARENTED, CHILD]), "{shown}");
        assert_eq!(surface.listed(SELF_PARENTED)["child_counts"], counts);
        surface.finish();
    }
}

/// Closing, reopening and detaching a self-parented issue, and creating a
/// child under it, each return the written state.
// @mara implements VER-CLI
#[test]
fn mutations_of_a_self_parented_issue_return_the_written_state() {
    for mut surface in surfaces() {
        let closed = surface.mutate(
            &["update", SELF_PARENTED, "--status", "done"],
            "update_issue",
            json!({"id": SELF_PARENTED, "status": "done"}),
        );
        assert_eq!(closed["child_counts"], json!({"closed": 1, "total": 1}));
        surface.mutate(
            &["update", SELF_PARENTED, "--status", "todo"],
            "update_issue",
            json!({"id": SELF_PARENTED, "status": "todo"}),
        );
        let created = surface.mutate(
            &["create", "New child", "--parent", SELF_PARENTED],
            "create_issue",
            json!({"title": "New child", "parent": SELF_PARENTED}),
        );
        assert_eq!(created["ready"], json!(true), "{created}");
        let detached = surface.mutate(
            &["update", SELF_PARENTED, "--no-parent"],
            "update_issue",
            json!({"id": SELF_PARENTED, "no_parent": true}),
        );
        assert_eq!(detached["parent"], Value::Null);
        assert_eq!(detached["child_counts"], json!({"closed": 1, "total": 2}));
        surface.finish();
    }
}

/// Reopening an issue that names itself as blocker makes it blocked by
/// itself, and closing it again lifts that, in the result as in `show`.
// @mara implements VER-CLI
#[test]
fn mutations_of_a_self_blocked_issue_return_the_written_state() {
    for mut surface in surfaces() {
        let reopened = surface.mutate(
            &["update", SELF_BLOCKED, "--status", "todo"],
            "update_issue",
            json!({"id": SELF_BLOCKED, "status": "todo"}),
        );
        assert_eq!(reopened["ready"], json!(false), "{reopened}");
        let reasons = json!([format!("blocked_by:{SELF_BLOCKED}")]);
        assert_eq!(reopened["not_ready"], reasons);
        let closed = surface.mutate(
            &["update", SELF_BLOCKED, "--status", "done"],
            "update_issue",
            json!({"id": SELF_BLOCKED, "status": "done"}),
        );
        assert_eq!(closed["not_ready"], json!(["status"]), "{closed}");
        surface.finish();
    }
}

/// Each ordinary update, run in turn on both surfaces, returns the written
/// state: the result's fields equal those of a following `show`.
// @mara implements VER-CLI
#[test]
fn ordinary_updates_return_the_written_state() {
    let cases: Vec<(&[&str], Value)> = vec![
        (&["--status", "done"], json!({"status": "done"})),
        (&["--status", "todo"], json!({"status": "todo"})),
        (&["--status", "cancelled"], json!({"status": "cancelled"})),
        (&["--status", "todo"], json!({"status": "todo"})),
        (&["--parent", OTHER_PARENT], json!({"parent": OTHER_PARENT})),
        (
            &["--add-blocked-by", BLOCKER],
            json!({"add_blocked_by": [BLOCKER]}),
        ),
        (
            &["--remove-related", RELATED, "--append", "Unlinked."],
            json!({"remove_related": [RELATED], "append": "Unlinked."}),
        ),
        (
            &["--add-tag", "new", "--remove-tag", "old"],
            json!({"add_tag": ["new"], "remove_tag": ["old"]}),
        ),
        (&["--title", "Renamed"], json!({"title": "Renamed"})),
        (&["--priority", "high"], json!({"priority": "high"})),
        (
            &["--body", "- [x] Rewritten"],
            json!({"body": "- [x] Rewritten"}),
        ),
        (&[], json!({})),
    ];
    for mut surface in surfaces() {
        let first = surface.show(TASK);
        assert_eq!(first["parent"], PARENT, "{first}");
        assert_eq!(first["related_from"], json!([RELATED]), "{first}");
        for (options, mut arguments) in cases.clone() {
            arguments["id"] = json!(TASK);
            let args = [&["update", TASK], options].concat();
            let result = surface.mutate(&args, "update_issue", arguments);
            assert_eq!(result["child_counts"], json!({"closed": 1, "total": 1}));
        }
        let last = surface.show(TASK);
        assert_eq!(last["related_from"], json!([]), "{last}");
        assert_eq!(last["not_ready"], json!([format!("blocked_by:{BLOCKER}")]));
        surface.finish();
    }
}
