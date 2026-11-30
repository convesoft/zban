//! `VER-ISSUE-FILES`: the tag rule of `DES-ISSUE-FILE` holds at every place
//! the real binary and the MCP server take a tag, including a tag to remove
//! (`VER-CLI`, `VER-SURFACE-PARITY`). Each fixture holds tags the rule
//! accepts beside tags it refuses, so the tests fail if the rule were
//! ignored or applied too broadly.

mod common;

use std::path::Path;

use common::mcp::Client;
use common::{snapshot, stderr, temp_dir, write_files, zban};
use serde_json::{Value, json};

const CONFIG: &str = "format_version = 1\nprefix = \"zb\"\n";

/// Tags the rule accepts: words of ASCII lowercase letters and ASCII digits
/// joined by single hyphens, starting with a letter.
const ACCEPTED: [&str; 6] = [
    "x",
    "storage",
    "release-2",
    "a1b2",
    "multi-word-tag",
    "v2-rc1",
];

/// Tags the rule refuses: non-ASCII lowercase letters, first or later, and a
/// trailing hyphen.
const REFUSED: [&str; 5] = ["é", "café", "naïve-tag", "wip-", "release-2-"];

/// The rule as the `invalid_value` message states it.
const RULE: &str = "use words of ASCII lowercase letters (a-z) and ASCII digits (0-9) joined by single hyphens, starting with a letter";

/// One request, as command-line arguments and as an MCP tool call.
struct Request {
    args: Vec<String>,
    tool: &'static str,
    arguments: Value,
}

fn request(args: &[&str], tool: &'static str, arguments: Value) -> Request {
    Request {
        args: args.iter().map(|&arg| arg.to_owned()).collect(),
        tool,
        arguments,
    }
}

/// Runs `zban --json` with the request's arguments in `dir`.
fn cli(dir: &Path, request: &Request) -> Value {
    let args: Vec<&str> = ["--json"]
        .into_iter()
        .chain(request.args.iter().map(String::as_str))
        .collect();
    let output = zban(dir, &args);
    let document: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{args:?}: {error}: {}", stderr(&output)));
    // A check that finds errors also exits with status 1.
    let failed = document.get("error").is_some()
        || document["findings"]
            .as_array()
            .is_some_and(|findings| findings.iter().any(|f| f["severity"] == "error"));
    assert_eq!(output.status.code(), Some(i32::from(failed)), "{args:?}");
    document
}

/// Calls the request's tool on `client`.
fn mcp(client: &mut Client, request: &Request) -> Value {
    let called = client.call(request.tool, request.arguments.clone());
    let failed = called.document.get("error").is_some();
    assert_eq!(called.is_error, failed, "{}: {called:?}", request.tool);
    called.document
}

fn titles(listing: &Value) -> Vec<&str> {
    listing["issues"]
        .as_array()
        .unwrap_or_else(|| panic!("a listing: {listing}"))
        .iter()
        .map(|issue| issue["title"].as_str().unwrap())
        .collect()
}

fn assert_refused(document: &Value, tag: &str, what: &str) {
    assert_eq!(
        document["error"]["code"], "invalid_value",
        "{what}: {document}"
    );
    let message = document["error"]["message"].as_str().unwrap();
    assert_eq!(message, format!("invalid tag {tag:?}: {RULE}"), "{what}");
}

/// Drives create, update, list and check through `call` in the project at
/// `dir`: accepted tags are stored and filter, refused tags fail with
/// `invalid_value` and write nothing, and check reports exactly the files
/// carrying a refused tag.
fn exercise(dir: &Path, call: &mut dyn FnMut(&Request) -> Value) {
    let mut args = vec!["create", "Tagged"];
    for tag in ACCEPTED {
        args.extend(["--tag", tag]);
    }
    let created = call(&request(
        &args,
        "create_issue",
        json!({"title": "Tagged", "tags": ACCEPTED}),
    ));
    assert_eq!(created["tags"], json!(ACCEPTED), "{created}");
    let id = created["id"].as_str().unwrap().to_owned();
    call(&request(
        &["create", "Untagged"],
        "create_issue",
        json!({"title": "Untagged"}),
    ));

    let updated = call(&request(
        &["update", &id, "--add-tag", "y-2"],
        "update_issue",
        json!({"id": id, "add_tag": ["y-2"]}),
    ));
    assert_eq!(
        updated["tags"].as_array().unwrap().last(),
        Some(&json!("y-2"))
    );

    for tag in ACCEPTED.into_iter().chain(["y-2"]) {
        let listed = call(&request(
            &["list", "--tag", tag],
            "list_issues",
            json!({"tags": [tag]}),
        ));
        assert_eq!(titles(&listed), ["Tagged"], "--tag {tag}");
        let listed = call(&request(
            &["list", "--not-tag", tag],
            "list_issues",
            json!({"not_tags": [tag]}),
        ));
        assert_eq!(titles(&listed), ["Untagged"], "--not-tag {tag}");
    }

    let before = snapshot(dir, &[]);
    // Removing a valid tag the issue does not carry changes nothing.
    let unchanged = call(&request(
        &["update", &id, "--remove-tag", "absent"],
        "update_issue",
        json!({"id": id, "remove_tag": ["absent"]}),
    ));
    assert_eq!(unchanged["tags"], updated["tags"], "{unchanged}");
    assert!(before == snapshot(dir, &[]), "a no-op removal wrote a file");
    for tag in REFUSED {
        // An accepted tag beside the refused one does not save the request.
        let refused = call(&request(
            &["create", "Refused", "--tag", "storage", "--tag", tag],
            "create_issue",
            json!({"title": "Refused", "tags": ["storage", tag]}),
        ));
        assert_refused(&refused, tag, "create");
        let refused = call(&request(
            &["update", &id, "--add-tag", "z", "--add-tag", tag],
            "update_issue",
            json!({"id": id, "add_tag": ["z", tag]}),
        ));
        assert_refused(&refused, tag, "update");
        // A tag to remove is refused alone and beside one the issue carries,
        // which the request would otherwise remove.
        for tags in [vec![tag], vec!["storage", tag]] {
            let mut args = vec!["update", &id];
            for &tag in &tags {
                args.extend(["--remove-tag", tag]);
            }
            let refused = call(&request(
                &args,
                "update_issue",
                json!({"id": id, "remove_tag": tags}),
            ));
            assert_refused(&refused, tag, &format!("update --remove-tag {tags:?}"));
        }
        // Each filter refuses the tag alone and beside an accepted one.
        for (option, parameter) in [("--tag", "tags"), ("--not-tag", "not_tags")] {
            for tags in [vec![tag], vec!["storage", tag]] {
                let mut args = vec!["list"];
                for &tag in &tags {
                    args.extend([option, tag]);
                }
                let refused = call(&request(&args, "list_issues", json!({ parameter: tags })));
                assert_refused(&refused, tag, &format!("list {option} {tags:?}"));
            }
        }
    }
    // Added tags are checked before removed tags (`DES-CLI`).
    let refused = call(&request(
        &["update", &id, "--remove-tag", "café", "--add-tag", "wip-"],
        "update_issue",
        json!({"id": id, "remove_tag": ["café"], "add_tag": ["wip-"]}),
    ));
    assert_refused(&refused, "wip-", "an added and a removed tag");
    assert!(before == snapshot(dir, &[]), "a refused tag wrote a file");

    // The removal the refused requests carried works once it is valid.
    let removed = call(&request(
        &["update", &id, "--remove-tag", "storage"],
        "update_issue",
        json!({"id": id, "remove_tag": ["storage"]}),
    ));
    assert!(
        !removed["tags"]
            .as_array()
            .unwrap()
            .contains(&json!("storage")),
        "{removed}"
    );

    // Hand-written files that carry a refused tag between accepted ones.
    let files: Vec<(String, &str)> = REFUSED
        .iter()
        .enumerate()
        .map(|(n, &tag)| (format!(".zban/zb-bbbbb{n}.md"), tag))
        .collect();
    for (path, tag) in &files {
        let content = format!(
            "---\ntitle: Hand-written\nstatus: todo\ntype: task\ntags:\n  - storage\n  - \"{tag}\"\n  - release-2\ncreated_at: 2026-11-11T20:00:00Z\n---\n"
        );
        write_files(dir, &[(path, &content)]);
    }
    let checked = call(&request(&["check"], "check_issues", json!({})));
    let findings = checked["findings"].as_array().unwrap();
    assert_eq!(findings.len(), REFUSED.len(), "{checked}");
    for (path, tag) in files {
        let finding = findings
            .iter()
            .find(|finding| finding["path"].as_str().unwrap().ends_with(&path))
            .unwrap_or_else(|| panic!("no finding for {path}: {checked}"));
        assert_eq!(finding["severity"], "error");
        assert_refused(&json!({"error": finding}), tag, "check");
    }
}

// @mara implements VER-ISSUE-FILES
// @mara implements VER-CLI
#[test]
fn the_command_line_takes_exactly_the_tags_the_rule_accepts() {
    let dir = temp_dir();
    write_files(dir.path(), &[(".zban/config.toml", CONFIG)]);
    exercise(dir.path(), &mut |request| cli(dir.path(), request));
}

// @mara implements VER-ISSUE-FILES
// @mara implements VER-SURFACE-PARITY
#[test]
fn the_mcp_server_takes_exactly_the_tags_the_rule_accepts() {
    let dir = temp_dir();
    write_files(dir.path(), &[(".zban/config.toml", CONFIG)]);
    let mut client = Client::start(dir.path(), &[]);
    exercise(dir.path(), &mut |request| mcp(&mut client, request));
    assert!(client.finish().success());
}
