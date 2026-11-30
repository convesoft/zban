//! `VER-CLI` and `VER-SURFACE-PARITY`: a `create` or `update` request with
//! several faults fails with the first fault in the order of `DES-CLI`, the
//! same on the command line and over MCP, and writes nothing.

mod common;

use std::fs;

use common::mcp::Client;
use common::{snapshot, stderr, temp_dir, write_files, zban};
use serde_json::{Value, json};

const CONFIG: &str = "format_version = 1\nprefix = \"zb\"\n";

/// An open task with an unchecked task item, which `done` refuses.
const A: &str = "zb-aaaaaa";
/// An epic with the open child `C`, which closing it refuses.
const E: &str = "zb-eeeeee";
/// A well-formed ID that names no issue.
const UNKNOWN: &str = "zb-000000";

/// Each request with several faults, given to both surfaces, and the error
/// code it must fail with. The comments name the code each request got
/// before values were checked first.
// @mara implements VER-CLI
// @mara implements VER-SURFACE-PARITY
#[test]
fn the_first_fault_in_the_documented_order_wins_on_both_surfaces() {
    let dir = temp_dir();
    write_files(
        dir.path(),
        &[
            (".zban/config.toml", CONFIG),
            (
                ".zban/zb-aaaaaa.md",
                "---\ntitle: Unfinished\nstatus: todo\ntype: task\n\
                 created_at: 2026-01-01T00:00:01Z\n---\n\n- [ ] Step\n",
            ),
            (
                ".zban/zb-eeeeee.md",
                "---\ntitle: Epic\nstatus: todo\ntype: epic\n\
                 created_at: 2026-01-01T00:00:02Z\n---\n",
            ),
            (
                ".zban/zb-cccccc.md",
                "---\ntitle: Open child\nstatus: todo\ntype: task\nparent: zb-eeeeee\n\
                 created_at: 2026-01-01T00:00:03Z\n---\n",
            ),
        ],
    );
    let before = snapshot(dir.path(), &[]);
    let mut client = Client::start(dir.path(), &[]);
    let unfinished_create = json!({"title": "x", "status": "done", "body": "- [ ] x"});
    let with = |extra: Value| {
        let mut arguments = unfinished_create.clone();
        arguments
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        arguments
    };
    let cases: Vec<(&[&str], &str, Value, &str)> = vec![
        // Values come before the issue is looked up.
        (
            &["update", UNKNOWN, "--add-blocked-by", "nonsense"],
            "update_issue",
            json!({"id": UNKNOWN, "add_blocked_by": ["nonsense"]}),
            "invalid_reference",
        ),
        (
            // Was `not_found`.
            &["update", UNKNOWN, "--status", "nope"],
            "update_issue",
            json!({"id": UNKNOWN, "status": "nope"}),
            "invalid_value",
        ),
        (
            &["update", UNKNOWN, "--type", "nope"],
            "update_issue",
            json!({"id": UNKNOWN, "type": "nope"}),
            "invalid_value",
        ),
        (
            &["update", UNKNOWN, "--priority", "nope"],
            "update_issue",
            json!({"id": UNKNOWN, "priority": "nope"}),
            "invalid_value",
        ),
        (
            &["update", UNKNOWN, "--title", ""],
            "update_issue",
            json!({"id": UNKNOWN, "title": ""}),
            "invalid_value",
        ),
        (
            &["update", UNKNOWN, "--add-tag", "Bad Tag"],
            "update_issue",
            json!({"id": UNKNOWN, "add_tag": ["Bad Tag"]}),
            "invalid_value",
        ),
        (
            // Was `not_found`.
            &["update", UNKNOWN, "--remove-tag", "Bad Tag"],
            "update_issue",
            json!({"id": UNKNOWN, "remove_tag": ["Bad Tag"]}),
            "invalid_value",
        ),
        (
            &["update", UNKNOWN, "--remove-tag", "good-tag"],
            "update_issue",
            json!({"id": UNKNOWN, "remove_tag": ["good-tag"]}),
            "not_found",
        ),
        (
            // A malformed ID is not found only once the values pass.
            &["update", "bogus", "--parent", "nonsense"],
            "update_issue",
            json!({"id": "bogus", "parent": "nonsense"}),
            "invalid_reference",
        ),
        (
            &["update", UNKNOWN, "--status", "done"],
            "update_issue",
            json!({"id": UNKNOWN, "status": "done"}),
            "not_found",
        ),
        (
            // Values in the key order: the title before the parent.
            &["update", A, "--title", "", "--parent", "nonsense"],
            "update_issue",
            json!({"id": A, "title": "", "parent": "nonsense"}),
            "invalid_value",
        ),
        // The named issue comes before the body edits and the relations.
        (
            &[
                "update",
                UNKNOWN,
                "--replace-old",
                "absent",
                "--replace-new",
                "x",
                "--add-blocked-by",
                "zb-111111",
            ],
            "update_issue",
            json!({
                "id": UNKNOWN,
                "replace_old": ["absent"],
                "replace_new": ["x"],
                "add_blocked_by": ["zb-111111"],
            }),
            "not_found",
        ),
        // Values, body edits and relations come before the closing rules.
        (
            // Was `unchecked_items`.
            &["update", A, "--type", "nope", "--status", "done"],
            "update_issue",
            json!({"id": A, "type": "nope", "status": "done"}),
            "invalid_value",
        ),
        (
            // Was `unchecked_items`.
            &["update", A, "--priority", "nope", "--status", "done"],
            "update_issue",
            json!({"id": A, "priority": "nope", "status": "done"}),
            "invalid_value",
        ),
        (
            // Was `unchecked_items`.
            &["update", A, "--add-tag", "Bad Tag", "--status", "done"],
            "update_issue",
            json!({"id": A, "add_tag": ["Bad Tag"], "status": "done"}),
            "invalid_value",
        ),
        (
            // Was `unchecked_items`.
            &["update", A, "--remove-tag", "Bad Tag", "--status", "done"],
            "update_issue",
            json!({"id": A, "remove_tag": ["Bad Tag"], "status": "done"}),
            "invalid_value",
        ),
        (
            &["update", A, "--remove-tag", "good-tag", "--status", "done"],
            "update_issue",
            json!({"id": A, "remove_tag": ["good-tag"], "status": "done"}),
            "unchecked_items",
        ),
        (
            // Was `unchecked_items`.
            &["update", A, "--title", "a\nb", "--status", "done"],
            "update_issue",
            json!({"id": A, "title": "a\nb", "status": "done"}),
            "invalid_value",
        ),
        (
            &["update", A, "--add-blocked-by", UNKNOWN, "--status", "done"],
            "update_issue",
            json!({"id": A, "add_blocked_by": [UNKNOWN], "status": "done"}),
            "invalid_reference",
        ),
        (
            &[
                "update",
                A,
                "--replace-old",
                "absent",
                "--replace-new",
                "x",
                "--status",
                "done",
            ],
            "update_issue",
            json!({"id": A, "replace_old": ["absent"], "replace_new": ["x"], "status": "done"}),
            "text_not_found",
        ),
        (
            &["update", A, "--status", "done"],
            "update_issue",
            json!({"id": A, "status": "done"}),
            "unchecked_items",
        ),
        (
            // Was `open_children`.
            &["update", E, "--priority", "nope", "--status", "cancelled"],
            "update_issue",
            json!({"id": E, "priority": "nope", "status": "cancelled"}),
            "invalid_value",
        ),
        (
            &["update", E, "--status", "cancelled"],
            "update_issue",
            json!({"id": E, "status": "cancelled"}),
            "open_children",
        ),
        (
            // Was `unchecked_items`.
            &["create", "", "-s", "done", "--body", "- [ ] x"],
            "create_issue",
            with(json!({"title": ""})),
            "invalid_value",
        ),
        (
            // Was `unchecked_items`.
            &[
                "create", "x", "-s", "done", "--body", "- [ ] x", "--tag", "Bad Tag",
            ],
            "create_issue",
            with(json!({"tags": ["Bad Tag"]})),
            "invalid_value",
        ),
        (
            // Was `unchecked_items`.
            &[
                "create", "x", "-s", "done", "--body", "- [ ] x", "--parent", UNKNOWN,
            ],
            "create_issue",
            with(json!({"parent": UNKNOWN})),
            "invalid_reference",
        ),
        (
            &["create", "x", "-s", "done", "--body", "- [ ] x"],
            "create_issue",
            unfinished_create.clone(),
            "unchecked_items",
        ),
    ];
    for (args, tool, arguments, code) in cases {
        let output = zban(dir.path(), &[&["--json"], args].concat());
        assert_eq!(
            output.status.code(),
            Some(1),
            "{args:?}: {}",
            stderr(&output)
        );
        let from_cli: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(from_cli["error"]["code"], code, "{args:?}: {from_cli}");
        let called = client.call(tool, arguments);
        assert!(called.is_error, "{tool}: {called:?}");
        assert_eq!(called.document, from_cli, "{args:?} and {tool}");
    }
    assert!(client.finish().success());
    assert_eq!(snapshot(dir.path(), &[]), before, "a refused request wrote");
}

/// The values are checked before the project is loaded: in a project whose
/// archive cannot be listed, a request with an invalid value fails with
/// `invalid_value`, and the same request with valid values fails with `io`
/// from loading. Nothing is written.
// @mara implements VER-CLI
#[test]
fn values_are_checked_before_the_project_is_loaded() {
    let dir = temp_dir();
    write_files(dir.path(), &[(".zban/config.toml", CONFIG)]);
    fs::write(dir.path().join(".zban/archive"), "not a directory\n").unwrap();
    let before = snapshot(dir.path(), &[]);
    let mut client = Client::start(dir.path(), &[]);
    for (args, tool, arguments, code) in [
        (
            &["create", ""][..],
            "create_issue",
            json!({"title": ""}),
            "invalid_value",
        ),
        (
            &["create", "x", "--tag", "Bad Tag"],
            "create_issue",
            json!({"title": "x", "tags": ["Bad Tag"]}),
            "invalid_value",
        ),
        (
            &["create", "x"],
            "create_issue",
            json!({"title": "x"}),
            "io",
        ),
        (
            &["update", UNKNOWN, "--status", "nope"],
            "update_issue",
            json!({"id": UNKNOWN, "status": "nope"}),
            "invalid_value",
        ),
        (
            &["update", UNKNOWN, "--remove-tag", "Bad Tag"],
            "update_issue",
            json!({"id": UNKNOWN, "remove_tag": ["Bad Tag"]}),
            "invalid_value",
        ),
        (
            &["update", UNKNOWN, "--status", "done"],
            "update_issue",
            json!({"id": UNKNOWN, "status": "done"}),
            "io",
        ),
    ] {
        let output = zban(dir.path(), &[&["--json"], args].concat());
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        let from_cli: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(from_cli["error"]["code"], code, "{args:?}: {from_cli}");
        let called = client.call(tool, arguments);
        assert!(called.is_error, "{tool}: {called:?}");
        assert_eq!(called.document["error"]["code"], code, "{tool}: {called:?}");
    }
    assert!(client.finish().success());
    assert_eq!(snapshot(dir.path(), &[]), before, "a refused request wrote");
}
