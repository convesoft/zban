//! Every integration test, linked into one binary. The tests drive the zban
//! executable that `ZBAN_BIN` names from outside and use none of its code.
//! `scripts/test.sh` builds a debug zban and runs them.

// The last user of a helper may have moved to Blood already. All of this goes in the last step.
#[allow(dead_code)]
mod common;

// zb-fdk4ta
mod cli;
mod cli_errors;
mod cli_list;
mod handoff;
mod tags;

// zb-je29s5
mod issue_files;
mod lifecycle_cli;
mod no_git;
mod project_layout;
mod relation_errors;
mod remove_related;
mod self_reference;
mod simultaneous_changes;
mod two_file_update;

// zb-hskh3m
mod check;
mod check_fix;
mod mcp;
mod prime;
mod request_faults;
