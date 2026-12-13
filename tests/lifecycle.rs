//! Closing, archiving and reopening through the core library.

mod common;

use std::fs;
use std::path::PathBuf;

use common::{file_text, library_project, write_files};
use zban::{Checklist, ErrorCode, Id, Issue, IssueFile, Project, Status, Timestamp};

fn load(project: &Project) -> Vec<IssueFile> {
    project.load().unwrap()
}

fn find<'a>(files: &'a [IssueFile], id: &str) -> &'a IssueFile {
    files
        .iter()
        .find(|file| file.id.as_ref().map(Id::as_str) == Some(id))
        .unwrap_or_else(|| panic!("{id} is loaded"))
}

/// Saves `id` with its issue changed by `change`.
fn save(
    project: &Project,
    id: &str,
    force: bool,
    change: impl FnOnce(&mut Issue),
) -> zban::Result<IssueFile> {
    let files = load(project);
    let file = find(&files, id);
    let mut issue = file
        .issue
        .clone()
        .unwrap_or_else(|| panic!("{id}: {:?}", file.problems));
    change(&mut issue);
    project.save(&files, file, issue, force)
}

fn set_status(project: &Project, id: &str, status: Status, force: bool) -> zban::Result<IssueFile> {
    save(project, id, force, |issue| issue.status = status)
}

fn open_path(project: &Project, id: &str) -> PathBuf {
    project.dir().join(format!("{id}.md"))
}

fn archive_path(project: &Project, id: &str) -> PathBuf {
    project.archive_dir().join(format!("{id}.md"))
}

/// Every file under `.zban/` with its content.
fn snapshot(project: &Project) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    for dir in [project.dir(), project.archive_dir()] {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_file() {
                files.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    files.sort();
    files
}

// @mara verifies REQ-CLOSE-CHECKLIST
#[test]
fn done_with_an_unchecked_task_item_fails_and_changes_nothing_unless_forced() {
    let body = "- [x] Read frontmatter\n- [ ] Preserve unknown keys\n";
    let (_dir, project) =
        library_project(&[(".zban/zb-aaaaaa.md", &file_text("in-progress", "", body))]);
    let before = snapshot(&project);

    let error = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap_err();
    assert_eq!(error.code, ErrorCode::UncheckedItems);
    assert!(error.message.contains("zb-aaaaaa"), "{}", error.message);
    assert!(error.message.contains("1 unchecked"), "{}", error.message);
    assert_eq!(snapshot(&project), before);

    let closed = set_status(&project, "zb-aaaaaa", Status::Done, true).unwrap();
    assert_eq!(closed.path, archive_path(&project, "zb-aaaaaa"));
    let issue = closed.issue.unwrap();
    assert_eq!(issue.status, Status::Done);
    assert_eq!(issue.body, body);
    assert!(!open_path(&project, "zb-aaaaaa").exists());
}

// @mara verifies REQ-CLOSE-CHECKLIST
#[test]
fn task_items_inside_fenced_code_blocks_do_not_count() {
    let body = "\
- [x] Parse fences
  ```markdown
  - [ ] an example inside a list item
  ```

~~~~text
- [ ] an example
~~~
* [ ] still inside: the closing fence is too short
~~~~

```
+ [ ] an unclosed fence runs to the end of the body
";
    let (_dir, project) = library_project(&[(".zban/zb-aaaaaa.md", &file_text("todo", "", body))]);
    let files = load(&project);
    assert_eq!(
        find(&files, "zb-aaaaaa")
            .issue
            .as_ref()
            .unwrap()
            .checklist(),
        Checklist {
            checked: 1,
            total: 1
        }
    );
    let closed = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap();
    assert_eq!(closed.issue.unwrap().status, Status::Done);
}

// @mara verifies REQ-CLOSE-CHECKLIST
#[test]
fn fences_open_blocks_only_where_markdown_opens_them() {
    let body = "\
Indented four columns outside a list item, a fence line opens no block:

    ```
    cargo run -- parse

- [x] Nested example
  - [x] Two list items deep, a fence may be indented to their content
    ```markdown
    - [ ] an example
    ```
- [ ] Four columns more than the item's content open no block:
      ```
- [ ] Release
";
    let (_dir, project) = library_project(&[(".zban/zb-aaaaaa.md", &file_text("todo", "", body))]);
    let files = load(&project);
    assert_eq!(
        find(&files, "zb-aaaaaa")
            .issue
            .as_ref()
            .unwrap()
            .checklist(),
        Checklist {
            checked: 2,
            total: 4
        }
    );
    let before = snapshot(&project);
    let error = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap_err();
    assert_eq!(error.code, ErrorCode::UncheckedItems);
    assert_eq!(snapshot(&project), before);
}

// @mara verifies REQ-CLOSE-CHECKLIST
#[test]
fn every_task_item_form_counts() {
    for item in [
        "- [ ] dash",
        "* [ ] star",
        "+ [ ] plus",
        "    - [ ] indented",
        "\t- [ ] tab",
    ] {
        let body = format!("- [x] Checked\n{item}\n");
        let (_dir, project) =
            library_project(&[(".zban/zb-aaaaaa.md", &file_text("todo", "", &body))]);
        let error = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap_err();
        assert_eq!(error.code, ErrorCode::UncheckedItems, "{item:?}");
    }
    let body = "- [x] lower\n* [X] upper\n1. [ ] ordered lists are not task items\n";
    let (_dir, project) = library_project(&[(".zban/zb-aaaaaa.md", &file_text("todo", "", body))]);
    set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap();
}

// @mara verifies REQ-CLOSE-CHECKLIST
#[test]
fn closing_with_an_open_child_fails_names_it_and_changes_nothing() {
    let (_dir, project) = library_project(&[
        (".zban/zb-aaaaaa.md", &file_text("todo", "", "")),
        (
            ".zban/zb-bbbbbb.md",
            &file_text("todo", "parent: zb-aaaaaa\n", ""),
        ),
        (
            ".zban/zb-cccccc.md",
            &file_text("draft", "parent: zb-aaaaaa\n", ""),
        ),
        (
            ".zban/archive/zb-dddddd.md",
            &file_text("done", "parent: zb-aaaaaa\n", ""),
        ),
        (".zban/zb-eeeeee.md", &file_text("in-progress", "", "")),
    ]);
    let before = snapshot(&project);
    for status in [Status::Done, Status::Cancelled] {
        let error = set_status(&project, "zb-aaaaaa", status, false).unwrap_err();
        assert_eq!(error.code, ErrorCode::OpenChildren, "{status}");
        assert!(
            error.message.contains("zb-bbbbbb, zb-cccccc"),
            "{}",
            error.message
        );
        assert!(!error.message.contains("zb-dddddd"), "{}", error.message);
        assert!(!error.message.contains("zb-eeeeee"), "{}", error.message);
        assert_eq!(snapshot(&project), before);
    }

    // Closing the children first lets the parent close without force.
    for child in ["zb-bbbbbb", "zb-cccccc"] {
        set_status(&project, child, Status::Cancelled, false).unwrap();
    }
    set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap();
}

// @mara verifies ADR-NO-CASCADE
// @mara verifies REQ-CLOSE-CHECKLIST
#[test]
fn forced_close_leaves_the_open_child_unchanged() {
    let child = file_text("in-progress", "parent: zb-aaaaaa\n", "- [ ] Child work\n");
    let (_dir, project) = library_project(&[
        (
            ".zban/zb-aaaaaa.md",
            &file_text("todo", "", "- [ ] Parent work\n"),
        ),
        (".zban/zb-bbbbbb.md", &child),
    ]);
    let closed = set_status(&project, "zb-aaaaaa", Status::Cancelled, true).unwrap();
    assert_eq!(closed.path, archive_path(&project, "zb-aaaaaa"));
    assert_eq!(
        fs::read_to_string(open_path(&project, "zb-bbbbbb")).unwrap(),
        child
    );

    // Cancelling with unchecked task items needs no force; only done does.
    let (_dir, project) = library_project(&[(
        ".zban/zb-aaaaaa.md",
        &file_text("todo", "", "- [ ] Never\n"),
    )]);
    set_status(&project, "zb-aaaaaa", Status::Cancelled, false).unwrap();
}

// @mara verifies REQ-AUTO-ARCHIVE
// @mara verifies ADR-AUTO-ARCHIVE
#[test]
fn closing_archives_and_reopening_moves_back() {
    let original = "---\ntitle: Issue\nstatus: in-progress\ntype: task\ncreated_at: 2026-11-11T20:00:00Z\ncustom: kept\n---\n\n- [x] Done\n\nBody bytes   \r\nstay as they are";
    let (_dir, project) = library_project(&[(".zban/zb-aaaaaa.md", original)]);
    let start = Timestamp::now();

    let closed = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap();
    assert_eq!(closed.path, archive_path(&project, "zb-aaaaaa"));
    assert!(closed.archived);
    assert!(!open_path(&project, "zb-aaaaaa").exists());
    let closed_at = closed.issue.as_ref().unwrap().closed_at.clone().unwrap();
    assert!(start <= closed_at && closed_at <= Timestamp::now());
    assert_eq!(
        fs::read_to_string(&closed.path).unwrap(),
        original
            .replace("status: in-progress", "status: done")
            .replace(
                "Z\ncustom",
                &format!("Z\nclosed_at: {}\ncustom", closed_at.as_str())
            )
    );

    let files = load(&project);
    let archived = find(&files, "zb-aaaaaa");
    assert!(archived.archived);
    assert_eq!(archived.issue, closed.issue);

    let reopened = set_status(&project, "zb-aaaaaa", Status::Todo, false).unwrap();
    assert_eq!(reopened.path, open_path(&project, "zb-aaaaaa"));
    assert!(!reopened.archived);
    assert!(!archive_path(&project, "zb-aaaaaa").exists());
    assert_eq!(reopened.issue.as_ref().unwrap().closed_at, None);
    assert_eq!(
        fs::read_to_string(&reopened.path).unwrap(),
        original.replace("status: in-progress\n", "status: todo\n")
    );
}

// @mara verifies REQ-CLOSE-CHECKLIST
#[test]
fn one_update_can_check_the_last_item_append_a_summary_and_close() {
    let (_dir, project) = library_project(&[(
        ".zban/zb-aaaaaa.md",
        &file_text("in-progress", "", "- [x] One\n- [ ] Two\n"),
    )]);
    let closed = save(&project, "zb-aaaaaa", false, |issue| {
        issue.body = issue.body.replace("- [ ] Two", "- [x] Two");
        issue
            .body
            .push_str("\n## Summary of Changes\n\nBoth done.\n");
        issue.status = Status::Done;
    })
    .unwrap();
    let issue = closed.issue.unwrap();
    assert_eq!(
        issue.checklist(),
        Checklist {
            checked: 2,
            total: 2
        }
    );
    assert_eq!(
        issue.body,
        "- [x] One\n- [x] Two\n\n## Summary of Changes\n\nBoth done.\n"
    );
    assert!(closed.archived);

    // The rules look at the issue as the request leaves it, so unchecking an
    // item in the same request that sets done is refused.
    let (_dir, project) =
        library_project(&[(".zban/zb-aaaaaa.md", &file_text("todo", "", "- [x] One\n"))]);
    let error = save(&project, "zb-aaaaaa", false, |issue| {
        issue.body = "- [ ] One\n".into();
        issue.status = Status::Done;
    })
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::UncheckedItems);
}

// @mara verifies REQ-AUTO-ARCHIVE
#[test]
fn changes_among_closed_statuses_keep_closed_at_and_the_archive() {
    let (_dir, project) = library_project(&[(
        ".zban/archive/zb-aaaaaa.md",
        &file_text("done", "", "- [ ] Left open by a forced close\n"),
    )]);
    let cancelled = set_status(&project, "zb-aaaaaa", Status::Cancelled, false).unwrap();
    assert_eq!(cancelled.path, archive_path(&project, "zb-aaaaaa"));
    let closed_at = Timestamp::parse("2026-11-12T08:00:00Z");
    assert_eq!(cancelled.issue.unwrap().closed_at, closed_at);

    // Changing the status to done again checks the task items again.
    let error = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap_err();
    assert_eq!(error.code, ErrorCode::UncheckedItems);

    // Edits that keep the status apply no closing rule, and a closed_at given
    // with the request is ignored.
    let edited = save(&project, "zb-aaaaaa", false, |issue| {
        issue.title = "Renamed".into();
        issue.closed_at = None;
    })
    .unwrap();
    assert_eq!(edited.path, archive_path(&project, "zb-aaaaaa"));
    assert_eq!(edited.issue.unwrap().closed_at, closed_at);
}

// @mara verifies REQ-AUTO-ARCHIVE
#[test]
fn archived_issues_stay_loaded_and_closed_children_do_not_block() {
    let (_dir, project) = library_project(&[
        (".zban/zb-aaaaaa.md", &file_text("todo", "", "")),
        (
            ".zban/zb-bbbbbb.md",
            &file_text(
                "todo",
                "parent: zb-aaaaaa\nblocked_by:\n  - zb-cccccc\n",
                "- [x] One\n- [ ] Two\n",
            ),
        ),
        (".zban/zb-cccccc.md", &file_text("in-progress", "", "")),
    ]);
    set_status(&project, "zb-bbbbbb", Status::Cancelled, false).unwrap();
    set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap();

    let files = load(&project);
    let child = find(&files, "zb-bbbbbb");
    assert!(child.archived);
    let issue = child.issue.as_ref().unwrap();
    assert_eq!(issue.parent.as_ref().map(Id::as_str), Some("zb-aaaaaa"));
    assert_eq!(
        issue.blocked_by.iter().map(Id::as_str).collect::<Vec<_>>(),
        ["zb-cccccc"]
    );
    assert_eq!(
        issue.checklist(),
        Checklist {
            checked: 1,
            total: 2
        }
    );
    assert!(find(&files, "zb-aaaaaa").archived);
    assert!(!find(&files, "zb-cccccc").archived);

    // A reopened child is open again, so its parent cannot be reopened and
    // closed again without force.
    set_status(&project, "zb-aaaaaa", Status::InProgress, false).unwrap();
    set_status(&project, "zb-bbbbbb", Status::Todo, false).unwrap();
    let error = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap_err();
    assert_eq!(error.code, ErrorCode::OpenChildren);
}

// @mara verifies REQ-AUTO-ARCHIVE
#[test]
fn a_taken_target_name_fails_with_ambiguous_id_and_changes_nothing() {
    let (_dir, project) = library_project(&[
        (".zban/zb-aaaaaa.md", &file_text("todo", "", "")),
        (".zban/archive/zb-aaaaaa.md", &file_text("done", "", "")),
    ]);
    let before = snapshot(&project);
    let files = load(&project);
    let open = files.iter().find(|file| !file.archived).unwrap();
    let mut issue = open.issue.clone().unwrap();
    issue.status = Status::Done;
    let error = project.save(&files, open, issue, false).unwrap_err();
    assert_eq!(error.code, ErrorCode::AmbiguousId);
    assert_eq!(snapshot(&project), before);
}

// @mara verifies REQ-AUTO-ARCHIVE
#[test]
fn a_failed_move_after_one_write_reports_the_saved_contents() {
    let (_dir, project) = library_project(&[(".zban/zb-aaaaaa.md", &file_text("todo", "", ""))]);
    let error = save(&project, "zb-aaaaaa", false, |issue| {
        issue.status = Status::Done;
        issue.body.push_str("Finished.\n");
        // Block creation of the archive after the project has loaded.
        fs::write(project.archive_dir(), "").unwrap();
    })
    .unwrap_err();
    let path = open_path(&project, "zb-aaaaaa");
    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.contains("status: done\n"), "{saved}");
    assert!(saved.ends_with("Finished.\n"), "{saved}");
    assert_eq!(error.code, ErrorCode::Io);
    assert!(
        error.message.contains(&path.display().to_string()),
        "{error}"
    );
    assert!(
        error.message.contains("do not repeat the command"),
        "{error}"
    );
    assert!(!error.message.contains("retry"), "{error}");
    assert!(error.message.contains("zban check --fix"), "{error}");
}

// @mara verifies REQ-AUTO-ARCHIVE
// @mara verifies ADR-DIRECTORY-SYNC
#[cfg(unix)]
#[test]
fn a_failed_sync_after_a_move_does_not_suggest_repair() {
    check_move_sync_failure(None);
    check_move_sync_failure(Some(Status::Todo));
}

// @mara verifies REQ-AUTO-ARCHIVE
// @mara verifies ADR-DIRECTORY-SYNC
#[cfg(unix)]
#[test]
fn a_failed_sync_after_the_first_close_marks_only_the_second_move_pending() {
    check_move_sync_failure(Some(Status::Done));
}

#[cfg(unix)]
fn check_move_sync_failure(second: Option<Status>) {
    let (_dir, project) = library_project(&[
        (".zban/zb-aaaaaa.md", &file_text("todo", "", "")),
        (".zban/zb-bbbbbb.md", &file_text("todo", "", "")),
    ]);
    let files = load(&project);
    let a = find(&files, "zb-aaaaaa");
    let mut closed = a.issue.clone().unwrap();
    closed.status = Status::Done;
    let mut changes = vec![(a, closed, false)];
    if let Some(status) = second {
        let b = find(&files, "zb-bbbbbb");
        let mut changed = b.issue.clone().unwrap();
        changed.title = "Updated".into();
        changed.status = status;
        changes.push((b, changed, false));
    }

    let message = save_with_unreadable_archive(&project, &files, changes);
    assert!(archive_path(&project, "zb-aaaaaa").exists());
    assert!(!a.path.exists());
    let Some(message) = message else { return };
    assert!(message.contains("moved"), "{message}");
    assert_eq!(
        message.contains("zb-bbbbbb.md"),
        second.is_some(),
        "{message}"
    );
    if second.is_none() {
        assert!(message.starts_with("wrote and moved "), "{message}");
    }
    if second == Some(Status::Done) {
        let saved = fs::read_to_string(open_path(&project, "zb-bbbbbb")).unwrap();
        assert!(saved.contains("status: done\n"), "{saved}");
        assert!(!archive_path(&project, "zb-bbbbbb").exists());
        assert_pending_move(&message, "zb-bbbbbb.md");
    } else {
        assert!(!message.contains("zban check"), "{message}");
    }
}

// @mara verifies REQ-AUTO-ARCHIVE
// @mara verifies ADR-DIRECTORY-SYNC
#[cfg(unix)]
#[test]
fn a_failed_replacement_sync_marks_the_reopen_move_pending() {
    let (_dir, project) = library_project(&[
        (".zban/archive/zb-aaaaaa.md", &file_text("done", "", "")),
        // Already in the right directory for its new status.
        (".zban/archive/zb-bbbbbb.md", &file_text("todo", "", "")),
    ]);
    let files = load(&project);
    let a = find(&files, "zb-aaaaaa");
    let b = find(&files, "zb-bbbbbb");
    let mut reopened = a.issue.clone().unwrap();
    reopened.status = Status::Todo;
    let mut closed = b.issue.clone().unwrap();
    closed.status = Status::Done;
    let changes = vec![(a, reopened, false), (b, closed, false)];
    let Some(message) = save_with_unreadable_archive(&project, &files, changes) else {
        return;
    };
    let saved = fs::read_to_string(&a.path).unwrap();
    assert!(saved.contains("status: todo\n"), "{saved}");
    assert!(!open_path(&project, "zb-aaaaaa").exists());
    assert!(!message.contains("moved"), "{message}");
    assert_pending_move(&message, "zb-aaaaaa.md");
}

#[cfg(unix)]
fn assert_pending_move(message: &str, name: &str) {
    assert!(
        message.contains(&format!("{name} (move pending)")),
        "{message}"
    );
    assert_eq!(message.matches("move pending").count(), 1, "{message}");
    assert_eq!(message.matches("zban check --fix").count(), 1, "{message}");
}

#[cfg(unix)]
fn save_with_unreadable_archive(
    project: &Project,
    files: &[IssueFile],
    changes: Vec<(&IssueFile, Issue, bool)>,
) -> Option<String> {
    use std::os::unix::fs::PermissionsExt as _;

    // Allow renames but deny opening the archive directory for sync.
    let archive = project.archive_dir();
    fs::create_dir_all(&archive).unwrap();
    fs::set_permissions(&archive, fs::Permissions::from_mode(0o300)).unwrap();
    let readable = fs::File::open(&archive).is_ok();
    let result = project.save_all(files, changes);
    fs::set_permissions(&archive, fs::Permissions::from_mode(0o700)).unwrap();
    if readable {
        result.unwrap();
        eprintln!("skipped the failed sync: this process can open a directory without read access");
        return None;
    }
    let error = result.unwrap_err();
    assert_eq!(error.code, ErrorCode::Io);
    let message = error.message;
    assert!(message.contains("cannot sync"), "{message}");
    assert!(message.contains("power loss"), "{message}");
    assert!(!message.contains("retry"), "{message}");
    assert_eq!(
        message.matches("do not repeat the command").count(),
        1,
        "{message}"
    );
    Some(message)
}

// @mara verifies REQ-AUTO-ARCHIVE
#[test]
fn a_misplaced_file_ends_where_its_new_status_belongs() {
    // A close whose move was interrupted leaves a done issue in `.zban/`.
    // Reopening it needs no move, and closing it again archives it.
    let (_dir, project) = library_project(&[(".zban/zb-aaaaaa.md", &file_text("done", "", ""))]);
    let reopened = set_status(&project, "zb-aaaaaa", Status::Todo, false).unwrap();
    assert_eq!(reopened.path, open_path(&project, "zb-aaaaaa"));
    let closed = set_status(&project, "zb-aaaaaa", Status::Done, false).unwrap();
    assert_eq!(closed.path, archive_path(&project, "zb-aaaaaa"));

    // Placement on its own moves a misplaced file, as `check --fix` will.
    write_files(
        project.root(),
        &[(".zban/archive/zb-bbbbbb.md", &file_text("todo", "", ""))],
    );
    let files = load(&project);
    let placed = project.place(find(&files, "zb-bbbbbb")).unwrap();
    assert_eq!(placed.path, open_path(&project, "zb-bbbbbb"));
    assert_eq!(load(&project).len(), 2);
}

// @mara verifies REQ-DAMAGED-DATA
#[test]
fn an_unreadable_file_fails_with_unreadable() {
    let (_dir, project) = library_project(&[(
        ".zban/zb-aaaaaa.md",
        "---\ntitle: T\nstatus: open\ntype: task\ncreated_at: 2026-11-11T20:00:00Z\n---\n",
    )]);
    let files = load(&project);
    let file = find(&files, "zb-aaaaaa");
    let issue = Issue::new("T", Timestamp::now());
    let error = project.save(&files, file, issue, false).unwrap_err();
    assert_eq!(error.code, ErrorCode::Unreadable);
    assert!(error.message.contains("status"), "{}", error.message);
}
