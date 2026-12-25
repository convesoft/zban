//! Listing, its filters and `child_counts`, through the real
//! `zban` binary.

use crate::common::cli::{A, B, C, D, E, F, G, fixture};
use crate::common::{
    archived, error_code, issue, listed, ok, open, project, run_json, snapshot, stdout,
    write_files, zban,
};
use serde_json::{Value, json};

// @mara verifies REQ-LIST-FILTERS
// @mara verifies REQ-JSON-OUTPUT
#[test]
fn list_excerpts_show_the_first_matching_body_line() {
    let (_dir, root) = project(&[
        (
            open(A),
            issue(
                "Read files",
                "todo",
                "task",
                "",
                1,
                "Notes\n\t\n  İstanbul café 🦀  \nAnother café\n",
            ),
        ),
        (
            archived(F),
            issue("Café fix", "done", "task", "", 2, "Old café\n"),
        ),
    ]);
    let row = stdout(&zban(&root, &["list"]));
    assert_eq!(row.lines().count(), 1);
    assert!(row.starts_with(A));
    for args in [
        &["list"][..],
        &["list", "--search", ""],
        &["list", "--search", "READ"],
        &["list", "--search", "\t"],
    ] {
        assert_eq!(stdout(&zban(&root, args)), row);
        let result = ok(&root, args);
        assert_eq!(result["issues"][0]["id"], A);
        assert!(result["issues"][0].get("excerpt").is_none());
    }

    let args = ["list", "--search", "CAFÉ"];
    assert_eq!(
        stdout(&zban(&root, &args)),
        format!("{row}  İstanbul café 🦀\n")
    );
    let result = ok(&root, &["list", "--search", "CAFÉ", "--all"]);
    assert_eq!(crate::common::ids(&result), [A, F]);
    assert_eq!(
        result["issues"][0]["excerpt"],
        json!({"field": "body", "line": 3, "text": "İstanbul café 🦀"})
    );
    assert_eq!(
        result["issues"][1]["excerpt"],
        json!({"field": "body", "line": 1, "text": "Old café"})
    );
}

// @mara verifies REQ-LIST-FILTERS
#[test]
fn list_filters_select_issues_in_listing_order() {
    let (_dir, root) = fixture();
    for (args, expected) in [
        (&[][..], &[B, A, E, D, C][..]),
        (&["--all"], &[B, A, G, E, D, F, C]),
        (&["--status", "todo"], &[A, E, D]),
        (&["-s", "todo", "--status", "draft"], &[A, E, D, C]),
        (&["--status", "done"], &[F]),
        (&["--status", "done", "--status", "cancelled"], &[G, F]),
        (&["--type", "task"], &[A, D]),
        (&["--type", "task", "-t", "bug"], &[B, A, D]),
        (&["--type", "task", "--all"], &[A, G, D, F]),
        (&["--priority", "high"], &[A]),
        (&["--priority", "high", "--all"], &[A, G]),
        (&["--priority", "normal", "-p", "low"], &[E, D, C]),
        (&["--tag", "storage"], &[B, A]),
        (&["--tag", "cli"], &[B]),
        (&["--tag", "cli", "--all"], &[B, F]),
        (&["--tag", "storage", "--tag", "cli"], &[B, A]),
        (&["--parent", E], &[B, A]),
        (&["--parent", E, "--all"], &[B, A, F]),
        (&["--parent", "ZB-AAAAAA"], &[D]),
        (&["--parent", F, "--all"], &[]),
        (&["--ready"], &[A]),
        (&["--search", "frontmatter"], &[A]),
        (&["--search", "SEARCH"], &[C]),
        (&["--search", "storage"], &[E]),
        (&["--search", "old"], &[]),
        (&["--search", "old", "--all"], &[F]),
        (&["--type", "task", "--tag", "storage"], &[A]),
        (&["--status", "todo", "--priority", "normal"], &[E, D]),
        (&["--parent", E, "--type", "bug"], &[B]),
        (&["--ready", "--tag", "cli"], &[]),
        (&["--ready", "--all", "--search", "files"], &[A]),
    ] {
        assert_eq!(listed(&root, args), expected, "{args:?}");
    }

    let listing = ok(&root, &["list", "--all"]);
    let reasons = |id: &str| {
        let issue = listing["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|issue| issue["id"] == id)
            .unwrap();
        issue["not_ready"].clone()
    };
    assert_eq!(reasons(A), serde_json::json!([]));
    assert_eq!(reasons(D), serde_json::json!([format!("blocked_by:{B}")]));
    assert_eq!(reasons(C), serde_json::json!(["status"]));
    assert_eq!(reasons(E), serde_json::json!(["epic"]));
}

/// `--not-tag` leaves out every issue carrying any of its tags, even one that
/// `--tag` selects, and composes with the other filters. In the fixture, A
/// carries `storage`, B carries `storage` and `cli`, and the closed F carries
/// `cli`. The test adds H, a ready task carrying `cli`, so that ready work
/// holds an issue each exclusion keeps and one it drops. Each case keeps some
/// issues and drops others.
// @mara verifies REQ-LIST-FILTERS
#[test]
fn list_not_tag_leaves_out_issues_carrying_an_excluded_tag() {
    const H: &str = "zb-hhhhhh";
    let (_dir, root) = fixture();
    write_files(
        &root,
        &[(
            open(H).as_str(),
            issue("Tidy files", "todo", "task", "tags:\n  - cli\n", 8, "").as_str(),
        )],
    );
    for (args, expected) in [
        (&[][..], &[B, A, E, D, H, C][..]),
        (&["--all"], &[B, A, G, E, D, F, H, C]),
        (&["--not-tag", "cli"], &[A, E, D, C]),
        (&["--not-tag", "storage"], &[E, D, H, C]),
        (&["--not-tag", "cli", "--all"], &[A, G, E, D, C]),
        (&["--not-tag", "storage", "--all"], &[G, E, D, F, H, C]),
        (
            &["--not-tag", "cli", "--not-tag", "storage", "--all"],
            &[G, E, D, C],
        ),
        // A valid tag that no issue carries leaves out nothing.
        (&["--not-tag", "absent"], &[B, A, E, D, H, C]),
        // B carries both the wanted and the excluded tag.
        (&["--tag", "storage", "--not-tag", "cli"], &[A]),
        (&["--tag", "cli", "--not-tag", "storage", "--all"], &[F, H]),
        (&["--tag", "cli", "--not-tag", "cli", "--all"], &[]),
        (&["--ready"], &[A, H]),
        (&["--ready", "--not-tag", "cli"], &[A]),
        (&["--ready", "--not-tag", "storage"], &[H]),
        (&["--parent", E, "--not-tag", "cli", "--all"], &[A]),
        (&["--type", "task", "--not-tag", "storage"], &[D, H]),
        (&["--status", "todo", "--not-tag", "cli"], &[A, E, D]),
        (
            &["-s", "todo", "-s", "in-progress", "--not-tag", "storage"],
            &[E, D, H],
        ),
        (&["--search", "files"], &[A, D, H]),
        (&["--search", "files", "--not-tag", "storage"], &[D, H]),
        (&["--search", "files", "--not-tag", "cli"], &[A, D]),
    ] {
        assert_eq!(listed(&root, args), expected, "{args:?}");
    }

    // A value that no issue could carry is refused, in `--tag` as in
    // `--not-tag`, like an unknown status (`REQ-LIST-FILTERS`).
    let before = snapshot(&root.join(".zban"), &[]);
    for args in [
        &["list", "--not-tag", "Bad Tag"][..],
        &["list", "--not-tag", ""],
        &["list", "--not-tag", "cli", "--not-tag", "x-"],
        &["list", "--tag", "storage", "--not-tag", "CLI"],
        &["list", "--tag", "Storage"],
    ] {
        assert_eq!(error_code(&root, args), "invalid_value", "{args:?}");
    }
    assert_eq!(snapshot(&root.join(".zban"), &[]), before);
}

/// `-s`, `-t` and `-p` are short for `--status`, `--type` and `--priority`
/// in `list`, as in `create` and `update`.
// @mara verifies REQ-LIST-FILTERS
#[test]
fn list_short_options_select_what_the_long_options_select() {
    let (_dir, root) = fixture();
    for (short, long, expected) in [
        (
            &["-s", "todo"][..],
            &["--status", "todo"][..],
            &[A, E, D][..],
        ),
        (
            &["-s", "done", "-s", "cancelled"],
            &["--status", "done", "--status", "cancelled"],
            &[G, F],
        ),
        (&["-t", "task"], &["--type", "task"], &[A, D]),
        (
            &["-t", "task", "-t", "bug", "--all"],
            &["--type", "task", "--type", "bug", "--all"],
            &[B, A, G, D, F],
        ),
        (
            &["-p", "high", "--all"],
            &["--priority", "high", "--all"],
            &[A, G],
        ),
        (
            &["-s", "todo", "-t", "task", "-p", "normal"],
            &["--status", "todo", "--type", "task", "--priority", "normal"],
            &[D],
        ),
    ] {
        assert_eq!(listed(&root, long), expected, "{long:?}");
        assert_eq!(listed(&root, short), expected, "{short:?}");
    }
}

/// `list --parent` resolves its ID as `show` does, so a parent that cannot
/// be shown fails with the same code instead of listing nothing.
// @mara verifies REQ-LIST-FILTERS
#[test]
fn list_parent_fails_on_an_issue_show_cannot_find() {
    let (_dir, root) = fixture();
    write_files(
        &root,
        &[
            (
                ".zban/zb-kkkkkk.md",
                &issue("Invalid", "blocked", "task", "", 8, ""),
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
    for (parent, code) in [
        ("zb-000000", "not_found"),
        ("nonsense", "not_found"),
        ("zb-kkkkkk", "unreadable"),
        ("zb-wwwwww", "ambiguous_id"),
    ] {
        assert_eq!(error_code(&root, &["show", parent]), code, "{parent}");
        assert_eq!(
            error_code(&root, &["list", "--parent", parent]),
            code,
            "{parent}"
        );
    }
}

// @mara verifies REQ-JSON-OUTPUT
#[test]
fn child_counts_count_direct_children_only() {
    let (_dir, root) = fixture();
    let counts = |document: &Value, id: &str| {
        let issues = document["issues"].as_array().unwrap();
        let issue = issues.iter().find(|issue| issue["id"] == id).unwrap();
        issue["child_counts"].clone()
    };
    let listed = ok(&root, &["list", "--all"]);
    // E's grandchild D counts only for its parent A; the archived F counts.
    assert_eq!(counts(&listed, E), json!({"closed": 1, "total": 3}));
    assert_eq!(counts(&listed, A), json!({"closed": 0, "total": 1}));
    assert_eq!(counts(&listed, D), json!({"closed": 0, "total": 0}));
    let shown = ok(&root, &["show", E, D]);
    assert_eq!(counts(&shown, E), json!({"closed": 1, "total": 3}));
    assert_eq!(counts(&shown, D), json!({"closed": 0, "total": 0}));
    assert_eq!(shown["issues"][0]["children"], json!([B, A, F]));

    // Mutations return the counts, which follow the children's statuses:
    // `done` and `cancelled` children both count as closed, archived or not.
    let moved = ok(&root, &["update", G, "--parent", E]);
    assert_eq!(moved["child_counts"], json!({"closed": 0, "total": 0}));
    let closed = ok(&root, &["update", B, "-s", "done"]);
    assert_eq!(closed["child_counts"], json!({"closed": 0, "total": 0}));
    let tagged = ok(&root, &["update", E, "--add-tag", "epic"]);
    assert_eq!(tagged["child_counts"], json!({"closed": 3, "total": 4}));

    // An epic under an epic: each counts its direct children only.
    let sub_epic = ok(&root, &["create", "Sub epic", "-t", "epic", "--parent", E]);
    let sub_epic = sub_epic["id"].as_str().unwrap();
    let created = ok(&root, &["create", "Sub step", "--parent", sub_epic]);
    assert_eq!(created["child_counts"], json!({"closed": 0, "total": 0}));
    let listed = ok(&root, &["list"]);
    assert_eq!(counts(&listed, E), json!({"closed": 3, "total": 5}));
    assert_eq!(counts(&listed, sub_epic), json!({"closed": 0, "total": 1}));

    // A reparented child leaves its old parent's counts for its new one's.
    ok(&root, &["update", D, "--parent", E]);
    let listed = ok(&root, &["list"]);
    assert_eq!(counts(&listed, A), json!({"closed": 0, "total": 0}));
    assert_eq!(counts(&listed, E), json!({"closed": 3, "total": 6}));

    // Human output shows child progress only for issues with children.
    let text = stdout(&zban(&root, &["list"]));
    let line = |id: &str| text.lines().find(|line| line.starts_with(id)).unwrap();
    assert!(line(E).ends_with("  children 3/6 closed"), "{text}");
    assert!(
        line(A).ends_with("  [1/2]") && !line(A).contains("children"),
        "{text}"
    );
    let text = stdout(&zban(&root, &["show", E, A]));
    assert!(text.contains("\nchild_counts: 3/6 closed\n"), "{text}");
    assert_eq!(text.matches("child_counts").count(), 1, "{text}");
}

// @mara verifies REQ-DAMAGED-DATA
#[test]
fn an_ambiguous_child_is_left_out_of_child_counts_but_blocks_closing() {
    let (_dir, root) = project(&[
        (open(E), issue("Epic", "todo", "epic", "", 1, "")),
        (
            archived(F),
            issue("Old task", "done", "task", &format!("parent: {E}\n"), 2, ""),
        ),
        (
            open(A),
            issue("Twin", "todo", "task", &format!("parent: {E}\n"), 3, ""),
        ),
        (
            archived(A),
            issue("Twin", "done", "task", &format!("parent: {E}\n"), 3, ""),
        ),
    ]);
    let shown = ok(&root, &["show", E]);
    assert_eq!(
        shown["issues"][0]["child_counts"],
        json!({"closed": 1, "total": 1})
    );
    assert_eq!(shown["issues"][0]["children"], json!([F]));
    let warnings: Vec<_> = shown["warnings"].as_array().unwrap().iter().collect();
    assert_eq!(warnings.len(), 2, "{shown}");
    assert!(
        warnings
            .iter()
            .all(|warning| warning["code"] == "duplicate_id"
                && warning["path"]
                    .as_str()
                    .unwrap()
                    .ends_with(&format!("{A}.md"))),
        "{shown}"
    );
    assert_eq!(listed(&root, &["--all", "--parent", E]), [F]);
    let (status, refused) = run_json(&root, &["update", E, "-s", "done"]);
    assert_eq!(status, 1);
    assert_eq!(refused["error"]["code"], "open_children");
    let message = refused["error"]["message"].as_str().unwrap();
    assert!(message.contains(A), "{message}");
}
