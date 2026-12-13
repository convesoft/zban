//! The pause point of the write path in a debug build
//! (`ADR-DEBUG-PAUSE-POINT`), through the real binary: a write stops once its
//! temporary file is written, before it is renamed or linked into place, and
//! completes once the test removes `paused`. A release build has none of it,
//! which a check on a release binary shows, as `ADR-DEBUG-PAUSE-POINT` says.

#![cfg(debug_assertions)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use common::{Running, names, stdout, temp_dir, zban};
use serde_json::Value;

fn successful_json(output: Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    serde_json::from_str(&stdout(&output)).unwrap()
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
