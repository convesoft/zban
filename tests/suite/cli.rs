//! The command-line contract, through the real `zban` binary.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common::cli::{A, B, C, D, E, fixture};
use crate::common::{
    archived, document, error_code, ids, issue, keys, ok, open, project, read, repository_root,
    run_json_with, stderr, stdout, temp_dir, write_files, zban, zban_bin,
};
use serde_json::Value;

/// The keys of an issue in mutation results.
const ISSUE_KEYS: &[&str] = &[
    "id",
    "title",
    "status",
    "type",
    "priority",
    "tags",
    "parent",
    "blocked_by",
    "related",
    "discovered_from",
    "created_at",
    "closed_at",
    "path",
    "checklist",
    "child_counts",
    "ready",
    "not_ready",
];

/// The key `list` adds.
const LIST_KEYS: &[&str] = &["handoff_at"];

/// The keys `show` adds.
const DETAIL_KEYS: &[&str] = &[
    "body",
    "handoff",
    "children",
    "blocks",
    "related_from",
    "discovered",
];

fn sorted(keys: &[&[&str]]) -> Vec<String> {
    let mut keys: Vec<_> = keys.concat().into_iter().map(String::from).collect();
    keys.sort();
    keys
}

/// The body of an issue file: everything after the header and the blank line.
fn body(root: &Path, path: &str) -> String {
    let text = read(root, path);
    let header_end = text[4..].find("\n---\n").unwrap() + 4 + 5;
    text[header_end..]
        .strip_prefix('\n')
        .unwrap_or(&text[header_end..])
        .to_owned()
}

#[test]
fn version_prints_the_package_version() {
    let output = Command::new(zban_bin()).arg("--version").output().unwrap();
    assert!(output.status.success());
    let package = fs::read_to_string(repository_root().join("src/package.blood")).unwrap();
    let version = package
        .lines()
        .find_map(|line| line.trim().strip_prefix("version: \"")?.strip_suffix('"'))
        .expect("src/package.blood has a version");
    assert_eq!(stdout(&output), format!("zban {version}\n"));
}

// @mara verifies REQ-JSON-OUTPUT
#[test]
fn every_command_prints_one_json_document() {
    let dir = temp_dir();
    let root = dir.path();
    let issue_keys = sorted(&[ISSUE_KEYS]);
    let list_keys = sorted(&[ISSUE_KEYS, LIST_KEYS]);
    let detail_keys = sorted(&[ISSUE_KEYS, DETAIL_KEYS]);

    let init = ok(root, &["init"]);
    assert_eq!(keys(&init), ["enclosing", "path", "prefix"]);
    assert_eq!(init["prefix"], "zb");
    assert_eq!(
        init["path"].as_str().unwrap(),
        fs::canonicalize(root)
            .unwrap()
            .join(".zban")
            .to_str()
            .unwrap()
    );

    let parent = ok(root, &["create", "Parent", "-t", "epic"]);
    assert_eq!(keys(&parent), issue_keys);
    let parent_id = parent["id"].as_str().unwrap();
    let created = ok(
        root,
        &[
            "create",
            "Child",
            "-t",
            "feature",
            "-p",
            "high",
            "--tag",
            "storage",
            "--parent",
            parent_id,
            "--body",
            "- [x] one\n- [ ] two",
        ],
    );
    assert_eq!(keys(&created), issue_keys);
    let id = created["id"].as_str().unwrap();
    assert!(id.starts_with("zb-") && id.len() == 9, "{id}");
    assert_eq!(created["title"], "Child");
    assert_eq!(created["status"], "todo");
    assert_eq!(created["type"], "feature");
    assert_eq!(created["priority"], "high");
    assert_eq!(created["tags"], serde_json::json!(["storage"]));
    assert_eq!(created["parent"], parent_id);
    assert_eq!(created["blocked_by"], serde_json::json!([]));
    assert_eq!(created["discovered_from"], Value::Null);
    assert_eq!(created["closed_at"], Value::Null);
    assert_eq!(
        created["checklist"],
        serde_json::json!({"checked": 1, "total": 2})
    );
    assert_eq!(created["ready"], true);
    assert_eq!(created["not_ready"], serde_json::json!([]));
    let path = PathBuf::from(created["path"].as_str().unwrap());
    assert!(path.is_absolute() && path.is_file(), "{path:?}");
    assert_eq!(
        path,
        fs::canonicalize(root)
            .unwrap()
            .join(format!(".zban/{id}.md"))
    );

    let listing = ok(root, &["list"]);
    assert_eq!(keys(&listing), ["issues", "warnings"]);
    assert_eq!(listing["warnings"], serde_json::json!([]));
    for issue in listing["issues"].as_array().unwrap() {
        assert_eq!(keys(issue), list_keys);
        assert_eq!(issue["handoff_at"], Value::Null);
    }
    assert_eq!(
        listing["issues"][1]["not_ready"],
        serde_json::json!(["epic"])
    );
    assert_eq!(listing["issues"][1]["ready"], false);

    // `--json` also works after the command.
    let output = zban(root, &["show", id, parent_id, "--json"]);
    let (status, shown) = document(&["show"], &output);
    assert_eq!(status, 0);
    assert_eq!(keys(&shown), ["issues", "warnings"]);
    assert_eq!(ids(&shown), [id, parent_id]);
    for issue in shown["issues"].as_array().unwrap() {
        assert_eq!(keys(issue), detail_keys);
        assert_eq!(issue["handoff"], Value::Null);
    }
    assert_eq!(shown["issues"][0]["body"], "- [x] one\n- [ ] two\n");
    assert_eq!(shown["issues"][1]["children"], serde_json::json!([id]));

    let updated = ok(root, &["update", id, "-s", "in-progress"]);
    assert_eq!(keys(&updated), issue_keys);
    assert_eq!(updated["status"], "in-progress");
    assert_eq!(updated["not_ready"], serde_json::json!(["status"]));

    // Closing the parent leaves the child open under it: a warning, exit 0.
    ok(root, &["update", parent_id, "-s", "done", "--force"]);
    let checked = ok(root, &["check"]);
    assert_eq!(keys(&checked), ["findings"]);
    let findings = checked["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{checked}");
    let finding = &findings[0];
    assert_eq!(keys(finding), ["code", "message", "path", "severity"]);
    assert_eq!(finding["severity"], "warning");
    assert_eq!(finding["code"], "open_under_closed");
    assert_eq!(finding["path"], created["path"]);

    let deleted = ok(root, &["delete", id]);
    assert_eq!(keys(&deleted), issue_keys);
    assert_eq!(deleted["id"], id);
    assert!(!path.exists());
}

// @mara verifies REQ-ONE-FILE
#[test]
fn directory_option_behaves_like_starting_there() {
    let (_dir, root) = fixture();
    fs::create_dir_all(root.join("src/deep")).unwrap();
    let outside = temp_dir();
    let expected = ok(&root, &["list", "--all"]);
    for dir in [root.clone(), root.join("src/deep")] {
        let dir = dir.to_str().unwrap();
        assert_eq!(ok(outside.path(), &["-C", dir, "list", "--all"]), expected);
        assert_eq!(
            ok(outside.path(), &["list", "--all", "--directory", dir]),
            expected
        );
        assert_eq!(ok(&root.join("src"), &["list", "--all"]), expected);
    }
    let deep = root.join("src/deep");
    let created = ok(
        outside.path(),
        &["-C", deep.to_str().unwrap(), "create", "From deep"],
    );
    let id = created["id"].as_str().unwrap();
    assert!(root.join(open(id)).is_file());
    assert!(!deep.join(".zban").exists());
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

// @mara verifies REQ-ONE-FILE
#[test]
fn init_names_the_enclosing_project() {
    let dir = temp_dir();
    let outer = dir.path();
    let outer_dir = fs::canonicalize(outer).unwrap().join(".zban");
    let middle = outer.join("middle");
    let inner = middle.join("src/inner");
    fs::create_dir_all(&inner).unwrap();

    let created = ok(outer, &["init"]);
    assert_eq!(created["enclosing"], Value::Null);
    let separate = temp_dir();
    let output = zban(separate.path(), &["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 1, "{}", stdout(&output));
    assert!(!stdout(&output).contains("note:"));

    // The note names the enclosing project's `.zban/` and says that the
    // nested project hides it.
    let output = zban(&middle, &["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let note = stdout(&output)
        .lines()
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    assert!(note.starts_with("note: "), "{}", stdout(&output));
    assert!(note.contains(outer_dir.to_str().unwrap()), "{note}");
    assert!(note.contains("nested"), "{note}");
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));

    // `enclosing` is the nearest project above, not the outermost one.
    ok(&middle, &["create", "In the middle project"]);
    let middle_dir = fs::canonicalize(&middle).unwrap().join(".zban");
    let created = ok(outer, &["-C", inner.to_str().unwrap(), "init"]);
    assert_eq!(created["enclosing"], middle_dir.to_str().unwrap());
    assert_eq!(
        created["path"],
        fs::canonicalize(&inner)
            .unwrap()
            .join(".zban")
            .to_str()
            .unwrap()
    );
    // Commands run in the nested project no longer see the enclosing one.
    let count = |dir: &Path| ok(dir, &["list"])["issues"].as_array().unwrap().len();
    assert_eq!(count(&middle.join("src")), 1);
    assert_eq!(count(&inner), 0);
}

// @mara verifies REQ-BODY-EDITS
#[test]
fn failed_replacements_write_nothing() {
    let (_dir, root) = fixture();
    let before = read(&root, &open(A));
    for (old, code) in [("nowhere", "text_not_found"), ("- [", "text_ambiguous")] {
        let args = [
            "update",
            A,
            "--replace-old",
            "- [ ] two",
            "--replace-new",
            "- [x] two",
            "--replace-old",
            old,
            "--replace-new",
            "x",
        ];
        assert_eq!(error_code(&root, &args), code);
        assert_eq!(read(&root, &open(A)), before);
    }

    // Replacements apply in order, each to the result of the one before.
    let updated = ok(
        &root,
        &[
            "update",
            A,
            "--replace-old",
            "- [ ] two",
            "--replace-new",
            "- [x] two",
            "--replace-old",
            "- [x] one\n- [x] two",
            "--replace-new",
            "- [x] both",
        ],
    );
    assert_eq!(
        updated["checklist"],
        serde_json::json!({"checked": 1, "total": 1})
    );
    assert_eq!(
        body(&root, &open(A)),
        "Read the FRONTMATTER.\n\n- [x] both\n"
    );
}

// @mara verifies REQ-BODY-EDITS
#[test]
fn append_joins_after_exactly_one_blank_line() {
    let (_dir, root) = project(&[
        (
            open(A),
            issue("Trailing", "todo", "task", "", 1, "Intro\n\n\n"),
        ),
        (open(B), issue("No newline", "todo", "task", "", 2, "Intro")),
        (open(C), issue("Empty", "todo", "task", "", 3, "")),
    ]);
    for id in [A, B] {
        ok(&root, &["update", id, "--append", "## Notes\n\nMore."]);
        assert_eq!(
            body(&root, &open(id)),
            "Intro\n\n## Notes\n\nMore.\n",
            "{id}"
        );
    }
    ok(&root, &["update", C, "--append", "First\n\n"]);
    assert_eq!(body(&root, &open(C)), "First\n");
    ok(&root, &["update", C, "--append", "Second"]);
    assert_eq!(body(&root, &open(C)), "First\n\nSecond\n");
}

// @mara verifies REQ-BODY-EDITS
#[test]
fn an_update_is_all_or_nothing() {
    let (_dir, root) = fixture();
    // A's only child moves away, so that A can close.
    ok(&root, &["update", D, "--no-parent"]);
    let path = open(A);
    let before = read(&root, &path);

    // A failing replacement after a good one, with an append and metadata.
    let args = [
        "update",
        A,
        "--title",
        "Renamed",
        "-p",
        "low",
        "--add-tag",
        "parser",
        "--replace-old",
        "- [ ] two",
        "--replace-new",
        "- [x] two",
        "--replace-old",
        "absent",
        "--replace-new",
        "x",
        "--append",
        "## Summary of Changes",
        "-s",
        "in-progress",
    ];
    assert_eq!(error_code(&root, &args), "text_not_found");
    assert_eq!(read(&root, &path), before);

    // A close refused because the request leaves an unchecked item.
    let args = [
        "update",
        A,
        "--title",
        "Renamed",
        "--append",
        "## Summary of Changes\n\n- [ ] left over",
        "-s",
        "done",
    ];
    assert_eq!(error_code(&root, &args), "unchecked_items");
    assert_eq!(read(&root, &path), before);

    // One update checks the last item, appends the summary and closes.
    let updated = ok(
        &root,
        &[
            "update",
            A,
            "--title",
            "Renamed",
            "--add-tag",
            "parser",
            "--replace-old",
            "- [ ] two",
            "--replace-new",
            "- [x] two",
            "--append",
            "## Summary of Changes\n\nDone.",
            "-s",
            "done",
        ],
    );
    assert_eq!(updated["status"], "done");
    assert_eq!(updated["title"], "Renamed");
    assert_eq!(updated["tags"], serde_json::json!(["storage", "parser"]));
    assert!(updated["closed_at"].is_string());
    assert!(!root.join(&path).exists());
    assert_eq!(
        body(&root, &archived(A)),
        "Read the FRONTMATTER.\n\n- [x] one\n- [x] two\n\n## Summary of Changes\n\nDone.\n"
    );
    assert!(
        updated["path"]
            .as_str()
            .unwrap()
            .ends_with(&format!(".zban/archive/{A}.md"))
    );
}

// @mara verifies REQ-BODY-EDITS
#[test]
fn body_text_can_come_from_standard_input() {
    let (_dir, root) = fixture();
    let (status, created) = run_json_with(
        &root,
        &["create", "From stdin", "--body", "-"],
        Some("- [ ] read\n- [ ] write\n\n\n"),
    );
    assert_eq!(status, 0, "{created}");
    let id = created["id"].as_str().unwrap();
    assert_eq!(body(&root, &open(id)), "- [ ] read\n- [ ] write\n");

    let (status, _) = run_json_with(
        &root,
        &["update", id, "--append", "-"],
        Some("## Notes\n\n- multi\n- line\n"),
    );
    assert_eq!(status, 0);
    assert_eq!(
        body(&root, &open(id)),
        "- [ ] read\n- [ ] write\n\n## Notes\n\n- multi\n- line\n"
    );

    let (status, _) = run_json_with(&root, &["update", id, "--body", "-"], Some("Replaced"));
    assert_eq!(status, 0);
    assert_eq!(body(&root, &open(id)), "Replaced\n");

    // A body that is only `-` text from an option, not standard input.
    ok(&root, &["update", id, "--body", "- item"]);
    assert_eq!(body(&root, &open(id)), "- item\n");
}

// @mara verifies REQ-RELATIONS
#[test]
fn relations_change_through_update() {
    let (_dir, root) = fixture();
    let updated = ok(
        &root,
        &[
            "update",
            D,
            "--no-parent",
            "--remove-blocked-by",
            B,
            "--add-blocked-by",
            "ZB-CCCCCC",
            "--add-related",
            A,
            "--discovered-from",
            E,
        ],
    );
    assert_eq!(updated["parent"], Value::Null);
    assert_eq!(updated["blocked_by"], serde_json::json!([C]));
    assert_eq!(updated["related"], serde_json::json!([A]));
    assert_eq!(updated["discovered_from"], E);
    assert_eq!(
        updated["not_ready"],
        serde_json::json!([format!("blocked_by:{C}")])
    );

    let shown = ok(&root, &["show", A, C, E]);
    assert_eq!(shown["issues"][0]["related_from"], serde_json::json!([D]));
    assert_eq!(shown["issues"][0]["children"], serde_json::json!([]));
    assert_eq!(shown["issues"][1]["blocks"], serde_json::json!([D]));
    assert_eq!(shown["issues"][2]["discovered"], serde_json::json!([D]));

    // Removing the link from the other side edits the issue that stores it.
    let before = read(&root, &open(A));
    ok(&root, &["update", A, "--remove-related", D]);
    assert_eq!(read(&root, &open(A)), before);
    let shown = ok(&root, &["show", D]);
    assert_eq!(shown["issues"][0]["related"], serde_json::json!([]));

    let updated = ok(&root, &["update", D, "--parent", A, "--no-discovered-from"]);
    assert_eq!(updated["parent"], A);
    assert_eq!(updated["discovered_from"], Value::Null);
}

// @mara verifies REQ-PRESERVE-CONTENT
#[test]
fn an_update_that_changes_nothing_leaves_the_file_alone() {
    let (_dir, root) = project(
        &[(
            open(A),
            "---\n# hand-written\ntitle: 'Quoted'\nstatus: todo\ntype: task\ncreated_at: 2026-01-01T00:00:01Z\n---\n"
                .to_owned(),
        )],
    );
    let before = read(&root, &open(A));
    ok(&root, &["update", A]);
    ok(
        &root,
        &["update", A, "-s", "todo", "--remove-tag", "absent"],
    );
    assert_eq!(read(&root, &open(A)), before);
}

// @mara verifies REQ-AUTO-ARCHIVE
#[test]
fn create_reopen_and_delete_place_files_by_status() {
    let (_dir, root) = fixture();
    let created = ok(&root, &["create", "Already done", "-s", "done"]);
    let id = created["id"].as_str().unwrap();
    assert!(created["closed_at"].is_string());
    assert!(root.join(archived(id)).is_file());

    let reopened = ok(&root, &["update", id, "-s", "todo"]);
    assert_eq!(reopened["closed_at"], Value::Null);
    assert!(root.join(open(id)).is_file());
    assert!(!root.join(archived(id)).exists());

    let deleted = ok(&root, &["delete", &id.to_uppercase()]);
    assert_eq!(deleted["title"], "Already done");
    assert!(!root.join(open(id)).exists());
    assert_eq!(error_code(&root, &["show", id]), "not_found");
}

#[test]
fn human_output_is_text() {
    let (_dir, root) = fixture();
    let output = zban(&root, &["list"]);
    assert!(output.status.success());
    let text = stdout(&output);
    let first = text.lines().next().unwrap();
    assert!(
        first.starts_with(B)
            && first.contains("in-progress")
            && first.contains("Crash on empty title")
    );
    assert!(
        text.contains(&format!("{A}  todo")) && text.contains("[1/2]"),
        "{text}"
    );
    assert_eq!(stderr(&output), "");

    let output = zban(&root, &["list", "--tag", "nothing"]);
    assert_eq!(stdout(&output), "No issues.\n");

    let output = zban(&root, &["show", A, E]);
    let text = stdout(&output);
    assert!(text.starts_with(&format!("{A}: Parse files\n")), "{text}");
    assert!(text.contains("checklist: 1/2 checked\n") && text.contains("ready: yes\n"));
    assert!(text.contains("\nRead the FRONTMATTER.\n"));
    assert!(text.contains(&format!("\n\n{E}: Storage epic\n")));
    assert!(text.contains("ready: no (epic)\n"));
    assert!(text.contains("\nchild_counts: 1/3 closed\n"), "{text}");

    // One blank line separates issues, whether or not a body ends its line.
    let unended = "zb-hhhhhh";
    let content = issue("No newline", "todo", "task", "", 8, "Last line");
    write_files(&root, &[(open(unended).as_str(), content.as_str())]);
    let text = stdout(&zban(&root, &["show", A, unended, D]));
    assert!(
        text.contains(&format!("\n- [ ] two\n\n{unended}: No newline\n")),
        "{text}"
    );
    assert!(
        text.contains(&format!("\nLast line\n\n{D}: Write files\n")),
        "{text}"
    );
    // Only A of these three has children.
    assert_eq!(text.matches("child_counts: ").count(), 1, "{text}");

    let output = zban(&root, &["create", "Human"]);
    assert!(stdout(&output).starts_with("Created zb-"));
    assert!(stdout(&output).ends_with(": Human\n"));
}
