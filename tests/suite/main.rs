//! Every integration test, linked into one binary. Each file directly under
//! `tests/` would link the crate and its dependencies again on every build.

mod common;

mod check;
mod check_fix;
mod cli;
mod cli_errors;
mod cli_list;
mod handoff;
mod ids;
mod issue_files;
mod lifecycle;
mod lifecycle_cli;
mod mcp;
mod mcp_errors;
mod no_git;
mod prime;
mod project_layout;
mod relation_errors;
mod relations;
mod remove_related;
mod request_faults;
mod self_reference;
mod simultaneous_changes;
mod tags;
mod two_file_update;
mod write_pause;
