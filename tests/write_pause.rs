//! The pause point of the write path in a debug build
//! (`ADR-DEBUG-PAUSE-POINT`), through the real binary: a write stops once its
//! temporary file is written, before it is renamed or linked into place, and
//! completes once the test removes `paused`. A release build has none of it,
//! which a check on a release binary shows, as `ADR-DEBUG-PAUSE-POINT` says.

#![cfg(debug_assertions)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use common::{stdout, temp_dir, zban};
use serde_json::Value;

/// How long a write may take to reach the pause point or to end.
const LIMIT: Duration = Duration::from_secs(60);

/// Starts the real `zban` binary in `dir` with `ZBAN_TEST_PAUSE` set to `pauses`.
fn start(dir: &Path, pauses: &Path, args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_zban"))
        .current_dir(dir)
        .args(args)
        .env("ZBAN_TEST_PAUSE", pauses)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("zban runs")
}

/// Waits until `child` creates `paused` in `pauses`, and returns the path it
/// holds: the temporary file of the write.
fn paused(child: &mut Child, pauses: &Path) -> PathBuf {
    let deadline = Instant::now() + LIMIT;
    loop {
        if let Ok(contents) = fs::read_to_string(pauses.join("paused")) {
            return PathBuf::from(contents);
        }
        assert!(
            child.try_wait().unwrap().is_none(),
            "zban ended without pausing"
        );
        assert!(Instant::now() < deadline, "zban did not pause");
        thread::sleep(Duration::from_millis(5));
    }
}

/// Removes `paused` and returns what `child` printed once it ends.
fn resume(child: Child, pauses: &Path) -> Value {
    fs::remove_file(pauses.join("paused")).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    serde_json::from_str(&stdout(&output)).unwrap()
}

/// The names of the files directly inside `dir`.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// @mara implements VER-ISSUE-FILES
#[test]
fn a_write_stops_at_the_pause_point_until_paused_is_removed() {
    let dir = temp_dir();
    let root = dir.path();
    let pauses = temp_dir();
    assert!(zban(root, &["init"]).status.success());
    let zban_dir = root.join(".zban");

    // Create: the temporary file is written in full and has no issue name yet.
    let mut child = start(root, pauses.path(), &["create", "Paused", "--json"]);
    let temporary = paused(&mut child, pauses.path());
    assert_eq!(temporary.parent(), Some(zban_dir.as_path()));
    let staged = fs::read_to_string(&temporary).unwrap();
    assert!(staged.contains("title: Paused\n"), "{staged}");
    let name = temporary
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert_eq!(names(&zban_dir), [name, "config.toml".to_owned()]);
    assert!(child.try_wait().unwrap().is_none(), "zban went on");
    let created = resume(child, pauses.path());
    let path = PathBuf::from(created["path"].as_str().unwrap());
    assert_eq!(fs::read_to_string(&path).unwrap(), staged);
    assert!(!temporary.exists());
    assert_eq!(names(pauses.path()), Vec::<String>::new());

    // Update: the issue keeps its bytes until the write goes on.
    let id = created["id"].as_str().unwrap();
    let before = fs::read_to_string(&path).unwrap();
    let mut child = start(
        root,
        pauses.path(),
        &["update", id, "--append", "Resumed.", "--json"],
    );
    let temporary = paused(&mut child, pauses.path());
    assert_eq!(temporary.parent(), Some(zban_dir.as_path()));
    let staged = fs::read_to_string(&temporary).unwrap();
    assert!(staged.ends_with("Resumed.\n"), "{staged}");
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
    assert!(child.try_wait().unwrap().is_none(), "zban went on");
    resume(child, pauses.path());
    assert_eq!(fs::read_to_string(&path).unwrap(), staged);
    assert!(!temporary.exists());
    assert_eq!(names(pauses.path()), Vec::<String>::new());

    // An empty value names no directory: the write ends without pausing,
    // where a relative path would have put `paused` in the project root.
    let mut child = start(root, Path::new(""), &["create", "Unpaused", "--json"]);
    let deadline = Instant::now() + LIMIT;
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            panic!("zban paused with an empty ZBAN_TEST_PAUSE");
        }
        thread::sleep(Duration::from_millis(5));
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(!root.join("paused").exists());
}
