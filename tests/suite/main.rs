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

// zb-hskh3m
mod check;
mod check_fix;
mod mcp;
mod prime;
mod request_faults;
