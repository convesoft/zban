---
title: Report output that could not be written instead of exiting 0
status: done
type: bug
created_at: 2026-12-28T08:11:11Z
closed_at: 2026-12-28T08:27:02Z
---

`write_out` in `src/command.blood` drops every write error, not only a closed pipe. So `zban list >/dev/full`, `zban --json list >/dev/full` and `zban prime >/dev/full` exit 0 although the output was lost. This contradicts REQ-JSON-OUTPUT.

## Goal

A caller can tell that the output was lost, and does not repeat a change that was saved. `zban mcp` stays as it is.

## Done when

- [x] A failure to write standard output, other than a closed pipe, exits 1 with an `io` error on standard error.
- [x] After `create`, `update` and `delete` the message does not suggest that the change failed.
- [x] A closed pipe stays silent and keeps the exit status of the command.
- [x] An outside test linked to REQ-JSON-OUTPUT failed before the fix and passes after it.
- [x] `dev checks` passes.

## Summary of Changes

`write_out` in `src/command.blood` now returns the exit status. A closed pipe keeps the status of the command. Any other failure prints an `io` error on standard error and gives status 1. After a command that ran, the error starts with "the command finished, but", so that nobody repeats a saved change. If the JSON document of an error is lost, standard error names that error first. REQ-JSON-OUTPUT and the table of error codes state the rule.

Checks: `dev checks` passed on `main` at 04bf19e with 171 and 129 tests and 33 contracts. `output_that_cannot_be_written_is_an_io_error` in `tests/cli_errors_tests.blood` failed before the fix (exit status 0). `a_closed_pipe_is_no_error` starts zban after the reader has ended. macOS is untested. The test writes to a standard output that is open only for reading, because macOS has no `/dev/full` and the release runs the tests there.

Ruled out: copying the output to add its last newline, which would hold a large list in memory twice.
