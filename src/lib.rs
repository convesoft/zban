//! The zban core library: the issue model, the file store and the operations
//! that the `zban` command line and MCP server adapt.

pub mod check;
pub mod config;
pub mod error;
pub mod guide;
pub mod handoff;
pub mod id;
pub mod issue;
pub mod lifecycle;
mod markdown;
pub mod operations;
// @mara enforces ADR-DEBUG-PAUSE-POINT
#[cfg(debug_assertions)]
mod pause;
#[cfg(not(debug_assertions))]
mod pause {
    pub(crate) fn pause(_: &std::path::Path) -> crate::Result<()> {
        Ok(())
    }
}
pub mod relations;
pub mod store;
pub mod timestamp;
mod yaml;

pub use check::Finding;
pub use error::{Error, ErrorCode, Result};
pub use guide::Surface;
pub use handoff::Handoff;
pub use id::{Id, Prefix};
pub use issue::{Issue, IssueType, Priority, Problem, ProblemCode, Severity, Status};
pub use lifecycle::Checklist;
#[cfg(debug_assertions)]
#[doc(hidden)]
pub use pause::set_test_pause_directory;
pub use relations::{ChildCounts, Entry, Graph, IssueRef, NotReady, Reverse};
pub use store::{IssueFile, Project};
pub use timestamp::Timestamp;
