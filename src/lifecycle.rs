//! Status changes, checklists and archiving (`REQ-CLOSE-CHECKLIST`).

use crate::error::{Error, ErrorCode, Result};
use crate::id::Id;
use crate::issue::{Issue, Status};
use crate::markdown;
use std::path::{Path, PathBuf};

use crate::store::{self, IssueFile, Project};
use crate::timestamp::Timestamp;

/// Checklist progress: the task items in a body and how many are checked.
/// Items inside fenced code blocks do not count.
// @mara implements REQ-CLOSE-CHECKLIST
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct Checklist {
    pub checked: usize,
    pub total: usize,
}

impl Checklist {
    pub fn of(body: &str) -> Self {
        let mut checklist = Self::default();
        let lines = markdown::lines_outside_fences(body);
        for checked in lines.filter_map(|(_, line)| markdown::task_item(line)) {
            checklist.total += 1;
            checklist.checked += usize::from(checked);
        }
        checklist
    }

    pub fn unchecked(self) -> usize {
        self.total - self.checked
    }
}

impl Issue {
    /// The checklist progress of the body, which listings report.
    pub fn checklist(&self) -> Checklist {
        Checklist::of(&self.body)
    }
}

impl Project {
    /// Writes `issue` as the new state of `file`, one of the loaded `files`,
    /// following `REQ-CLOSE-CHECKLIST`. Nothing is written when the change is
    /// refused.
    ///
    /// - Changing the status to `done` fails with `unchecked_items` while
    ///   `issue` has unchecked task items, and changing it to `done` or
    ///   `cancelled` fails with `open_children` while an issue in `files`
    ///   whose parent is this one is open. `force` skips both rules. Other
    ///   issues are never changed.
    /// - `closed_at` is set when the status changes from open to closed and
    ///   removed when it changes back; otherwise it keeps its value. Any
    ///   `closed_at` in `issue` is ignored.
    /// - The file is rewritten in place. After a change between open and
    ///   closed it is then renamed into the directory its status requires.
    ///
    /// Fails with `unreadable` when `file` holds no readable issue.
    // @mara implements REQ-CLOSE-CHECKLIST
    pub fn save(
        &self,
        files: &[IssueFile],
        file: &IssueFile,
        issue: Issue,
        force: bool,
    ) -> Result<IssueFile> {
        let mut written = self.save_all(files, vec![(file, issue, force)])?;
        Ok(written.remove(0))
    }

    /// Writes each of `changes`, a file, its new issue and whether to force
    /// the closing rules, as [`Project::save`] writes one, and returns the
    /// written files in the same order. Every change is checked before
    /// anything is written. [`Project::replace_all`] compares every file
    /// before the first rename. Moves between directories happen last.
    // @mara implements REQ-AUTO-ARCHIVE
    // @mara implements ADR-AUTO-ARCHIVE
    // @mara implements REQ-CLOSE-CHECKLIST
    // @mara implements ADR-NO-CASCADE
    pub fn save_all(
        &self,
        files: &[IssueFile],
        changes: Vec<(&IssueFile, Issue, bool)>,
    ) -> Result<Vec<IssueFile>> {
        let mut checked = Vec::with_capacity(changes.len());
        for (file, mut issue, force) in changes {
            let (Some(id), Some(before)) = (&file.id, &file.issue) else {
                return Err(file.unreadable());
            };
            if !force && issue.status != before.status {
                refuse_unfinished(files, id, &issue)?;
            }
            let was_closed = before.status.is_closed();
            let crosses = was_closed != issue.status.is_closed();
            issue.closed_at = match (was_closed, issue.status.is_closed()) {
                (_, false) => None,
                (false, true) => Some(Timestamp::now()),
                (true, true) => before.closed_at.clone(),
            };
            if crosses {
                // Refuse a taken target name before writing anything.
                self.destination(file, issue.status.is_closed())?;
            }
            checked.push((file, issue, crosses));
        }
        let replacements: Vec<_> = checked
            .iter()
            .map(|(file, issue, _)| (*file, issue))
            .collect();
        let written = self.replace_all(&replacements)?;
        let paths: Vec<_> = written.iter().map(|file| file.path.clone()).collect();
        written
            .into_iter()
            .zip(&checked)
            .map(|(written, (_, _, crosses))| {
                if !*crosses {
                    return Ok(written);
                }
                self.place(&written).map_err(|error| match paths.len() {
                    1 => error,
                    _ => moved_after_batch(error, &paths),
                })
            })
            .collect()
    }
}

/// The error of a move that failed after the files at `written`, more than
/// one, were replaced: it names the written files, drops any advice to retry
/// and says how to repair a misplaced file (`REQ-AUTO-ARCHIVE`). It keeps the
/// code of `error`, except that `conflict`, which tells agents to show the
/// issue again and retry, becomes `io`.
fn moved_after_batch(error: Error, written: &[PathBuf]) -> Error {
    let code = match error.code {
        ErrorCode::Conflict => ErrorCode::Io,
        code => code,
    };
    let reason = error
        .message
        .strip_suffix(store::RETRY)
        .unwrap_or(&error.message);
    let written: Vec<&Path> = written.iter().map(PathBuf::as_path).collect();
    Error::new(
        code,
        format!(
            "wrote {}, but then {reason}; those contents are already written, so do not repeat \
             the command; `zban check` reports a file left in the wrong directory, and \
             `zban check --fix` moves it",
            store::paths(&written)
        ),
    )
}

/// Refuses creating `issue` as `done` with unchecked task items, which
/// cannot be forced (`REQ-CLOSE-CHECKLIST`). A new issue has no children.
// @mara implements REQ-CLOSE-CHECKLIST
pub(crate) fn refuse_unfinished_creation(issue: &Issue) -> Result<()> {
    refuse_unchecked(
        issue,
        "the new issue",
        "create it open and then force setting done",
    )
}

/// Refuses closing `issue` while its work is unfinished: `done` with
/// unchecked task items, or `done` or `cancelled` with open children.
fn refuse_unfinished(files: &[IssueFile], id: &Id, issue: &Issue) -> Result<()> {
    refuse_unchecked(issue, id.as_str(), "force setting done")?;
    if issue.status.is_closed() {
        let children = open_children(files, id);
        if !children.is_empty() {
            let names: Vec<_> = children.iter().map(Id::as_str).collect();
            return Err(Error::new(
                ErrorCode::OpenChildren,
                format!(
                    "{id} has open children: {}; close or cancel each child first, or force setting {}",
                    names.join(", "),
                    issue.status
                ),
            ));
        }
    }
    Ok(())
}

/// Fails with `unchecked_items` when `issue` is `done` with unchecked task
/// items. The message names the issue as `name` and offers `remedy` besides
/// checking the items.
fn refuse_unchecked(issue: &Issue, name: &str, remedy: &str) -> Result<()> {
    if issue.status != Status::Done {
        return Ok(());
    }
    match issue.checklist().unchecked() {
        0 => Ok(()),
        unchecked => {
            let items = if unchecked == 1 { "item" } else { "items" };
            Err(Error::new(
                ErrorCode::UncheckedItems,
                format!(
                    "{name} has {unchecked} unchecked task {items}; check them first, or {remedy}"
                ),
            ))
        }
    }
}

/// The open issues whose parent is `id`, sorted by ID.
fn open_children(files: &[IssueFile], id: &Id) -> Vec<Id> {
    let mut children: Vec<Id> = files
        .iter()
        .filter_map(|file| {
            let child = file.id.as_ref()?;
            let issue = file.issue.as_ref()?;
            (child != id && issue.parent.as_ref() == Some(id) && !issue.status.is_closed())
                .then(|| child.clone())
        })
        .collect();
    children.sort();
    children.dedup();
    children
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_that_fails_after_a_batch_never_reports_conflict() {
        let written = [PathBuf::from("a.md"), PathBuf::from("b.md")];
        let vanished = Error::new(
            ErrorCode::Conflict,
            format!(
                "a.md was moved or deleted since it was read{}",
                store::RETRY
            ),
        );
        let error = moved_after_batch(vanished, &written);
        assert_eq!(error.code, ErrorCode::Io);
        assert!(
            error.message.starts_with(
                "wrote a.md, b.md, but then a.md was moved or deleted since it was read;"
            ),
            "{error}"
        );
        assert!(!error.message.contains("retry"), "{error}");
        let taken = Error::new(ErrorCode::AmbiguousId, "a.md cannot move to archive/a.md");
        assert_eq!(
            moved_after_batch(taken, &written).code,
            ErrorCode::AmbiguousId
        );
    }

    #[test]
    fn checklist_counts_task_items_outside_fences() {
        let body = "\
Intro with - [ ] inline text.

- [x] one
  - [ ] nested
* [X] two
+ [ ] three

```markdown
- [ ] example
```

~~~
- [x] example
~~~
";
        assert_eq!(
            Checklist::of(body),
            Checklist {
                checked: 2,
                total: 4
            }
        );
        assert_eq!(Checklist::of(body).unchecked(), 2);
        assert_eq!(Checklist::of(""), Checklist::default());
    }
}
