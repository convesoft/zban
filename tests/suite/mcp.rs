//! An MCP client talks to the real `zban mcp` over
//! stdio, and its tool results equal the command line's JSON output.

use std::fs;
use std::path::Path;

use crate::common::mcp::{A, B, Client, E, Surfaces, error_code, fixture};
use crate::common::{ids, snapshot, temp_dir, write_files};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The tools of `REQ-MCP-STDIO`.
const TOOLS: &[&str] = &[
    "list_issues",
    "show_issues",
    "create_issue",
    "update_issue",
    "delete_issue",
    "check_issues",
];

// @mara verifies REQ-MCP-STDIO
#[test]
fn the_tool_list_matches_the_design() {
    let dir = temp_dir();
    fixture(dir.path());
    let mut client = Client::start(dir.path(), &[]);
    assert_eq!(client.initialized["serverInfo"]["name"], "zban");
    let capabilities = client.initialized["capabilities"].as_object().unwrap();
    assert_eq!(
        capabilities.keys().collect::<Vec<_>>(),
        ["tools"],
        "no resources or prompts"
    );
    let tools = client.tools();
    let names: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, TOOLS);
    for tool in &tools {
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object", "{tool}");
        assert_eq!(schema["additionalProperties"], false, "{tool}");
        assert!(schema["properties"]["directory"].is_object(), "{tool}");
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        assert!(!required.contains(&json!("directory")), "{tool}");
        assert!(!tool["description"].as_str().unwrap().is_empty(), "{tool}");
    }
    assert!(
        client
            .try_request(
                "tools/call",
                json!({"name": "init_project", "arguments": {}})
            )
            .is_err(),
        "no tool for init"
    );
    assert!(client.finish().success());
}

// @mara verifies REQ-SURFACE-PARITY
// @mara verifies REQ-LIST-FILTERS
// @mara verifies REQ-MCP-STDIO
#[test]
fn list_issues_returns_the_same_search_excerpts_as_the_cli() {
    let mut s = Surfaces::new();
    for (args, input) in [
        (&["list"][..], json!({})),
        (&["list", "--search", ""], json!({"search": ""})),
        (
            &["list", "--search", "blocked"],
            json!({"search": "blocked"}),
        ),
    ] {
        let (_, result) = s.both(args, "list_issues", input);
        let issues = result["issues"].as_array().unwrap();
        assert!(!issues.is_empty());
        assert!(issues.iter().all(|issue| issue.get("excerpt").is_none()));
    }
    let (_, result) = s.both(
        &["list", "--search", "STEP"],
        "list_issues",
        json!({"search": "STEP"}),
    );
    assert_eq!(ids(&result), [B]);
    assert_eq!(
        result["issues"][0]["excerpt"],
        json!({"field": "body", "line": 1, "text": "- [ ] Step"})
    );
    let body = format!("Notes\n{}İzmir", "界".repeat(160));
    s.both(
        &["create", "Old task", "--status", "done", "--body", &body],
        "create_issue",
        json!({"title": "Old task", "status": "done", "body": body}),
    );
    let (_, archived) = s.both(
        &["list", "--all", "--search", "İZMIR"],
        "list_issues",
        json!({"all": true, "search": "İZMIR"}),
    );
    assert_eq!(
        archived["issues"][0]["excerpt"],
        json!({"field": "body", "line": 2, "text": format!("…{}İzmir", "界".repeat(134))})
    );
}

// @mara verifies REQ-SURFACE-PARITY
// @mara verifies ADR-CLI-AND-MCP
#[test]
fn a_create_block_ready_update_close_check_flow_matches_the_cli() {
    let mut s = Surfaces::new();

    // Create, and block a second issue on the first.
    let (_, parse) = s.both(
        &[
            "create",
            "Parse files",
            "-t",
            "feature",
            "-p",
            "high",
            "--tag",
            "storage",
            "--parent",
            E,
            "--body",
            "- [ ] Read\n- [ ] Write",
        ],
        "create_issue",
        json!({"title": "Parse files", "type": "feature", "priority": "high",
               "tags": ["storage"], "parent": E, "body": "- [ ] Read\n- [ ] Write"}),
    );
    assert_eq!(parse["ready"], true);
    let parse = s.created(0);
    s.both(
        &[
            "create",
            "Write docs",
            "--blocked-by",
            &parse,
            "--discovered-from",
            A,
        ],
        "create_issue",
        json!({"title": "Write docs", "blocked_by": [parse], "discovered_from": A}),
    );
    let docs = s.created(1);

    // Ready work, in priority order, and why the rest is not ready.
    let (_, ready) = s.both(&["list", "--ready"], "list_issues", json!({"ready": true}));
    assert_eq!(ids(&ready), [parse.as_str(), A]);
    s.both(&["list"], "list_issues", json!({}));
    s.both(
        &[
            "list", "--type", "task", "--type", "epic", "--search", "TASK",
        ],
        "list_issues",
        json!({"type": ["task", "epic"], "search": "TASK"}),
    );
    // Of the open issues, only the first created one carries the tag.
    let (_, tagged) = s.both(
        &["list", "--tag", "storage"],
        "list_issues",
        json!({"tags": ["storage"]}),
    );
    assert_eq!(ids(&tagged), [parse.as_str()]);
    s.both(
        &["list", "--parent", E, "--tag", "storage"],
        "list_issues",
        json!({"parent": E, "tags": ["storage"]}),
    );

    // Work on the first issue.
    s.both(
        &["update", &parse, "-s", "in-progress", "--add-tag", "parser"],
        "update_issue",
        json!({"id": parse, "status": "in-progress", "add_tag": ["parser"]}),
    );
    s.both(
        &[
            "update",
            &parse,
            "--replace-old",
            "- [ ] Read",
            "--replace-new",
            "- [x] Read",
        ],
        "update_issue",
        json!({"id": parse, "replace_old": ["- [ ] Read"], "replace_new": ["- [x] Read"]}),
    );
    // Hand the work off and read the note back.
    s.both(
        &[
            "update",
            &parse,
            "--handoff",
            "- Next: write\n- Rejected: streaming",
        ],
        "update_issue",
        json!({"id": parse, "handoff": "- Next: write\n- Rejected: streaming"}),
    );
    let (_, listed) = s.both(&["list"], "list_issues", json!({}));
    assert!(listed["issues"][0]["handoff_at"].is_string(), "{listed}");
    let (_, shown) = s.both(&["show", &parse], "show_issues", json!({"ids": [parse]}));
    assert_eq!(
        shown["issues"][0]["handoff"]["text"],
        "- Next: write\n- Rejected: streaming\n"
    );

    let (status, refused) = s.both(
        &["update", &parse, "-s", "done"],
        "update_issue",
        json!({"id": parse, "status": "done"}),
    );
    assert_eq!(
        (status, &refused["error"]["code"]),
        (1, &json!("unchecked_items"))
    );

    // Close it, replacing the handoff with a summary.
    let (_, closed) = s.both(
        &[
            "update",
            &parse,
            "--replace-old",
            "- [ ] Write",
            "--replace-new",
            "- [x] Write",
            "--append",
            "## Summary of Changes\n\nDone.",
            "--no-handoff",
            "-s",
            "done",
            "--no-parent",
        ],
        "update_issue",
        json!({"id": parse, "replace_old": ["- [ ] Write"], "replace_new": ["- [x] Write"],
               "append": "## Summary of Changes\n\nDone.", "no_handoff": true,
               "status": "done", "no_parent": true}),
    );
    assert!(closed["path"].as_str().unwrap().contains("/archive/"));
    let (_, ready) = s.both(&["list", "--ready"], "list_issues", json!({"ready": true}));
    assert_eq!(ids(&ready), [docs.as_str(), A]);
    s.both(
        &["list", "--status", "done"],
        "list_issues",
        json!({"status": ["done"]}),
    );
    s.both(&["list", "--all"], "list_issues", json!({"all": true}));
    let (_, shown) = s.both(
        &["show", &parse, &docs.to_uppercase(), A],
        "show_issues",
        json!({"ids": [parse, docs.to_uppercase(), A]}),
    );
    assert_eq!(shown["issues"][0]["blocks"], json!([docs]));
    assert_eq!(shown["issues"][0]["handoff"], Value::Null);
    let body = shown["issues"][0]["body"].as_str().unwrap();
    assert!(
        body.ends_with("\n\n## Summary of Changes\n\nDone.\n"),
        "{body}"
    );
    assert!(!body.contains("Rejected"), "{body}");

    // Check, then remove what the flow created.
    let (_, checked) = s.both(&["check"], "check_issues", json!({}));
    assert_eq!(checked, json!({"findings": []}));
    s.both(&["check", "--fix"], "check_issues", json!({"fix": true}));
    s.both(&["delete", &docs], "delete_issue", json!({"id": docs}));
    s.both(&["delete", &parse], "delete_issue", json!({"id": parse}));

    let files = |root: &Path| snapshot(&root.join(".zban"), &[]);
    assert_eq!(files(&s.cli), files(&s.mcp));
}

// @mara verifies REQ-READY
// @mara verifies REQ-SURFACE-PARITY
#[test]
fn a_draft_ancestor_holds_back_its_descendants_on_both_surfaces() {
    let mut s = Surfaces::new();
    s.both(
        &["create", "Planned epic", "-t", "epic", "-s", "draft"],
        "create_issue",
        json!({"title": "Planned epic", "type": "epic", "status": "draft"}),
    );
    let epic = s.created(0);
    let held_back = json!([format!("ancestor_draft:{epic}")]);
    let (_, step) = s.both(
        &["create", "Planned step", "-p", "high", "--parent", &epic],
        "create_issue",
        json!({"title": "Planned step", "priority": "high", "parent": epic}),
    );
    assert_eq!(step["ready"], false);
    assert_eq!(step["not_ready"], held_back);
    let step = s.created(1);
    // The draft holds back the whole subtree, not only its children.
    let (_, sub) = s.both(
        &["create", "Sub-step", "--parent", &step],
        "create_issue",
        json!({"title": "Sub-step", "parent": step}),
    );
    assert_eq!(sub["not_ready"], held_back);
    let sub = s.created(2);
    let (_, ready) = s.both(&["list", "--ready"], "list_issues", json!({"ready": true}));
    assert_eq!(ids(&ready), [A]);
    s.both(
        &["update", &epic, "-s", "todo"],
        "update_issue",
        json!({"id": epic, "status": "todo"}),
    );
    let (_, ready) = s.both(&["list", "--ready"], "list_issues", json!({"ready": true}));
    assert_eq!(ids(&ready), [step.as_str(), sub.as_str(), A]);

    // Child progress counts direct children only, alike on both surfaces.
    s.both(
        &["update", &sub, "-s", "done"],
        "update_issue",
        json!({"id": sub, "status": "done"}),
    );
    let (_, shown) = s.both(
        &["show", &epic, &step],
        "show_issues",
        json!({"ids": [epic, step]}),
    );
    let counts = |n: usize| shown["issues"][n]["child_counts"].clone();
    assert_eq!(counts(0), json!({"closed": 0, "total": 1}));
    assert_eq!(counts(1), json!({"closed": 1, "total": 1}));
}

/// `not_tags` leaves out the issues that `list --not-tag` leaves out, alone,
/// repeated and combined with `tags`, `ready`, `parent`, `type`, `priority`
/// and `all`, and refuses an invalid tag as the command line does, without
/// writing. Every listing with `not_tags` keeps some issues and drops others.
// @mara verifies REQ-LIST-FILTERS
// @mara verifies REQ-SURFACE-PARITY
#[test]
fn not_tags_leaves_out_what_not_tag_leaves_out() {
    let mut s = Surfaces::new();
    // Distinct priorities order the new issues alike in both projects, whose
    // IDs differ. Two of them are children of the epic E.
    for (title, priority, parent, tags) in [
        ("Maintainer chore", "critical", None, &["maintainer"][..]),
        ("Slow storage test", "high", Some(E), &["slow", "storage"]),
        ("Storage fix", "normal", None, &["storage"]),
        (
            "Storage release",
            "deferred",
            Some(E),
            &["storage", "maintainer"],
        ),
    ] {
        let mut args = vec!["create", title, "-p", priority];
        let mut arguments = json!({"title": title, "priority": priority, "tags": tags});
        if let Some(parent) = parent {
            args.extend(["--parent", parent]);
            arguments["parent"] = json!(parent);
        }
        for tag in tags {
            args.extend(["--tag", tag]);
        }
        s.both(&args, "create_issue", arguments);
    }
    let [chore, slow, fix, release] = [0, 1, 2, 3].map(|n| s.created(n));
    let [chore, slow, fix, release] = [&chore, &slow, &fix, &release].map(String::as_str);
    let listings = |closed: bool| -> Vec<(&[&str], Value, Vec<&str>)> {
        if closed {
            // After `chore` is closed.
            return vec![
                (
                    &["--all"],
                    json!({"all": true}),
                    vec![chore, slow, B, E, fix, A, release],
                ),
                (
                    &["--all", "--not-tag", "storage"],
                    json!({"all": true, "not_tags": ["storage"]}),
                    vec![chore, B, E, A],
                ),
                (
                    &["--not-tag", "storage"],
                    json!({"not_tags": ["storage"]}),
                    vec![B, E, A],
                ),
            ];
        }
        vec![
            (&[], json!({}), vec![chore, slow, B, E, fix, A, release]),
            (
                &["--not-tag", "maintainer"],
                json!({"not_tags": ["maintainer"]}),
                vec![slow, B, E, fix, A],
            ),
            (
                &["--not-tag", "maintainer", "--not-tag", "slow"],
                json!({"not_tags": ["maintainer", "slow"]}),
                vec![B, E, fix, A],
            ),
            // `release` carries both the wanted and an excluded tag.
            (
                &["--tag", "storage", "--not-tag", "maintainer"],
                json!({"tags": ["storage"], "not_tags": ["maintainer"]}),
                vec![slow, fix],
            ),
            (
                &["--ready"],
                json!({"ready": true}),
                vec![chore, slow, fix, A, release],
            ),
            (
                &["--ready", "--not-tag", "storage"],
                json!({"ready": true, "not_tags": ["storage"]}),
                vec![chore, A],
            ),
            (&["--parent", E], json!({"parent": E}), vec![slow, release]),
            (
                &["--parent", E, "--not-tag", "maintainer"],
                json!({"parent": E, "not_tags": ["maintainer"]}),
                vec![slow],
            ),
            (
                &["--type", "task", "--not-tag", "storage"],
                json!({"type": ["task"], "not_tags": ["storage"]}),
                vec![chore, B, A],
            ),
            (
                &["-p", "critical", "-p", "high", "--not-tag", "slow"],
                json!({"priority": ["critical", "high"], "not_tags": ["slow"]}),
                vec![chore],
            ),
        ]
    };
    for (args, arguments, expected) in listings(false) {
        let (_, listed) = s.both(&[&["list"], args].concat(), "list_issues", arguments);
        assert_eq!(ids(&listed), expected, "{args:?}");
    }

    let before = [&s.cli, &s.mcp].map(|root| snapshot(&root.join(".zban"), &[]));
    for (args, arguments) in [
        (
            &["list", "--not-tag", "Bad Tag"][..],
            json!({"not_tags": ["Bad Tag"]}),
        ),
        (
            &["list", "--not-tag", "slow", "--not-tag", ""],
            json!({"not_tags": ["slow", ""]}),
        ),
        (&["list", "--tag", "Storage"], json!({"tags": ["Storage"]})),
    ] {
        let (status, document) = s.both(args, "list_issues", arguments);
        assert_eq!(status, 1, "{args:?}");
        assert_eq!(document["error"]["code"], "invalid_value", "{args:?}");
    }
    let after = [&s.cli, &s.mcp].map(|root| snapshot(&root.join(".zban"), &[]));
    assert_eq!(after, before);

    s.both(
        &["update", chore, "-s", "done"],
        "update_issue",
        json!({"id": chore, "status": "done"}),
    );
    for (args, arguments, expected) in listings(true) {
        let (_, listed) = s.both(&[&["list"], args].concat(), "list_issues", arguments);
        assert_eq!(ids(&listed), expected, "{args:?}");
    }
}

// @mara verifies REQ-CHECK
#[test]
fn a_check_that_finds_errors_is_a_result() {
    let mut s = Surfaces::new();
    let closed = "---\ntitle: Closed\nstatus: done\ntype: task\n\
                  created_at: 2026-01-01T00:00:04Z\nclosed_at: 2026-01-02T00:00:00Z\n---\n";
    for root in [&s.cli, &s.mcp] {
        write_files(root, &[(".zban/zb-cccccc.md", closed)]);
    }
    let (status, checked) = s.both(&["check"], "check_issues", json!({}));
    assert_eq!(status, 1);
    assert_eq!(checked["findings"][0]["code"], "misplaced", "{checked}");
    let (status, fixed) = s.both(&["check", "--fix"], "check_issues", json!({"fix": true}));
    assert_eq!((status, fixed), (0, json!({"findings": []})));
    assert!(s.mcp.join(".zban/archive/zb-cccccc.md").is_file());
}

/// The whole text of the instructions outside a project.
const NOTE_OUTSIDE_A_PROJECT: &str = "\
zban tracks issues as Markdown files in `.zban/` directories. No zban project
was found where this server started, so pass `directory`, the absolute path
of a directory inside the project, to every tool. Run `zban prime -C <dir>`
to read the full zban workflow guide for that project.
";

// @mara verifies REQ-MCP-STDIO
#[test]
fn outside_a_project_every_tool_needs_a_directory() {
    let outside = temp_dir();
    let dir = temp_dir();
    let project = dir.path();
    fixture(project);

    let mut client = Client::start(outside.path(), &[]);
    assert_eq!(client.instructions(), NOTE_OUTSIDE_A_PROJECT);
    for (tool, arguments) in [
        ("list_issues", json!({})),
        ("show_issues", json!({"ids": [A]})),
        ("create_issue", json!({"title": "Lost"})),
        ("update_issue", json!({"id": A, "status": "done"})),
        ("delete_issue", json!({"id": A})),
        ("check_issues", json!({})),
    ] {
        let called = client.call(tool, arguments.clone());
        assert_eq!(error_code(&called), "project_not_found", "{tool}");
        let message = called.document["error"]["message"].as_str().unwrap();
        assert!(message.contains("`directory`"), "{tool}: {message}");

        // The same call with a `directory` inside the project works.
        let mut arguments = arguments;
        arguments["directory"] = json!(project.join(".zban").to_str().unwrap());
        let called = client.call(tool, arguments);
        let code = called.document["error"]["code"].as_str();
        assert!(
            !called.is_error || code == Some("referenced"),
            "{tool}: {:?}",
            called.document
        );
    }
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    assert!(client.finish().success());
}

// @mara verifies REQ-MCP-STDIO
#[test]
fn directory_chooses_the_project_on_every_call() {
    // The server starts in `main`; `worktree` is a copy of it, as a Git
    // worktree would be, and `other` is an unrelated project.
    let dirs = [temp_dir(), temp_dir(), temp_dir()];
    let [main, worktree, other] = dirs.each_ref().map(TempDir::path);
    fixture(main);
    fixture(worktree);
    write_files(
        other,
        &[(".zban/config.toml", "format_version = 1\nprefix = \"ot\"\n")],
    );
    fs::create_dir_all(worktree.join("src/deep")).unwrap();
    let main_before = snapshot(main, &[]);
    let path = |dir: &Path| fs::canonicalize(dir).unwrap().to_str().unwrap().to_owned();

    let mut client = Client::start(main, &[]);
    let in_worktree = path(&worktree.join("src/deep"));
    let created = client.call(
        "create_issue",
        json!({"directory": in_worktree, "title": "Only in the worktree", "blocked_by": [A]}),
    );
    assert!(!created.is_error, "{:?}", created.document);
    let id = created.document["id"].as_str().unwrap().to_owned();
    assert!(worktree.join(format!(".zban/{id}.md")).is_file());
    let updated = client.call(
        "update_issue",
        json!({"directory": in_worktree, "id": A, "status": "done"}),
    );
    assert!(
        updated.document["path"]
            .as_str()
            .unwrap()
            .starts_with(&path(worktree))
    );
    assert!(worktree.join(".zban/archive/zb-aaaaaa.md").is_file());

    // Without `directory`, the server's own project, which is unchanged.
    let listed = client.call("list_issues", json!({"all": true}));
    assert!(!ids(&listed.document).contains(&id));
    assert_eq!(snapshot(main, &[]), main_before);
    let listed = client.call("list_issues", json!({"directory": path(worktree)}));
    assert!(ids(&listed.document).contains(&id));

    // Another project, with its own prefix.
    let created = client.call(
        "create_issue",
        json!({"directory": path(other), "title": "Other"}),
    );
    assert!(created.document["id"].as_str().unwrap().starts_with("ot-"));
    let shown = client.call("show_issues", json!({"directory": path(other), "ids": [A]}));
    assert_eq!(error_code(&shown), "not_found");
    assert_eq!(snapshot(main, &[]), main_before);
    assert!(client.finish().success());

    // A server started elsewhere with `-C` uses that project by default.
    let outside = temp_dir();
    let mut client = Client::start(outside.path(), &["-C", &path(worktree)]);
    let listed = client.call("list_issues", json!({}));
    assert!(ids(&listed.document).contains(&id));
}
