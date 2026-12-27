//! What `zban init` and `zban update` leave in the files of a project, through
//! the real binary.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::common::{
    CONFIG, Running, archived, check_json, empty_project, error_code, files, json_error_code, ok,
    open, project, racing_updates, read, shown, stderr, temp_dir, zban, zban_bin,
};

/// Unknown entries holding block scalars. `zban check` accepts each file with
/// a flush header, and a status update writes every unknown entry back as it
/// was read, with a comment below it. The same header indented is refused as
/// `unreadable` and its file keeps its bytes (`ADR-BLOOD-DEPENDENCIES`).
// @mara verifies REQ-PRESERVE-CONTENT
#[test]
fn unknown_block_scalars_survive_an_update_and_indented_headers_are_refused() {
    // Unknown entries written before `status:` and after `created_at:`, and
    // how the update writes them back.
    let cases = [
        (
            "notes: |\n  line one\n  line two\n",
            "",
            "notes: |\n  line one\n  line two\n",
        ),
        (
            "summary: >\n  folded\n  text\n# about the status\n",
            "",
            "summary: >\n  folded\n  text\n# about the status\n",
        ),
        ("notes: |-\n  stripped\n\n", "", "notes: |-\n  stripped\n\n"),
        ("notes: |+\n  kept\n\n", "", "notes: |+\n  kept\n\n"),
        ("empty: |\n", "", "empty: |\n"),
        (
            "extra:\n  nested: |\n    text\n",
            "",
            "extra:\n  nested: |\n    text\n",
        ),
        ("", "notes: |\n  last\n", "notes: |\n  last\n"),
        (
            "",
            "notes: >-\n  folded\nreviewers: [ana, bo]\nestimate: 3\n",
            "notes: >-\n  folded\nreviewers: [ana, bo]\nestimate: 3\n",
        ),
    ];
    let indent = |text: &str| -> String {
        text.lines()
            .map(|line| match line {
                "" => "\n".to_owned(),
                line => format!("  {line}\n"),
            })
            .collect()
    };
    for (before, after, unknown) in cases {
        let header = format!(
            "title: Block scalars\n{before}status: todo\ntype: task\ncreated_at: 2026-11-12T00:00:00Z\n{after}"
        );
        let id = "zb-aaaaaa";
        let update = ["update", id, "--status", "in-progress"];

        let flush = format!("---\n{header}---\n\nBody\n");
        let (_dir, root) = project(&[(open(id), &flush)]);
        assert_eq!(check_json(&root, &[]).0, 0, "{flush}");
        ok(&root, &update);
        assert_eq!(
            read(&root, &open(id)),
            format!(
                "---\ntitle: Block scalars\nstatus: in-progress\ntype: task\ncreated_at: 2026-11-12T00:00:00Z\n{unknown}---\n\nBody\n"
            ),
            "{flush}"
        );
        assert_eq!(check_json(&root, &[]).0, 0, "{flush}");

        let indented = format!("---\n{}---\n\nBody\n", indent(&header));
        let (_dir, root) = project(&[(open(id), &indented)]);
        let unchanged = files(&root);
        assert_eq!(error_code(&root, &update), "unreadable", "{indented}");
        assert_eq!(files(&root), unchanged, "{indented}");
    }
}

/// Runs of `zban update` racing on one issue: a run whose file another run
/// replaced after its read fails with `conflict` and writes nothing, so the
/// other change survives.
// @mara verifies REQ-NO-LOST-UPDATES
#[test]
fn update_fails_with_conflict_when_another_run_replaced_the_file() {
    let (_dir, root) = empty_project();
    let created = ok(&root, &["create", "Raced"]);
    let id = created["id"].as_str().unwrap();

    let runs = racing_updates(&root, id);
    let issue = shown(&root, id);
    let body = issue["body"].as_str().unwrap();
    let failed: Vec<_> = runs
        .iter()
        .filter(|(_, output)| json_error_code(output).as_deref() == Some("conflict"))
        .collect();
    assert!(!failed.is_empty());
    for (line, output) in failed {
        assert_eq!(output.status.code(), Some(1));
        assert!(!body.contains(line.as_str()), "{line} in {body:?}");
    }
    // The file holds what the last successful run wrote.
    assert!(
        runs.iter()
            .any(|(line, output)| output.status.success() && body.contains(line.as_str())),
        "{body:?}"
    );
    assert_no_temporary_files(&root.join(".zban"));
}

/// An update writes a new file and renames it over the issue, so the issue's
/// path names another inode afterwards and the original file is never
/// written in place: a second name for it keeps the old bytes. That is what
/// keeps an interrupted update from leaving a partial issue.
// @mara verifies REQ-PRESERVE-CONTENT
#[test]
fn update_renames_a_new_file_over_the_issue() {
    let (_dir, root) = empty_project();
    let created = ok(&root, &["create", "Original"]);
    let id = created["id"].as_str().unwrap();
    let original = root.join("original.md");
    // Not the path that zban reports, which would hide a file in the wrong place.
    let path = || {
        [open(id), archived(id)]
            .map(|path| root.join(path))
            .into_iter()
            .find(|path| path.is_file())
            .expect("the issue file is in `.zban/` or its archive")
    };

    for args in [
        &["update", id, "--title", "Renamed"][..],
        &["update", id, "--append", "More text."],
        &["update", id, "--status", "done"],
    ] {
        let before = path();
        let bytes = fs::read(&before).unwrap();
        let _ = fs::remove_file(&original);
        fs::hard_link(&before, &original).unwrap();

        let output = zban(&root, args);
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));

        assert_ne!(fs::read(path()).unwrap(), bytes, "{args:?}");
        assert_eq!(
            fs::read_to_string(&original).unwrap(),
            String::from_utf8_lossy(&bytes),
            "{args:?}"
        );
    }
    assert_eq!(shown(&root, id)["status"], "done");
    assert!(root.join(archived(id)).is_file());
    assert_no_temporary_files(&root.join(".zban"));
    assert_no_temporary_files(&root.join(".zban/archive"));
}

// @mara verifies REQ-ONE-FILE
#[test]
fn init_that_cannot_write_its_configuration_leaves_no_zban() {
    let dir = temp_dir();
    let root = dir.path();
    // A file size limit of zero makes writing the configuration fail with
    // `EFBIG` on any file system and for any user, hard links or not. The
    // shell ignores the signal that such a write raises, and zban inherits
    // that.
    let mut command = Command::new("sh");
    command
        .current_dir(root)
        .stdin(Stdio::null())
        .args(["-c", r#"trap '' XFSZ; ulimit -f 0; exec "$0" --json init"#]);
    command.arg(zban_bin());
    let output = Running::spawn(&mut command, None).finish();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(json_error_code(&output).as_deref(), Some("io"));
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);

    let output = zban(root, &["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        fs::read_to_string(root.join(".zban/config.toml")).unwrap(),
        CONFIG
    );
}

fn assert_no_temporary_files(dir: &Path) {
    for entry in fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name();
        assert!(!name.to_string_lossy().ends_with(".tmp"), "{name:?}");
    }
}
