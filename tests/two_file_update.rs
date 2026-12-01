//! An update that replaces two issue files, through the real binary: the
//! issue it names, and another issue that stores a `related` link the update
//! removes (`DES-ISSUE-FILE`). Both files are compared before either is
//! replaced, so a change to the second file between the load and the save
//! fails the update with `conflict` and leaves the first file unwritten
//! (`DES-SHARED-CORE`). The pause point of a debug build
//! (`ADR-DEBUG-PAUSE-POINT`) holds the process after each temporary file is
//! written.

#![cfg(debug_assertions)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use common::{stdout, temp_dir, zban};
use serde_json::Value;

/// How long a write may take to reach the pause point or to end.
const LIMIT: Duration = Duration::from_secs(60);

/// A `zban` process started with `ZBAN_TEST_PAUSE`, killed when dropped
/// before it has ended, so that a failing test leaves no process behind.
struct Paused {
    child: Option<Child>,
    pauses: PathBuf,
}

impl Paused {
    /// Starts the real `zban` binary in `dir` with `ZBAN_TEST_PAUSE` set to
    /// `pauses`.
    fn start(dir: &Path, pauses: &Path, args: &[&str]) -> Self {
        let child = Command::new(env!("CARGO_BIN_EXE_zban"))
            .current_dir(dir)
            .args(args)
            .env("ZBAN_TEST_PAUSE", pauses)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("zban runs");
        Self {
            child: Some(child),
            pauses: pauses.to_owned(),
        }
    }

    /// Waits until the process creates `paused`, and returns the path it
    /// holds: the temporary file of the write.
    fn paused(&mut self) -> PathBuf {
        let deadline = Instant::now() + LIMIT;
        let child = self.child.as_mut().unwrap();
        loop {
            if let Ok(contents) = fs::read_to_string(self.pauses.join("paused")) {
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

    /// Removes `paused`, so that the write goes on.
    fn resume(&self) {
        fs::remove_file(self.pauses.join("paused")).unwrap();
    }

    /// Waits until the process ends, failing the test when it has not ended
    /// within [`LIMIT`], and returns its output and what it printed.
    fn finish(mut self) -> (Output, Value) {
        let deadline = Instant::now() + LIMIT;
        let mut child = self.child.take().unwrap();
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                child.kill().unwrap();
                let _ = child.wait();
                panic!("zban did not end");
            }
            thread::sleep(Duration::from_millis(5));
        }
        let output = child.wait_with_output().unwrap();
        let printed = serde_json::from_str(&stdout(&output)).unwrap();
        (output, printed)
    }
}

impl Drop for Paused {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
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

/// A project with issues A and B, where B stores a `related` link to A and
/// is closed, and so archived, when `close_b`. Returns the directory, A's
/// and B's IDs and paths.
fn linked_pair(close_b: bool) -> (tempfile::TempDir, [String; 2], [PathBuf; 2]) {
    let dir = temp_dir();
    let root = dir.path();
    assert!(zban(root, &["init"]).status.success());
    let mut ids = Vec::new();
    let mut paths = Vec::new();
    for title in ["A", "B"] {
        let output = zban(root, &["create", title, "--json"]);
        assert!(output.status.success(), "{output:?}");
        let created: Value = serde_json::from_str(&stdout(&output)).unwrap();
        ids.push(created["id"].as_str().unwrap().to_owned());
        paths.push(PathBuf::from(created["path"].as_str().unwrap()));
    }
    let output = zban(root, &["update", &ids[1], "--add-related", &ids[0]]);
    assert!(output.status.success(), "{output:?}");
    let b = fs::read_to_string(&paths[1]).unwrap();
    assert!(b.contains(&format!("related:\n  - {}\n", ids[0])), "{b}");
    if close_b {
        let output = zban(root, &["update", &ids[1], "--status", "done", "--json"]);
        assert!(output.status.success(), "{output:?}");
        let closed: Value = serde_json::from_str(&stdout(&output)).unwrap();
        paths[1] = PathBuf::from(closed["path"].as_str().unwrap());
        assert_eq!(
            paths[1].parent(),
            Some(root.join(".zban/archive").as_path())
        );
    }
    let ids = ids.try_into().unwrap();
    let paths = paths.try_into().unwrap();
    (dir, ids, paths)
}

/// Runs `update A <change> --remove-related B` with the pause point, on the
/// issues of [`linked_pair`]. At the second pause, after both temporary
/// files are written, neither file has been replaced; then `meanwhile` runs
/// with A's and B's paths, before the update goes on.
fn update_pair(
    close_b: bool,
    change: &[&str],
    meanwhile: impl FnOnce(&Path, &Path),
) -> UpdatedPair {
    let (dir, [a, b], [path_a, path_b]) = linked_pair(close_b);
    let root = dir.path();
    let pauses = temp_dir();
    let before_a = fs::read(&path_a).unwrap();
    let before_b = fs::read(&path_b).unwrap();
    let mut args = vec!["update", a.as_str()];
    args.extend(change);
    args.extend(["--remove-related", b.as_str(), "--json"]);
    let mut child = Paused::start(root, pauses.path(), &args);

    // The named issue is staged first, then B.
    let first = child.paused();
    assert_eq!(first.parent(), path_a.parent());
    child.resume();
    let second = child.paused();
    assert_eq!(second.parent(), path_b.parent());
    assert!(fs::read_to_string(&second).unwrap().contains("title: B\n"));
    // Both temporary files are written, and neither file is replaced yet.
    assert!(first.exists() && second.exists());
    assert_eq!(fs::read(&path_a).unwrap(), before_a);
    assert_eq!(fs::read(&path_b).unwrap(), before_b);
    meanwhile(&path_a, &path_b);
    child.resume();
    let (output, printed) = child.finish();
    assert_eq!(names(pauses.path()), Vec::<String>::new());
    UpdatedPair {
        dir,
        paths: [path_a, path_b],
        before_a,
        output,
        printed,
    }
}

/// What [`update_pair`] leaves.
struct UpdatedPair {
    dir: tempfile::TempDir,
    paths: [PathBuf; 2],
    before_a: Vec<u8>,
    output: Output,
    printed: Value,
}

impl UpdatedPair {
    /// Asserts that the update failed with `conflict` naming B, that A keeps
    /// its bytes and its directory, that B holds `edited`, and that no
    /// temporary file is left.
    fn assert_conflict_on_b(&self, edited: &str) {
        let [path_a, path_b] = &self.paths;
        assert!(!self.output.status.success(), "{:?}", self.output);
        assert_eq!(
            self.printed["error"]["code"], "conflict",
            "{}",
            self.printed
        );
        let message = self.printed["error"]["message"].as_str().unwrap();
        assert!(
            message.starts_with(&path_b.display().to_string()),
            "{message}"
        );
        assert_eq!(fs::read(path_a).unwrap(), self.before_a);
        assert_eq!(fs::read_to_string(path_b).unwrap(), edited);
        let zban_dir = self.dir.path().join(".zban");
        let mut expected: Vec<String> = [path_a, path_b]
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .into();
        expected.push("config.toml".to_owned());
        expected.sort();
        assert_eq!(names(&zban_dir), expected);
        assert!(!zban_dir.join("archive").exists());
    }
}

// @mara implements VER-ISSUE-FILES
#[test]
fn an_update_replaces_both_files_only_after_staging_both() {
    let updated = update_pair(false, &["--append", "Unlinked."], |_, _| {});
    assert!(updated.output.status.success(), "{:?}", updated.output);
    let [path_a, path_b] = &updated.paths;
    let a = fs::read_to_string(path_a).unwrap();
    assert!(a.ends_with("Unlinked.\n"), "{a}");
    let b = fs::read_to_string(path_b).unwrap();
    assert!(!b.contains("related:"), "{b}");
}

// @mara implements VER-ISSUE-FILES
#[test]
fn a_second_file_changed_before_the_save_leaves_the_first_unwritten() {
    let edited = "---\ntitle: B edited meanwhile\nstatus: todo\ntype: task\n\
                  created_at: 2026-11-30T00:00:00Z\n---\n";
    // An append to A, and a close of A, which would also move its file.
    for change in [&["--append", "Unlinked."][..], &["--status", "done"]] {
        let updated = update_pair(false, change, |_, path_b| {
            fs::write(path_b, edited).unwrap()
        });
        updated.assert_conflict_on_b(edited);
    }
}

/// Makes a directory read-only while it lasts, and writable again when
/// dropped, also when a test fails, so that the test directory can be
/// deleted.
#[cfg(unix)]
struct ReadOnly(PathBuf);

#[cfg(unix)]
impl ReadOnly {
    fn new(dir: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o555)).unwrap();
        Self(dir.to_owned())
    }
}

#[cfg(unix)]
impl Drop for ReadOnly {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

/// What remains possible without machinery to undo a replacement: when a
/// rename fails after an earlier file of the update was replaced, the update
/// fails with `io` naming the replaced file and saying not to repeat it.
/// Here B is archived, and the archive becomes read-only once both
/// temporary files are written.
// @mara implements VER-ISSUE-FILES
#[cfg(unix)]
#[test]
fn a_rename_that_fails_after_the_first_names_what_was_replaced() {
    let mut read_only = None;
    let mut writable = false;
    let updated = update_pair(true, &["--append", "Unlinked."], |_, path_b| {
        let archive = path_b.parent().unwrap();
        read_only = Some(ReadOnly::new(archive));
        // A process that may write anyway, such as one run by root, cannot
        // make the rename fail this way.
        let probe = archive.join("probe");
        writable = fs::write(&probe, "").is_ok();
        let _ = fs::remove_file(probe);
    });
    drop(read_only);
    if writable {
        return;
    }
    let [path_a, path_b] = &updated.paths;
    assert!(!updated.output.status.success(), "{:?}", updated.output);
    assert_eq!(
        updated.printed["error"]["code"], "io",
        "{}",
        updated.printed
    );
    let message = updated.printed["error"]["message"].as_str().unwrap();
    let expected = format!(
        "replaced {}, but cannot replace {}: ",
        path_a.display(),
        path_b.display()
    );
    assert!(message.starts_with(&expected), "{message}");
    assert!(message.ends_with("do not repeat the command"), "{message}");
    let a = fs::read_to_string(path_a).unwrap();
    assert!(a.ends_with("Unlinked.\n"), "{a}");
    let b = fs::read_to_string(path_b).unwrap();
    assert!(b.contains("related:"), "{b}");
}
