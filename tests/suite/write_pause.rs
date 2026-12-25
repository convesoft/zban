//! The pause point of the write path in a debug build
//! (`ADR-DEBUG-PAUSE-POINT`). In the real binary a write stops once its
//! temporary file is written and before it locks for an archive move.
//! Removing `paused` resumes the write. A release build has none of it,
//! which a check on a release binary shows, as `ADR-DEBUG-PAUSE-POINT` says.

#![cfg(debug_assertions)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::common::{Running, file_text, names, project, stdout, temp_dir, zban};
use serde_json::Value;

fn successful_json(output: Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    serde_json::from_str(&stdout(&output)).unwrap()
}

// @mara verifies ADR-DEBUG-PAUSE-POINT
#[test]
fn library_writes_ignore_an_inherited_pause() {
    if let Some(root) = std::env::var_os("ZBAN_TEST_LIBRARY_ROOT") {
        let root = Path::new(&root);
        assert_eq!(
            std::env::var_os("ZBAN_TEST_PAUSE").unwrap(),
            root.join("missing")
        );
        zban::Project::init(root, None).unwrap();
        return;
    }

    // Set the variable only in a child so parallel tests keep their environment.
    let dir = temp_dir();
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args([
            "--exact",
            "write_pause::library_writes_ignore_an_inherited_pause",
        ])
        .env("ZBAN_TEST_LIBRARY_ROOT", dir.path());
    let output = Running::spawn(&mut child, Some(&dir.path().join("missing"))).finish();
    assert!(output.status.success(), "{output:?}");
    assert!(dir.path().join(".zban/config.toml").is_file());
}

// @mara verifies REQ-NO-LOST-UPDATES
// @mara verifies ADR-WRITE-LOCK
// @mara verifies REQ-CHECK
#[test]
fn a_stale_move_by_check_leaves_a_reopened_issue_in_place() {
    let (_dir, root) = project(&[(".zban/zb-aaaaaa.md", file_text("done", "", ""))]);
    let path = root.join(".zban/zb-aaaaaa.md");
    let pauses = temp_dir();
    let mut child = Running::start(&root, Some(pauses.path()), &["check", "--fix", "--json"]);
    assert_eq!(child.paused(), path);
    successful_json(zban(
        &root,
        &["update", "zb-aaaaaa", "--status", "todo", "--json"],
    ));
    let reopened = fs::read(&path).unwrap();
    child.resume();
    let output = child.finish();
    assert!(!output.status.success(), "{output:?}");
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(printed["error"]["code"], "conflict", "{printed}");
    assert!(
        printed["error"]["message"]
            .as_str()
            .unwrap()
            .contains("retry")
    );
    assert_eq!(fs::read(path).unwrap(), reopened);
    assert!(!root.join(".zban/archive/zb-aaaaaa.md").exists());
}

// @mara verifies REQ-NO-LOST-UPDATES
// @mara verifies REQ-AUTO-ARCHIVE
// @mara verifies ADR-WRITE-LOCK
#[test]
fn a_stale_move_after_a_close_preserves_both_appends_without_advising_retry() {
    let (_dir, root) = project(&[(".zban/zb-aaaaaa.md", file_text("todo", "", ""))]);
    let path = root.join(".zban/zb-aaaaaa.md");
    let pauses = temp_dir();
    let mut child = Running::start(
        &root,
        Some(pauses.path()),
        &[
            "update",
            "zb-aaaaaa",
            "--status",
            "done",
            "--append",
            "First",
            "--json",
        ],
    );
    child.paused();
    child.resume();
    assert_eq!(child.paused(), path);
    successful_json(zban(
        &root,
        &["update", "zb-aaaaaa", "--append", "Second", "--json"],
    ));
    let edited = fs::read_to_string(&path).unwrap();
    assert!(edited.ends_with("First\n\nSecond\n"), "{edited}");
    child.resume();
    let output = child.finish();
    assert!(!output.status.success(), "{output:?}");
    let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(printed["error"]["code"], "io", "{printed}");
    let message = printed["error"]["message"].as_str().unwrap();
    assert!(
        message.contains(&format!("wrote {}", path.display())),
        "{message}"
    );
    assert_eq!(
        message.matches("do not repeat the command").count(),
        1,
        "{message}"
    );
    assert!(message.contains("zban check --fix"), "{message}");
    assert!(!message.contains("retry"), "{message}");
    let archived = root.join(".zban/archive/zb-aaaaaa.md");
    assert_eq!(fs::read_to_string(path).unwrap(), edited);
    assert!(!archived.exists());
    successful_json(zban(&root, &["check", "--fix", "--json"]));
    assert_eq!(fs::read_to_string(archived).unwrap(), edited);
}

// @mara verifies ADR-DEBUG-PAUSE-POINT
#[test]
fn a_write_stops_at_the_pause_point_until_paused_is_removed() {
    let dir = temp_dir();
    let root = dir.path();
    let pauses = temp_dir();
    assert!(zban(root, &["init"]).status.success());
    let zban_dir = root.join(".zban");

    // Create: the temporary file is written in full and has no issue name yet.
    let mut child = Running::start(root, Some(pauses.path()), &["create", "Paused", "--json"]);
    let temporary = child.paused();
    assert_eq!(temporary.parent(), Some(zban_dir.as_path()));
    let staged = fs::read_to_string(&temporary).unwrap();
    assert!(staged.contains("title: Paused\n"), "{staged}");
    let name = temporary
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert_eq!(names(&zban_dir), [name, "config.toml".to_owned()]);
    assert!(child.is_running(), "zban went on");
    child.resume();
    let created = successful_json(child.finish());
    let path = PathBuf::from(created["path"].as_str().unwrap());
    assert_eq!(fs::read_to_string(&path).unwrap(), staged);
    assert!(!temporary.exists());
    assert_eq!(names(pauses.path()), Vec::<String>::new());

    // Update: the issue keeps its bytes until the write goes on.
    let id = created["id"].as_str().unwrap();
    let before = fs::read_to_string(&path).unwrap();
    let mut child = Running::start(
        root,
        Some(pauses.path()),
        &["update", id, "--append", "Resumed.", "--json"],
    );
    let temporary = child.paused();
    assert_eq!(temporary.parent(), Some(zban_dir.as_path()));
    let staged = fs::read_to_string(&temporary).unwrap();
    assert!(staged.ends_with("Resumed.\n"), "{staged}");
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
    assert!(child.is_running(), "zban went on");
    child.resume();
    successful_json(child.finish());
    assert_eq!(fs::read_to_string(&path).unwrap(), staged);
    assert!(!temporary.exists());
    assert_eq!(names(pauses.path()), Vec::<String>::new());

    // An empty value names no directory: the write ends without pausing,
    // where a relative path would have put `paused` in the project root.
    let child = Running::start(root, Some(Path::new("")), &["create", "Unpaused", "--json"]);
    let output = child.finish();
    assert!(output.status.success(), "{output:?}");
    assert!(!root.join("paused").exists());
}

// @mara verifies ADR-DEBUG-PAUSE-POINT
#[test]
fn a_marker_that_cannot_be_created_fails_the_write_and_leaves_no_file() {
    let dir = temp_dir();
    let root = dir.path();
    let pauses = temp_dir();
    assert!(zban(root, &["init"]).status.success());
    // A directory named `paused` cannot be replaced by the marker.
    let marker = pauses.path().join("paused");
    fs::create_dir(&marker).unwrap();

    let child = Running::start(
        root,
        Some(pauses.path()),
        &["create", "Unwritten", "--json"],
    );
    let output = child.finish();
    assert!(!output.status.success(), "{output:?}");
    let error: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(error["error"]["code"], "io", "{error}");
    let message = error["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!("{}: ", marker.display())),
        "{message}"
    );
    assert_eq!(names(pauses.path()), ["paused"]);
    assert_eq!(names(&root.join(".zban")), ["config.toml"]);
}
