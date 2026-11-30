//! `VER-CHECK`: what `zban check --fix` leaves of a finding on a file that it
//! moves, and what `zban check` and the `check_issues` tool make of the
//! temporary files that real interrupted writes leave behind, through the
//! real binary.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use common::{snapshot, stderr, temp_dir, write_files, zban};
use serde_json::{Value, json};

const CONFIG: &str = "format_version = 1\nprefix = \"zb\"\n";

/// Every file and directory under `root` with its bytes, by relative path.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    snapshot(root, &[]).into_iter().collect()
}

/// Runs `zban check --json` with `args` in `root` and returns its exit
/// status and the one JSON document it prints.
fn check_json(root: &Path, args: &[&str]) -> (i32, Value) {
    let output = zban(root, &[&["check", "--json"], args].concat());
    assert_eq!(stderr(&output), "", "check --json {args:?}");
    let document = serde_json::from_slice(&output.stdout).expect("one JSON document");
    (output.status.code().expect("an exit status"), document)
}

/// The findings of a check document as `(path, severity, code)`, in order.
fn summary(document: &Value) -> Vec<(String, String, String)> {
    let text = |finding: &Value, key: &str| finding[key].as_str().unwrap().to_owned();
    document["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| {
            (
                text(finding, "path"),
                text(finding, "severity"),
                text(finding, "code"),
            )
        })
        .collect()
}

// @mara implements VER-CHECK
#[test]
fn a_finding_on_a_file_that_fix_moves_is_reported_at_its_new_path() {
    let dir = temp_dir();
    let root = dir.path();
    write_files(
        root,
        &[
            (".zban/config.toml", CONFIG),
            // Open but archived, with an unknown key and an unknown blocker.
            (
                ".zban/archive/zb-aaaaaa.md",
                "---\ntitle: Reopened\nstatus: todo\ntype: task\nassignee: alice\n\
                 blocked_by:\n  - zb-000000\ncreated_at: 2026-11-11T20:00:00Z\n---\n",
            ),
            // Closed but not archived, with an unknown key.
            (
                ".zban/zb-bbbbbb.md",
                "---\ntitle: Finished\nstatus: done\ntype: task\nestimate: 3\n\
                 created_at: 2026-11-11T20:00:00Z\nclosed_at: 2026-11-12T08:00:00Z\n---\n",
            ),
            // In place, with an unknown key: neither moved nor fixed.
            (
                ".zban/zb-cccccc.md",
                "---\ntitle: Placed\nstatus: todo\ntype: task\nassignee: bob\n\
                 created_at: 2026-11-11T20:00:00Z\n---\n",
            ),
        ],
    );
    let absolute = |path: &str| root.join(path).to_str().unwrap().to_owned();
    let moves = [
        (".zban/archive/zb-aaaaaa.md", ".zban/zb-aaaaaa.md"),
        (".zban/zb-bbbbbb.md", ".zban/archive/zb-bbbbbb.md"),
    ];
    let (status, before) = check_json(root, &[]);
    assert_eq!(status, 1);
    let mut codes: Vec<_> = summary(&before)
        .into_iter()
        .map(|(path, _, code)| (path, code))
        .collect();
    codes.sort();
    let mut expected_codes: Vec<_> = [
        (".zban/archive/zb-aaaaaa.md", "invalid_reference"),
        (".zban/archive/zb-aaaaaa.md", "misplaced"),
        (".zban/archive/zb-aaaaaa.md", "unknown_key"),
        (".zban/zb-bbbbbb.md", "misplaced"),
        (".zban/zb-bbbbbb.md", "unknown_key"),
        (".zban/zb-cccccc.md", "unknown_key"),
    ]
    .into_iter()
    .map(|(path, code)| (absolute(path), code.to_owned()))
    .collect();
    expected_codes.sort();
    assert_eq!(codes, expected_codes);

    // After the fix every finding but `misplaced` is reported as it was, with
    // the same severity, code and message, but at the moved file's new path.
    let mut expected: Vec<Value> = before["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["code"] != "misplaced")
        .map(|finding| {
            let mut finding = finding.clone();
            for (from, to) in moves {
                if finding["path"] == absolute(from) {
                    finding["path"] = json!(absolute(to));
                }
            }
            finding
        })
        .collect();
    expected.sort_by_key(|finding| (finding["path"].to_string(), finding["code"].to_string()));
    let expected = json!({"findings": expected});
    let mut files_after = files(root);
    for (from, to) in moves {
        let bytes = files_after
            .remove(Path::new(from))
            .expect("the file was there");
        files_after.insert(PathBuf::from(to), bytes);
    }

    assert_eq!(check_json(root, &["--fix"]), (1, expected.clone()));
    assert_eq!(files(root), files_after);
    assert_eq!(check_json(root, &[]), (1, expected));
}

/// Interrupted writes, stopped at the pause point of a debug build
/// (`ADR-DEBUG-PAUSE-POINT`) and killed there, which a release build cannot do.
#[cfg(debug_assertions)]
mod interrupted {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    use serde_json::{Value, json};

    use super::{check_json, files, summary};
    use crate::common::mcp::Client;
    use crate::common::{stdout, temp_dir, write_files, zban};

    /// How long a write may take to reach the pause point or to end once
    /// killed.
    const LIMIT: Duration = Duration::from_secs(60);

    /// Files whose names only resemble a temporary file.
    const LOOKALIKES: [&str; 2] = [
        ".zban/zban-0123456789abcdef.tmp",
        ".zban/.zban-0123456789abcdef.txt",
    ];

    /// A writer that is meant to pause, which is killed and reaped when
    /// dropped, so that it ends on every exit path of a test, a panic
    /// included, before its pause directory and the fixture are removed.
    struct Writer(Child);

    impl Drop for Writer {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// Starts the real `zban` binary in `dir` with `ZBAN_TEST_PAUSE` set to
    /// `pauses`.
    fn start(dir: &Path, pauses: &Path, args: &[&str]) -> Writer {
        Writer(
            Command::new(env!("CARGO_BIN_EXE_zban"))
                .current_dir(dir)
                .args(args)
                .env("ZBAN_TEST_PAUSE", pauses)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("zban runs"),
        )
    }

    /// Waits until `child` creates `paused` in `pauses`, and returns the path
    /// it holds: the temporary file of the write.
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

    /// Runs `args` in `root` with a pause directory of its own, kills the
    /// process while it waits at the pause point, so that it neither renames
    /// nor removes anything, and returns the temporary file it leaves.
    fn interrupt(root: &Path, args: &[&str]) -> PathBuf {
        let pauses = temp_dir();
        // Declared after `pauses`, so dropped before it.
        let mut writer = start(root, pauses.path(), args);
        let temporary = paused(&mut writer.0, pauses.path());
        writer.0.kill().unwrap();
        let deadline = Instant::now() + LIMIT;
        while writer.0.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "zban did not end once killed");
            thread::sleep(Duration::from_millis(5));
        }
        assert!(temporary.is_file(), "{}", temporary.display());
        temporary
    }

    /// Builds in `root` a project with one issue and the [`LOOKALIKES`], then
    /// interrupts a `create` and an `update` of that issue. Returns the
    /// project's files before the interrupted writes, and the two temporary
    /// files they leave, sorted, which are all that they add.
    fn interrupted_project(root: &Path) -> (BTreeMap<PathBuf, Vec<u8>>, Vec<PathBuf>) {
        assert!(zban(root, &["init"]).status.success());
        let output = zban(root, &["create", "Kept", "--json"]);
        assert!(output.status.success(), "{output:?}");
        let created: Value = serde_json::from_str(&stdout(&output)).unwrap();
        let id = created["id"].as_str().unwrap();
        write_files(
            root,
            &LOOKALIKES.map(|lookalike| (lookalike, "not zban's\n")),
        );
        let clean = files(root);

        let mut temporary = vec![
            interrupt(root, &["create", "Lost", "--json"]),
            interrupt(root, &["update", id, "--append", "Lost.", "--json"]),
        ];
        let staged = fs::read_to_string(&temporary[1]).unwrap();
        assert!(staged.ends_with("Lost.\n"), "{staged}");
        temporary.sort();
        let mut left = clean.clone();
        for path in &temporary {
            let relative = path.strip_prefix(root).unwrap().to_owned();
            left.insert(relative, fs::read(path).unwrap());
        }
        assert_eq!(files(root), left);
        (clean, temporary)
    }

    /// What a check reports of `temporary` files and nothing else.
    fn reported(temporary: &[PathBuf]) -> Vec<(String, String, String)> {
        temporary
            .iter()
            .map(|path| {
                (
                    path.to_str().unwrap().to_owned(),
                    "warning".to_owned(),
                    "temporary_file".to_owned(),
                )
            })
            .collect()
    }

    // @mara implements VER-CHECK
    #[test]
    fn check_reports_and_fix_deletes_exactly_what_interrupted_writes_leave() {
        let dir = temp_dir();
        let root = dir.path();
        let (clean, temporary) = interrupted_project(root);
        let left = files(root);

        let (status, checked) = check_json(root, &[]);
        assert_eq!((status, summary(&checked)), (0, reported(&temporary)));
        assert_eq!(files(root), left);

        assert_eq!(check_json(root, &["--fix"]), (0, json!({"findings": []})));
        assert_eq!(files(root), clean);
        for lookalike in LOOKALIKES {
            assert!(root.join(lookalike).is_file(), "{lookalike}");
        }

        let output = zban(root, &["check"]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(stdout(&output), "No problems found.\n");
    }

    // @mara implements VER-CHECK
    // @mara implements VER-SURFACE-PARITY
    #[test]
    fn check_issues_reports_and_fixes_what_interrupted_writes_leave_like_the_cli() {
        let dir = temp_dir();
        let root = dir.path();
        let (clean, temporary) = interrupted_project(root);
        let left = files(root);
        let (_, from_cli) = check_json(root, &[]);

        let mut client = Client::start(root, &[]);
        let checked = client.call("check_issues", json!({}));
        assert!(!checked.is_error, "{checked:?}");
        assert_eq!(checked.document, from_cli);
        assert_eq!(summary(&checked.document), reported(&temporary));
        assert_eq!(files(root), left);

        let fixed = client.call("check_issues", json!({"fix": true}));
        assert!(!fixed.is_error, "{fixed:?}");
        assert_eq!(fixed.document, json!({"findings": []}));
        assert_eq!(files(root), clean);
        assert!(client.finish().success());
    }
}
