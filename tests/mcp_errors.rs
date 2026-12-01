//! `VER-SURFACE-PARITY`: errors on both surfaces, usage failures and the
//! parameters MCP refuses.

mod common;

use std::fs;
use std::path::Path;

use common::mcp::{A, B, Client, E, Surfaces, error_code, fixture};
use common::{snapshot, stdout, temp_dir, zban};
use serde_json::{Value, json};

// @mara implements VER-SURFACE-PARITY
#[test]
fn invalid_arguments_give_the_same_error_codes() {
    let mut s = Surfaces::new();
    let before = snapshot(&s.cli.join(".zban"), &[]);
    let cases: &[(&[&str], &str, Value, &str)] = &[
        (
            &["list", "--status", "nope"],
            "list_issues",
            json!({"status": ["nope"]}),
            "invalid_value",
        ),
        (
            &["list", "--nope"],
            "list_issues",
            json!({"nope": true}),
            "usage",
        ),
        (
            &["list", "--ready=yes"],
            "list_issues",
            json!({"ready": "yes"}),
            "usage",
        ),
        (&["show"], "show_issues", json!({}), "usage"),
        (&["create"], "create_issue", json!({}), "usage"),
        (
            &["create", "Two\nlines"],
            "create_issue",
            json!({"title": "Two\nlines"}),
            "invalid_value",
        ),
        (
            &["create", "T", "-p", "urgent"],
            "create_issue",
            json!({"title": "T", "priority": "urgent"}),
            "invalid_value",
        ),
        (
            &["create", "T", "--parent", "zb-zzzzzz"],
            "create_issue",
            json!({"title": "T", "parent": "zb-zzzzzz"}),
            "invalid_reference",
        ),
        (
            &["create", "T", "-s", "done", "--body", "- [ ] Step"],
            "create_issue",
            json!({"title": "T", "status": "done", "body": "- [ ] Step"}),
            "unchecked_items",
        ),
        (
            &["create", "T", "--force"],
            "create_issue",
            json!({"title": "T", "force": true}),
            "usage",
        ),
        (
            &["update", A, "--add-blocked-by", A],
            "update_issue",
            json!({"id": A, "add_blocked_by": [A]}),
            "invalid_reference",
        ),
        (
            &["update", A, "--add-blocked-by", B],
            "update_issue",
            json!({"id": A, "add_blocked_by": [B]}),
            "cycle",
        ),
        (
            &["update", B, "-s", "done"],
            "update_issue",
            json!({"id": B, "status": "done"}),
            "unchecked_items",
        ),
        (
            &["update", B, "--replace-old", "absent", "--replace-new", "x"],
            "update_issue",
            json!({"id": B, "replace_old": ["absent"], "replace_new": ["x"]}),
            "text_not_found",
        ),
        (
            &["update", B, "--replace-old", " ", "--replace-new", "x"],
            "update_issue",
            json!({"id": B, "replace_old": [" "], "replace_new": ["x"]}),
            "text_ambiguous",
        ),
        (
            &["update", B, "--replace-old", "Step"],
            "update_issue",
            json!({"id": B, "replace_old": ["Step"]}),
            "usage",
        ),
        (
            &["update", B, "--handoff", "- x\n## Next"],
            "update_issue",
            json!({"id": B, "handoff": "- x\n## Next"}),
            "invalid_handoff",
        ),
        (
            &["update", B, "--handoff", "x", "--no-handoff"],
            "update_issue",
            json!({"id": B, "handoff": "x", "no_handoff": true}),
            "usage",
        ),
        (
            &["update", B, "--add-tag", "x", "--remove-tag", "x"],
            "update_issue",
            json!({"id": B, "add_tag": ["x"], "remove_tag": ["x"]}),
            "usage",
        ),
        (
            &["update", B, "--parent", E, "--no-parent"],
            "update_issue",
            json!({"id": B, "parent": E, "no_parent": true}),
            "usage",
        ),
        (
            &["update", B, "--discovered-from", A, "--no-discovered-from"],
            "update_issue",
            json!({"id": B, "discovered_from": A, "no_discovered_from": true}),
            "usage",
        ),
        (
            &["delete", A],
            "delete_issue",
            json!({"id": A}),
            "referenced",
        ),
        (&["delete"], "delete_issue", json!({}), "usage"),
    ];
    for (args, tool, arguments, expected) in cases {
        let (status, document) = s.both(args, tool, arguments.clone());
        assert_eq!(document["error"]["code"], *expected, "{args:?}: {document}");
        assert_eq!(status, if *expected == "usage" { 2 } else { 1 }, "{args:?}");
    }
    let files = |root: &Path| snapshot(&root.join(".zban"), &[]);
    assert_eq!(files(&s.cli), before);
    assert_eq!(files(&s.mcp), before);
}

/// A well-formed ID that names no issue fails with `not_found` and the same
/// message on both surfaces, hinting at another branch or worktree; a value
/// that cannot be an ID gets its own explanation instead.
// @mara implements VER-SURFACE-PARITY
#[test]
fn an_unknown_id_hints_at_another_branch_or_worktree_on_both_surfaces() {
    let mut s = Surfaces::new();
    let hinted = |document: &Value| {
        assert_eq!(document["error"]["code"], "not_found", "{document}");
        let message = document["error"]["message"].as_str().unwrap();
        message.contains("another branch or worktree")
    };
    let unknown: &[(&[&str], &str, Value)] = &[
        (
            &["show", "zb-zzzzzz"],
            "show_issues",
            json!({"ids": ["zb-zzzzzz"]}),
        ),
        (
            &["update", "zb-zzzzzz", "-s", "todo"],
            "update_issue",
            json!({"id": "zb-zzzzzz", "status": "todo"}),
        ),
        (
            &["delete", "zb-zzzzzz"],
            "delete_issue",
            json!({"id": "zb-zzzzzz"}),
        ),
        (
            &["list", "--parent", "zb-zzzzzz"],
            "list_issues",
            json!({"parent": "zb-zzzzzz"}),
        ),
    ];
    for (args, tool, arguments) in unknown {
        let (status, document) = s.both(args, tool, arguments.clone());
        assert_eq!(status, 1, "{args:?}");
        assert!(hinted(&document), "{args:?}: {document}");
    }
    let not_ids: &[(&[&str], &str, Value)] = &[
        (
            &["show", "nonsense"],
            "show_issues",
            json!({"ids": ["nonsense"]}),
        ),
        (
            &["list", "--parent", "nonsense"],
            "list_issues",
            json!({"parent": "nonsense"}),
        ),
    ];
    for (args, tool, arguments) in not_ids {
        let (status, document) = s.both(args, tool, arguments.clone());
        assert_eq!(status, 1, "{args:?}");
        assert!(!hinted(&document), "{args:?}: {document}");
    }
}

/// Replacement texts that do not pair up, and a value both set and removed,
/// fail with `usage` in words that name each surface's parameters.
// @mara implements VER-SURFACE-PARITY
#[test]
fn unpaired_replacements_and_set_and_removed_values_are_usage_errors() {
    let mut s = Surfaces::new();
    let before = snapshot(&s.cli.join(".zban"), &[]);
    let message = |document: &Value| document["error"]["message"].as_str().unwrap().to_owned();

    let (status, document) = s.both(
        &[
            "update",
            B,
            "--replace-old",
            "Step",
            "--replace-old",
            "Blocked",
            "--replace-new",
            "x",
        ],
        "update_issue",
        json!({"id": B, "replace_old": ["Step", "Blocked"], "replace_new": ["x"]}),
    );
    assert_eq!(status, 2);
    assert_eq!(
        message(&document),
        "give each --replace-old exactly one --replace-new, in the same order"
    );
    let called = s.client.call(
        "update_issue",
        json!({"id": B, "replace_old": ["Step"], "replace_new": ["x", "y"]}),
    );
    assert_eq!(error_code(&called), "usage");
    assert_eq!(
        message(&called.document),
        "give each `replace_old` text exactly one `replace_new` text, at the same position"
    );

    for (key, value) in [("parent", E), ("discovered_from", A), ("handoff", "x")] {
        let mut arguments = json!({"id": B});
        arguments[key] = json!(value);
        arguments[format!("no_{key}")] = json!(true);
        let called = s.client.call("update_issue", arguments);
        assert_eq!(error_code(&called), "usage", "{key}");
        assert_eq!(
            message(&called.document),
            format!("`{key}` and `no_{key}` exclude each other")
        );
    }
    let files = |root: &Path| snapshot(&root.join(".zban"), &[]);
    assert_eq!(files(&s.cli), before);
    assert_eq!(files(&s.mcp), before);
}

/// `create_issue` and `list_issues` name the repeatable `--tag` after the
/// issue field, and `list_issues` names `--not-tag` to match, refusing the
/// singular names `tag` and `not_tag` like any unknown parameter.
// @mara implements VER-SURFACE-PARITY
#[test]
fn create_and_list_take_tags_and_not_tags_and_refuse_the_singular() {
    let dir = temp_dir();
    let root = dir.path();
    fixture(root);
    let before = snapshot(root, &[]);
    let mut client = Client::start(root, &[]);
    let tools = client.tools();
    let params = |name: &str| {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        tool["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .clone()
    };
    for (tool, takes, refuses) in [
        ("create_issue", "tags", "tag"),
        ("list_issues", "tags", "tag"),
        ("list_issues", "not_tags", "not_tag"),
        ("update_issue", "add_tag", "add_tags"),
        ("update_issue", "remove_tag", "remove_tags"),
    ] {
        let params = params(tool);
        assert_eq!(params[takes]["type"], "array", "{tool} {takes}");
        assert!(!params.contains_key(refuses), "{tool} {refuses}");
    }
    for (tool, name, arguments) in [
        (
            "create_issue",
            "tag",
            json!({"title": "Tagged", "tag": ["x"]}),
        ),
        ("list_issues", "tag", json!({"tag": ["x"]})),
        ("list_issues", "not_tag", json!({"not_tag": ["x"]})),
    ] {
        let called = client.call(tool, arguments);
        assert_eq!(error_code(&called), "usage", "{tool}");
        assert!(
            called.text.contains(&format!("`{name}`")),
            "{}",
            called.text
        );
    }
    assert_eq!(snapshot(root, &[]), before);
}

/// Usage failures that only MCP has: a relative `directory`, and tools that
/// do not exist.
// @mara implements VER-SURFACE-PARITY
#[test]
fn a_relative_directory_is_rejected() {
    let dir = temp_dir();
    let root = dir.path();
    fixture(root);
    fs::create_dir_all(root.join("sub")).unwrap();
    let before = snapshot(root, &[]);
    let mut client = Client::start(root, &[]);
    for (tool, arguments) in [
        ("list_issues", json!({"directory": "sub"})),
        ("list_issues", json!({"directory": "."})),
        ("create_issue", json!({"directory": "sub", "title": "Lost"})),
        ("check_issues", json!({"directory": "../x"})),
    ] {
        let called = client.call(tool, arguments);
        assert_eq!(error_code(&called), "usage", "{tool}");
        assert!(called.text.contains("absolute"), "{}", called.text);
    }
    assert_eq!(snapshot(root, &[]), before);
}

// @mara implements VER-SURFACE-PARITY
#[test]
fn mcp_takes_no_json_option() {
    let dir = temp_dir();
    let output = zban(dir.path(), &["mcp", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let document: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(document["error"]["code"], "usage");
}
