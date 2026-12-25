//! Removing a `related` link that a damaged issue may store fails
//! with `unreadable` or `ambiguous_id` (`REQ-DAMAGED-DATA`), while a link
//! stored on the readable side is removed, and a link to an unknown issue is
//! a no-op. For hand-written self-links, this file covers MCP and
//! `tests/suite/two_file_update.rs` covers the CLI.

use std::path::PathBuf;

use crate::common::mcp::Client;
use crate::common::{CONFIG, project, shown, snapshot, stderr, temp_dir, write_files, zban};
use serde_json::{Value, json};
use tempfile::TempDir;

/// In `fixture`, a readable task with no links and an unchecked task item,
/// which `done` refuses.
const A: &str = "zb-aaaaaa";
/// An unreadable file, with merge conflict markers, that stores a link to A.
const B: &str = "zb-bbbbbb";
/// A readable issue that stores links to B, D and `UNKNOWN`.
const C: &str = "zb-cccccc";
/// An ID that names a file in both `.zban/` and `.zban/archive/`, each
/// storing a link to A.
const D: &str = "zb-dddddd";
/// A well-formed ID that names no issue.
const UNKNOWN: &str = "zb-000000";

fn fixture() -> TempDir {
    project(&[
        (
            ".zban/zb-aaaaaa.md",
            "---\ntitle: Unfinished\nstatus: todo\ntype: task\n\
             created_at: 2026-01-01T00:00:01Z\n---\n\n- [ ] Step\n",
        ),
        (
            ".zban/zb-bbbbbb.md",
            "---\ntitle: Conflicted\nstatus: todo\ntype: task\n\
             <<<<<<< HEAD\nrelated:\n  - zb-aaaaaa\n=======\n>>>>>>> other\n\
             created_at: 2026-01-01T00:00:02Z\n---\n",
        ),
        (
            ".zban/zb-cccccc.md",
            "---\ntitle: Links to broken issues\nstatus: todo\ntype: task\n\
             related:\n  - zb-bbbbbb\n  - zb-dddddd\n  - zb-000000\n\
             created_at: 2026-01-01T00:00:03Z\n---\n",
        ),
        (
            ".zban/zb-dddddd.md",
            "---\ntitle: Open copy\nstatus: todo\ntype: task\n\
             related:\n  - zb-aaaaaa\ncreated_at: 2026-01-01T00:00:04Z\n---\n",
        ),
        (
            ".zban/archive/zb-dddddd.md",
            "---\ntitle: Closed copy\nstatus: done\ntype: task\n\
             related:\n  - zb-aaaaaa\ncreated_at: 2026-01-01T00:00:04Z\n\
             closed_at: 2026-01-02T00:00:00Z\n---\n",
        ),
    ])
    .0
}

/// Runs `args` with `--json` through the real binary and returns its exit
/// status and document.
fn run(dir: &TempDir, args: &[&str]) -> (Option<i32>, Value) {
    let output = zban(dir.path(), &[&["--json"], args].concat());
    let document = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{args:?}: {error}: {}", stderr(&output)));
    (output.status.code(), document)
}

/// Each request that may leave a link on a damaged issue fails, the same on
/// both surfaces, and writes nothing. Its fault comes with the relations:
/// after the body edits and before the closing rules. The same
/// requests without the removal fail with the closing rules or succeed.
// @mara verifies REQ-DAMAGED-DATA
#[test]
fn removing_a_link_that_a_damaged_issue_may_store_fails_on_both_surfaces() {
    let dir = fixture();
    let before = snapshot(dir.path(), &[]);
    let mut client = Client::start(dir.path(), &[]);
    let cases: Vec<(&[&str], Value, &str)> = vec![
        (
            &["update", A, "--remove-related", B],
            json!({"id": A, "remove_related": [B]}),
            "unreadable",
        ),
        (
            &["update", A, "--remove-related", D],
            json!({"id": A, "remove_related": [D]}),
            "ambiguous_id",
        ),
        (
            // A later removal fails although an earlier one would succeed.
            &[
                "update",
                A,
                "--remove-related",
                UNKNOWN,
                "--remove-related",
                D,
            ],
            json!({"id": A, "remove_related": [UNKNOWN, D]}),
            "ambiguous_id",
        ),
        (
            // The body edits come before the relations.
            &[
                "update",
                A,
                "--replace-old",
                "absent",
                "--replace-new",
                "x",
                "--remove-related",
                B,
            ],
            json!({"id": A, "replace_old": ["absent"], "replace_new": ["x"], "remove_related": [B]}),
            "text_not_found",
        ),
        (
            // The relations come before the closing rules.
            &["update", A, "--status", "done", "--remove-related", B],
            json!({"id": A, "status": "done", "remove_related": [B]}),
            "unreadable",
        ),
        (
            &["update", A, "--status", "done"],
            json!({"id": A, "status": "done"}),
            "unchecked_items",
        ),
    ];
    for (args, arguments, code) in cases {
        let (status, from_cli) = run(&dir, args);
        assert_eq!(status, Some(1), "{args:?}: {from_cli}");
        assert_eq!(from_cli["error"]["code"], code, "{args:?}: {from_cli}");
        let called = client.call("update_issue", arguments);
        assert!(called.is_error, "{args:?}: {called:?}");
        assert_eq!(called.document, from_cli, "{args:?}");
    }
    assert!(client.finish().success());
    assert_eq!(snapshot(dir.path(), &[]), before, "a refused request wrote");
}

/// The fixture's files after `change`, which runs on a fresh fixture, with
/// each path relative to the project root.
fn after(change: impl FnOnce(&TempDir)) -> Vec<(PathBuf, Vec<u8>)> {
    let dir = fixture();
    change(&dir);
    snapshot(dir.path(), &[])
}

/// A link that the issue being updated stores is removed even when the other
/// issue is damaged, and only that issue is written. A link to an unknown
/// issue is removed where it is stored, and otherwise changes nothing. Both
/// surfaces leave the same files.
// @mara verifies REQ-RELATIONS
#[test]
fn a_link_stored_on_the_readable_side_is_removed_and_an_unknown_one_is_ignored() {
    let before = after(|_| ());
    let removals = [B, D, UNKNOWN];

    // A stores no link to the unknown issue, so nothing is written.
    let unchanged = after(|dir| {
        let (status, document) = run(dir, &["update", A, "--remove-related", UNKNOWN]);
        assert_eq!(status, Some(0), "{document}");
        assert_eq!(document["related"], json!([]));
        let mut client = Client::start(dir.path(), &[]);
        let called = client.call(
            "update_issue",
            json!({"id": A, "remove_related": [UNKNOWN]}),
        );
        assert!(!called.is_error, "{called:?}");
        assert_eq!(called.document, document);
        assert!(client.finish().success());
    });
    assert_eq!(unchanged, before);

    // Each removal on its own edits only C.
    let path = PathBuf::from(format!(".zban/{C}.md"));
    for removed in removals {
        let from_cli = after(|dir| {
            let (status, document) = run(dir, &["update", C, "--remove-related", removed]);
            assert_eq!(status, Some(0), "{removed}: {document}");
            let kept: Vec<_> = removals.iter().filter(|&&id| id != removed).collect();
            assert_eq!(document["related"], json!(kept), "{removed}");
        });
        let changed: Vec<_> = from_cli
            .iter()
            .zip(&before)
            .filter(|(now, then)| now != then)
            .map(|(now, _)| &now.0)
            .collect();
        assert_eq!(from_cli.len(), before.len(), "{removed}");
        assert_eq!(changed, [&path], "{removed}");
        let over_mcp = after(|dir| {
            let mut client = Client::start(dir.path(), &[]);
            let called = client.call(
                "update_issue",
                json!({"id": C, "remove_related": [removed]}),
            );
            assert!(!called.is_error, "{removed}: {called:?}");
            assert!(client.finish().success());
        });
        assert_eq!(over_mcp, from_cli, "{removed}");
    }

    // All three at once leave C without links.
    let from_cli = after(|dir| {
        let args = ["update", C, "--remove-related", B, "--remove-related", D];
        let (status, document) = run(dir, &[&args[..], &["--remove-related", UNKNOWN]].concat());
        assert_eq!(status, Some(0), "{document}");
        assert_eq!(document["related"], json!([]));
    });
    let over_mcp = after(|dir| {
        let mut client = Client::start(dir.path(), &[]);
        let called = client.call("update_issue", json!({"id": C, "remove_related": removals}));
        assert!(!called.is_error, "{called:?}");
        assert!(client.finish().success());
    });
    assert_eq!(over_mcp, from_cli);
    let c = &from_cli.iter().find(|(file, _)| *file == path).unwrap().1;
    assert!(!String::from_utf8_lossy(c).contains("related"), "{c:?}");
}

/// A fresh CLI read catches a lost append even if MCP reports a successful repair.
// @mara verifies REQ-RELATIONS
// @mara verifies REQ-DAMAGED-DATA
// @mara verifies REQ-SURFACE-PARITY
#[test]
fn mcp_removes_a_self_link_with_or_without_an_append() {
    for (arguments, expected_body) in [
        (json!({"id": A, "remove_related": [A]}), "Notes\n"),
        (
            json!({"id": A, "remove_related": [A], "append": "Repair note."}),
            "Notes\n\nRepair note.\n",
        ),
    ] {
        let (_dir, root) = project(&[(
            ".zban/zb-aaaaaa.md",
            "---\ntitle: Self-link\nstatus: todo\ntype: task\n\
             related:\n  - zb-aaaaaa\ncreated_at: 2026-01-01T00:00:01Z\n---\n\nNotes\n",
        )]);
        assert_eq!(shown(&root, A)["related"], json!([A]));

        let mut client = Client::start(&root, &[]);
        let updated = client.call("update_issue", arguments);
        assert!(!updated.is_error, "{updated:?}");
        assert_eq!(updated.document["related"], json!([]));
        assert!(client.finish().success());

        let saved = shown(&root, A);
        assert_eq!(saved["related"], json!([]));
        assert_eq!(saved["body"], expected_body);
    }
}

/// A request that would otherwise change the issue it updates, by an append
/// and the removal of a link that issue stores, still fails when it also
/// removes a link that a damaged issue may store, and writes nothing: in one
/// fixture the damaged issue is unreadable, in another its ID names two
/// files of which only one stores the link.
// @mara verifies REQ-BODY-EDITS
#[test]
fn a_failed_removal_writes_none_of_the_other_changes() {
    /// Stores a link to `A`, which the request removes.
    const E: &str = "zb-eeeeee";
    /// The damaged issue, which may store a link to `E`.
    const T: &str = "zb-tttttt";
    let base: [(&str, &str); 3] = [
        (".zban/config.toml", CONFIG),
        (
            ".zban/zb-aaaaaa.md",
            "---\ntitle: Linked\nstatus: todo\ntype: task\n\
             created_at: 2026-01-01T00:00:01Z\n---\n",
        ),
        (
            ".zban/zb-eeeeee.md",
            "---\ntitle: Updated\nstatus: todo\ntype: task\n\
             related:\n  - zb-aaaaaa\ncreated_at: 2026-01-01T00:00:02Z\n---\n\nNotes\n",
        ),
    ];
    let unreadable: &[(&str, &str)] = &[(
        ".zban/zb-tttttt.md",
        "---\ntitle: Conflicted\nstatus: todo\ntype: task\n\
         <<<<<<< HEAD\nrelated:\n  - zb-eeeeee\n=======\n>>>>>>> other\n\
         created_at: 2026-01-01T00:00:03Z\n---\n",
    )];
    let duplicated: &[(&str, &str)] = &[
        (
            ".zban/zb-tttttt.md",
            "---\ntitle: Open copy\nstatus: todo\ntype: task\n\
             related:\n  - zb-eeeeee\ncreated_at: 2026-01-01T00:00:03Z\n---\n",
        ),
        (
            ".zban/archive/zb-tttttt.md",
            "---\ntitle: Closed copy\nstatus: done\ntype: task\n\
             created_at: 2026-01-01T00:00:03Z\nclosed_at: 2026-01-02T00:00:00Z\n---\n",
        ),
    ];
    for (damage, code) in [(unreadable, "unreadable"), (duplicated, "ambiguous_id")] {
        let dir = temp_dir();
        write_files(dir.path(), &base);
        write_files(dir.path(), damage);
        let before = snapshot(dir.path(), &[]);
        let mut client = Client::start(dir.path(), &[]);
        let args = [
            "update",
            E,
            "--append",
            "More",
            "--remove-related",
            A,
            "--remove-related",
            T,
        ];
        let (status, from_cli) = run(&dir, &args);
        assert_eq!(status, Some(1), "{code}: {from_cli}");
        assert_eq!(from_cli["error"]["code"], code, "{from_cli}");
        assert_eq!(snapshot(dir.path(), &[]), before, "{code}: the CLI wrote");
        let called = client.call(
            "update_issue",
            json!({"id": E, "append": "More", "remove_related": [A, T]}),
        );
        assert!(called.is_error, "{code}: {called:?}");
        assert_eq!(called.document, from_cli, "{code}");
        assert!(client.finish().success());
        assert_eq!(snapshot(dir.path(), &[]), before, "{code}: MCP wrote");

        // Without the damaged target, the same request writes both changes.
        let (status, document) = run(&dir, &args[..6]);
        assert_eq!(status, Some(0), "{code}: {document}");
        assert_eq!(document["related"], json!([]), "{code}");
        assert_ne!(snapshot(dir.path(), &[]), before, "{code}");
    }
}
