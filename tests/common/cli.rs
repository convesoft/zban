//! The fixture project that the command-line tests of `VER-CLI` share.

use std::path::PathBuf;

use tempfile::TempDir;

use super::{archived, issue, open, project};

// The fixture of `fixture`: one letter repeated, named after the issue.
pub const E: &str = "zb-eeeeee"; // epic, the parent of A, B and F
pub const A: &str = "zb-aaaaaa"; // high task, ready, tagged storage
pub const B: &str = "zb-bbbbbb"; // critical bug in progress, tagged storage and cli
pub const C: &str = "zb-cccccc"; // low draft feature
pub const D: &str = "zb-dddddd"; // child of A, blocked by B
pub const F: &str = "zb-ffffff"; // done child of E, tagged cli
pub const G: &str = "zb-gggggg"; // cancelled high task

/// A project of the issues above, in a directory that lasts as long as the
/// returned [`TempDir`], and its root.
pub fn fixture() -> (TempDir, PathBuf) {
    project(&[
        (open(E), issue("Storage epic", "todo", "epic", "", 1, "")),
        (
            open(A),
            issue(
                "Parse files",
                "todo",
                "task",
                &format!("priority: high\ntags:\n  - storage\nparent: {E}\n"),
                2,
                "Read the FRONTMATTER.\n\n- [x] one\n- [ ] two\n",
            ),
        ),
        (
            open(B),
            issue(
                "Crash on empty title",
                "in-progress",
                "bug",
                &format!("priority: critical\ntags:\n  - storage\n  - cli\nparent: {E}\n"),
                3,
                "",
            ),
        ),
        (
            open(C),
            issue("Search Me", "draft", "feature", "priority: low\n", 4, ""),
        ),
        (
            open(D),
            issue(
                "Write files",
                "todo",
                "task",
                &format!("parent: {A}\nblocked_by:\n  - {B}\n"),
                5,
                "",
            ),
        ),
        (
            archived(F),
            issue(
                "Old task",
                "done",
                "task",
                &format!("tags:\n  - cli\nparent: {E}\n"),
                6,
                "",
            ),
        ),
        (
            archived(G),
            issue(
                "Dropped idea",
                "cancelled",
                "task",
                "priority: high\n",
                7,
                "",
            ),
        ),
    ])
}
