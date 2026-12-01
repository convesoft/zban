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

use common::{stdout, temp_dir};
use serde_json::Value;

/// How long a command may take to reach the pause point or to end.
const LIMIT: Duration = Duration::from_secs(60);

/// A running `zban` process, killed when dropped before it has ended, so
/// that a failing test leaves no process behind.
struct Running {
    child: Option<Child>,
    pauses: Option<PathBuf>,
}

impl Running {
    /// Starts the real `zban` binary in `dir`, with `ZBAN_TEST_PAUSE` set to
    /// `pauses` when given and unset otherwise.
    fn start(dir: &Path, pauses: Option<&Path>, args: &[&str]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_zban"));
        command
            .current_dir(dir)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        match pauses {
            Some(pauses) => command.env("ZBAN_TEST_PAUSE", pauses),
            None => command.env_remove("ZBAN_TEST_PAUSE"),
        };
        Self {
            child: Some(command.spawn().expect("zban runs")),
            pauses: pauses.map(Path::to_owned),
        }
    }

    /// Waits until the process creates `paused`, and returns the path it
    /// holds: the temporary file of the write.
    fn paused(&mut self) -> PathBuf {
        let deadline = Instant::now() + LIMIT;
        let paused = self.pauses.as_ref().unwrap().join("paused");
        let child = self.child.as_mut().unwrap();
        loop {
            if let Ok(contents) = fs::read_to_string(&paused) {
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
        fs::remove_file(self.pauses.as_ref().unwrap().join("paused")).unwrap();
    }

    /// Waits until the process ends, failing the test when it has not ended
    /// within [`LIMIT`], and returns its output and the JSON it printed. The
    /// process stays in this guard, which kills it on failure, until it has
    /// ended.
    fn finish(mut self) -> (Output, Value) {
        let deadline = Instant::now() + LIMIT;
        while self.child.as_mut().unwrap().try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "zban did not end");
            thread::sleep(Duration::from_millis(5));
        }
        let output = self.child.take().unwrap().wait_with_output().unwrap();
        let printed = serde_json::from_str(&stdout(&output)).unwrap_or(Value::Null);
        (output, printed)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Runs the real `zban` binary in `dir` without pausing, within [`LIMIT`].
fn run(dir: &Path, args: &[&str]) -> (Output, Value) {
    Running::start(dir, None, args).finish()
}

/// Runs `zban` in `dir` and returns the JSON it printed, failing the test
/// unless it succeeds.
fn succeed(dir: &Path, args: &[&str]) -> Value {
    let (output, printed) = run(dir, args);
    assert!(output.status.success(), "{args:?}: {output:?}");
    printed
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

/// Creates an issue titled `title` in `root` and returns its ID and path.
fn create(root: &Path, title: &str) -> (String, PathBuf) {
    let created = succeed(root, &["create", title, "--json"]);
    let id = created["id"].as_str().unwrap().to_owned();
    (id, PathBuf::from(created["path"].as_str().unwrap()))
}

/// A project with issues A and B, where B stores a `related` link to A and
/// is closed, and so archived, when `close_b`. Returns the directory, A's
/// and B's IDs and paths.
fn linked_pair(close_b: bool) -> (tempfile::TempDir, [String; 2], [PathBuf; 2]) {
    let dir = temp_dir();
    let root = dir.path();
    succeed(root, &["init", "--json"]);
    let (a, path_a) = create(root, "A");
    let (b, mut path_b) = create(root, "B");
    succeed(root, &["update", &b, "--add-related", &a, "--json"]);
    let stored = fs::read_to_string(&path_b).unwrap();
    assert!(stored.contains(&format!("related:\n  - {a}\n")), "{stored}");
    if close_b {
        let closed = succeed(root, &["update", &b, "--status", "done", "--json"]);
        path_b = PathBuf::from(closed["path"].as_str().unwrap());
        assert_eq!(path_b.parent(), Some(root.join(".zban/archive").as_path()));
    }
    (dir, [a, b], [path_a, path_b])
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
    let mut child = Running::start(root, Some(pauses.path()), &args);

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
            fs::write(path_b, edited).unwrap();
        });
        updated.assert_conflict_on_b(edited);
    }
}

/// A hand-edited issue that stores a `related` link to itself, which the
/// tools refuse to write. Returns the directory, its ID and path.
fn self_linked() -> (tempfile::TempDir, String, PathBuf) {
    let dir = temp_dir();
    let root = dir.path();
    succeed(root, &["init", "--json"]);
    let (id, path) = create(root, "A");
    let text = fs::read_to_string(&path).unwrap();
    let linked = text.replacen(
        "created_at:",
        &format!("related:\n  - {id}\ncreated_at:"),
        1,
    );
    assert_ne!(linked, text);
    fs::write(&path, linked).unwrap();
    (dir, id, path)
}

/// Removing a link from an issue to itself writes the issue once, with the
/// request's other edits, instead of a second copy of it that drops them.
// @mara implements VER-ISSUE-FILES
#[test]
fn removing_a_self_link_writes_the_issue_once_with_the_other_edits() {
    let (dir, id, path) = self_linked();
    let updated = succeed(
        dir.path(),
        &[
            "update",
            &id,
            "--remove-related",
            &id,
            "--append",
            "Repair note.",
            "--json",
        ],
    );
    assert_eq!(updated["related"], Value::Array(Vec::new()), "{updated}");
    let text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains("related:"), "{text}");
    assert!(text.ends_with("Repair note.\n"), "{text}");

    // The removal alone succeeds too.
    let (dir, id, path) = self_linked();
    let updated = succeed(
        dir.path(),
        &["update", &id, "--remove-related", &id, "--json"],
    );
    assert_eq!(updated["related"], Value::Array(Vec::new()), "{updated}");
    let text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains("related:"), "{text}");
}

/// Makes a directory read-only while it lasts, and writable again when
/// dropped, also when a test fails, so that the test directory can be
/// deleted. It tells whether the process can still replace an entry there,
/// as root can, which would let a write succeed that the test expects to
/// fail.
#[cfg(unix)]
struct ReadOnly {
    dir: PathBuf,
    replaceable: bool,
}

#[cfg(unix)]
impl ReadOnly {
    /// The two files of the probe, which renames the second over the first:
    /// replacing an entry is what zban's writes do, and what the test needs
    /// to know about, rather than creating one.
    const PROBE: [&str; 2] = ["probe", "probe-new"];

    fn new(dir: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt as _;
        let [probe, new] = Self::PROBE.map(|name| dir.join(name));
        fs::write(&probe, "").unwrap();
        fs::write(&new, "").unwrap();
        fs::set_permissions(dir, fs::Permissions::from_mode(0o555)).unwrap();
        let replaceable = fs::rename(&new, &probe).is_ok();
        Self {
            dir: dir.to_owned(),
            replaceable,
        }
    }
}

#[cfg(unix)]
impl Drop for ReadOnly {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = fs::set_permissions(&self.dir, fs::Permissions::from_mode(0o755));
        for name in Self::PROBE {
            let _ = fs::remove_file(self.dir.join(name));
        }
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
    let updated = update_pair(true, &["--append", "Unlinked."], |_, path_b| {
        read_only = Some(ReadOnly::new(path_b.parent().unwrap()));
    });
    let replaceable = read_only.as_ref().unwrap().replaceable;
    // B's temporary file may be left in the archive, because the read-only
    // directory can keep zban from removing it; nothing here checks for it.
    drop(read_only);
    let [path_a, path_b] = &updated.paths;
    let a = fs::read_to_string(path_a).unwrap();
    assert!(a.ends_with("Unlinked.\n"), "{a}");
    if replaceable {
        assert!(updated.output.status.success(), "{:?}", updated.output);
        eprintln!("skipped the failed rename: this process can write to a read-only directory");
        return;
    }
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
    let b = fs::read_to_string(path_b).unwrap();
    assert!(b.contains("related:"), "{b}");
}

/// A close whose move fails after both files were written says that the
/// contents are written and how to repair the misplaced file, instead of
/// advising a retry (`DES-LIFECYCLE`). Here the archive is read-only.
// @mara implements VER-ISSUE-FILES
#[cfg(unix)]
#[test]
fn a_move_that_fails_after_both_files_were_written_says_so() {
    let (dir, [a, b], [path_a, path_b]) = linked_pair(false);
    let root = dir.path();
    let archive = root.join(".zban/archive");
    fs::create_dir(&archive).unwrap();
    let read_only = ReadOnly::new(&archive);
    let (output, printed) = run(
        root,
        &[
            "update",
            &a,
            "--status",
            "done",
            "--remove-related",
            &b,
            "--json",
        ],
    );
    let replaceable = read_only.replaceable;
    drop(read_only);
    let b_text = fs::read_to_string(&path_b).unwrap();
    assert!(!b_text.contains("related:"), "{b_text}");
    if replaceable {
        assert!(output.status.success(), "{output:?}");
        eprintln!("skipped the failed move: this process can write to a read-only directory");
        return;
    }
    assert!(!output.status.success(), "{output:?}");
    assert_eq!(printed["error"]["code"], "io", "{printed}");
    let message = printed["error"]["message"].as_str().unwrap();
    let expected = format!(
        "wrote {}, {}, but then ",
        path_a.display(),
        path_b.display()
    );
    assert!(message.starts_with(&expected), "{message}");
    assert!(message.contains("do not repeat the command"), "{message}");
    assert!(!message.contains("retry"), "{message}");
    // A is closed and still in `.zban/`, which `check` reports and
    // `check --fix` repairs.
    let a_text = fs::read_to_string(&path_a).unwrap();
    assert!(a_text.contains("status: done\n"), "{a_text}");
    let (output, checked) = run(root, &["check", "--json"]);
    assert!(!output.status.success(), "{output:?}");
    assert_eq!(checked["findings"][0]["code"], "misplaced", "{checked}");
    succeed(root, &["check", "--fix", "--json"]);
    assert!(archive.join(path_a.file_name().unwrap()).exists());
}
