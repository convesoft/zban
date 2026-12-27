//! Errors, exit statuses and damaged issue files, through the
//! real `zban` binary.

use std::fs;
use std::path::Path;

use crate::common::cli::{A, B, C, D, E, G, fixture};
use crate::common::{
    archived, document, empty_project, error_code, error_of, ids, issue, keys, ok, open, project,
    racing_updates, run_json, run_json_with, snapshot, stderr, stdout, temp_dir, write_files, zban,
    zban_with_input,
};
use serde_json::Value;

#[test]
fn no_arguments_prints_help_as_invalid_usage() {
    let dir = temp_dir();
    let output = zban(dir.path(), &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("Usage: zban"));
}

// @mara verifies REQ-JSON-OUTPUT
#[test]
fn failures_print_an_error_object_and_exit_with_status_1() {
    let (_dir, root) = fixture();
    let before = snapshot(&root.join(".zban"), &[]);
    assert_eq!(error_code(&root, &["show", "zb-000000"]), "not_found");

    let output = zban(&root, &["show", "zb-000000"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with("error: ") && stderr(&output).ends_with("[not_found]\n"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("another branch or worktree"),
        "{}",
        stderr(&output)
    );
    // Only an ID in this project's format gets the hint; any other value
    // learns the ID format instead, in human and JSON output.
    for (id, hinted) in [("zb-000000", true), ("nonsense", false)] {
        let (_, value) = run_json(&root, &["show", id]);
        let human = stderr(&zban(&root, &["show", id]));
        for message in [value["error"]["message"].as_str().unwrap(), &human] {
            assert_eq!(
                message.contains("another branch or worktree"),
                hinted,
                "{message}"
            );
            assert_eq!(message.contains("IDs look like"), !hinted, "{message}");
        }
    }
    assert_eq!(snapshot(&root.join(".zban"), &[]), before);
}

// @mara verifies REQ-JSON-OUTPUT
#[test]
fn invalid_usage_exits_with_status_2() {
    let (_dir, root) = fixture();
    let before = snapshot(&root.join(".zban"), &[]);
    for args in [
        &["--no-such-option"][..],
        &[],
        &["create"],
        &["show"],
        &["update", A, "--parent", E, "--no-parent"],
        &["update", A, "--discovered-from", E, "--no-discovered-from"],
        &["update", A, "--replace-old", "one"],
        &[
            "update",
            A,
            "--replace-old",
            "one",
            "--replace-old",
            "two",
            "--replace-new",
            "x",
        ],
        &["update", A, "--replace-old", "", "--replace-new", "x"],
        &["update", A, "--body", "-", "--append", "-"],
        &["update", A, "--add-tag", "x", "--remove-tag", "x"],
        &["update", A, "--add-blocked-by", B, "--remove-blocked-by", B],
        &[
            "update",
            A,
            "--add-related",
            C,
            "--remove-related",
            "ZB-CCCCCC",
        ],
    ] {
        let (status, value) = run_json_with(&root, args, Some(""));
        assert_eq!(error_of(args, status, &value), "usage", "{args:?}");

        let output = zban_with_input(&root, args, "");
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(stdout(&output), "", "{args:?}");
        assert!(!stderr(&output).is_empty(), "{args:?}");
    }
    assert_eq!(snapshot(&root.join(".zban"), &[]), before);
}

/// Every error code. "the error codes are those of the Rust version" in
/// `src/vocabulary_tests.blood` fails when zban gets another one, which then
/// needs a case below.
const CODES: [&str; 18] = [
    "usage",
    "project_not_found",
    "project_exists",
    "invalid_config",
    "not_found",
    "ambiguous_id",
    "unreadable",
    "invalid_value",
    "invalid_reference",
    "cycle",
    "unchecked_items",
    "open_children",
    "referenced",
    "text_not_found",
    "text_ambiguous",
    "invalid_handoff",
    "conflict",
    "io",
];

/// A case produces each of [`CODES`]. `conflict` comes from racing updates.
// @mara verifies REQ-JSON-OUTPUT
#[test]
fn each_error_code_is_produced() {
    let (_dir, root) = fixture();
    write_files(
        &root,
        &[
            (
                ".zban/zb-hhhhhh.md",
                &issue("Unfinished", "todo", "task", "", 8, "- [ ] open item\n"),
            ),
            (
                ".zban/zb-kkkkkk.md",
                "---\n<<<<<<< HEAD\ntitle: Ours\n=======\ntitle: Theirs\n>>>>>>> branch\nstatus: todo\ntype: task\ncreated_at: 2026-11-11T20:00:00Z\n---\n",
            ),
            (
                ".zban/zb-wwwwww.md",
                &issue("Twin", "todo", "task", "", 9, ""),
            ),
            (
                ".zban/archive/zb-wwwwww.md",
                &issue("Twin", "done", "task", "", 9, ""),
            ),
        ],
    );
    let (_dir, bad_config) = empty_project();
    write_files(
        &bad_config,
        &[(".zban/config.toml", "format_version = 2\n")],
    );
    let outside = temp_dir();
    let before = snapshot(&root.join(".zban"), &[]);

    let cases: &[(&str, &Path, &[&str])] = &[
        (
            "usage",
            &root,
            &["update", A, "--add-tag", "x", "--remove-tag", "x"],
        ),
        ("project_not_found", outside.path(), &["list"]),
        ("project_exists", &root, &["init"]),
        ("invalid_config", &bad_config, &["list"]),
        ("not_found", &root, &["show", "zb-000000"]),
        ("not_found", &root, &["update", "nonsense", "-s", "todo"]),
        ("ambiguous_id", &root, &["show", "zb-wwwwww"]),
        ("unreadable", &root, &["show", "zb-kkkkkk"]),
        ("invalid_value", &root, &["create", "New", "-s", "blocked"]),
        ("invalid_value", &root, &["update", A, "-t", "story"]),
        (
            "invalid_value",
            &root,
            &["update", A, "--title", "Two\nlines"],
        ),
        (
            "invalid_value",
            &root,
            &["update", A, "--add-tag", "Bad Tag"],
        ),
        ("invalid_value", &root, &["list", "--priority", "urgent"]),
        (
            "invalid_reference",
            &root,
            &["create", "New", "--parent", "zb-000000"],
        ),
        (
            "invalid_reference",
            &root,
            &["update", A, "--add-blocked-by", "nonsense"],
        ),
        (
            "invalid_reference",
            &root,
            &["update", A, "--add-related", A],
        ),
        ("cycle", &root, &["update", E, "--parent", D]),
        ("cycle", &root, &["update", D, "--add-blocked-by", E]),
        (
            "unchecked_items",
            &root,
            &["update", "zb-hhhhhh", "-s", "done"],
        ),
        ("open_children", &root, &["update", E, "-s", "cancelled"]),
        ("referenced", &root, &["delete", B]),
        (
            "text_not_found",
            &root,
            &[
                "update",
                A,
                "--replace-old",
                "nowhere",
                "--replace-new",
                "x",
            ],
        ),
        (
            "text_ambiguous",
            &root,
            &["update", A, "--replace-old", "- [", "--replace-new", "x"],
        ),
        (
            "invalid_handoff",
            &root,
            &["update", A, "--handoff", "# Heading"],
        ),
        ("io", &root, &["-C", "missing", "list"]),
    ];
    for (expected, dir, args) in cases {
        assert_eq!(error_code(dir, args), *expected, "{args:?}");
    }
    assert_eq!(snapshot(&root.join(".zban"), &[]), before);

    let (_dir, raced) = fixture();
    let args = ["--json", "update", A, "--append", "-"];
    let raced_codes: Vec<_> = racing_updates(&raced, A)
        .into_iter()
        .filter(|(_, output)| !output.status.success())
        .map(|(_, output)| {
            let (status, value) = document(&args, &output);
            error_of(&args, status, &value)
        })
        .collect();
    let mut produced: Vec<_> = cases.iter().map(|(code, _, _)| *code).collect();
    produced.extend(raced_codes.iter().map(String::as_str));
    for code in CODES {
        assert!(produced.contains(&code), "no case produces {code}");
    }
}

// @mara verifies REQ-ONE-FILE
#[test]
fn commands_outside_a_project_fail_with_project_not_found() {
    let dir = temp_dir();
    for args in [
        &["list"][..],
        &["show", A],
        &["create", "New"],
        &["update", A, "-s", "done"],
        &["delete", A],
    ] {
        assert_eq!(
            error_code(dir.path(), args),
            "project_not_found",
            "{args:?}"
        );
        let output = zban(dir.path(), args);
        assert!(stderr(&output).contains("[project_not_found]"), "{args:?}");
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

// @mara verifies REQ-DAMAGED-DATA
#[test]
fn broken_files_do_not_stop_work_on_other_issues() {
    let (_dir, root) = project(
        &[
            (
                open("zb-cccccc"),
                "---\n<<<<<<< HEAD\ntitle: Ours\n=======\ntitle: Theirs\n>>>>>>> branch\nstatus: todo\ntype: task\ncreated_at: 2026-11-11T20:00:00Z\n---\n"
                    .to_owned(),
            ),
            (open("zb-vvvvvv"), issue("Invalid", "blocked", "task", "", 1, "")),
            (
                open(D),
                issue("Dangling", "todo", "task", "blocked_by:\n  - zb-000000\n", 2, ""),
            ),
            (open("zb-wwwwww"), issue("Twin", "todo", "task", "", 3, "")),
            (archived("zb-wwwwww"), issue("Twin", "done", "task", "", 3, "")),
            (open(G), issue("Good", "todo", "task", "", 4, "")),
        ],
    );
    let canonical = fs::canonicalize(&root).unwrap();
    let expected_warnings = [
        ("duplicate_id", archived("zb-wwwwww")),
        ("unparseable", open("zb-cccccc")),
        ("invalid_value", open("zb-vvvvvv")),
        ("duplicate_id", open("zb-wwwwww")),
    ];
    let warnings = |value: &Value| -> Vec<(String, String)> {
        value["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|warning| {
                assert_eq!(keys(warning), ["code", "message", "path"]);
                let path = Path::new(warning["path"].as_str().unwrap());
                (
                    warning["code"].as_str().unwrap().to_owned(),
                    path.strip_prefix(&canonical)
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .to_owned(),
                )
            })
            .collect()
    };
    let expected: Vec<_> = expected_warnings
        .iter()
        .map(|(code, path)| ((*code).to_owned(), path.clone()))
        .collect();

    let listing = ok(&root, &["list"]);
    assert_eq!(ids(&listing), [D, G]);
    assert_eq!(warnings(&listing), expected);
    assert_eq!(
        listing["issues"][0]["not_ready"],
        serde_json::json!(["blocked_by:zb-000000"])
    );
    let shown = ok(&root, &["show", G]);
    assert_eq!(ids(&shown), [G]);
    assert_eq!(warnings(&shown), expected);

    let output = zban(&root, &["list"]);
    assert!(output.status.success());
    let lines: Vec<_> = stderr(&output).lines().map(String::from).collect();
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert!(lines[1].starts_with("warning: skipped ") && lines[1].ends_with("[unparseable]"));

    let updated = ok(&root, &["update", D, "-s", "in-progress"]);
    assert_eq!(updated["status"], "in-progress");
    assert_eq!(updated["blocked_by"], serde_json::json!(["zb-000000"]));

    let before = snapshot(&root.join(".zban"), &[]);
    for id in ["zb-cccccc", "zb-vvvvvv"] {
        assert_eq!(error_code(&root, &["show", id]), "unreadable");
        assert_eq!(
            error_code(&root, &["update", id, "-s", "in-progress"]),
            "unreadable"
        );
    }
    assert_eq!(error_code(&root, &["show", "zb-wwwwww"]), "ambiguous_id");
    assert_eq!(
        error_code(&root, &["update", "zb-wwwwww", "-s", "in-progress"]),
        "ambiguous_id"
    );
    assert_eq!(
        error_code(&root, &["update", G, "--parent", "zb-cccccc"]),
        "unreadable"
    );
    assert_eq!(snapshot(&root.join(".zban"), &[]), before);
}
