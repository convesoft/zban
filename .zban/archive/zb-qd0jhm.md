---
title: Share one child-process guard and the pause-point helpers in tests/common
status: done
type: task
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:17:36Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Test debt, with hangs and leaked processes when a test fails.

- `tests/simultaneous_changes.rs` (about lines 119–147 and 201–211) starts `zban` itself: it does not remove `ZBAN_TEST_PAUSE`, waits without a deadline and leaves children running when an assertion fails. `tests/issue_files.rs` (about line 873) also keeps the variable.
- The pause-point helpers (start, wait for the pause, resume, finish, list names) are written three times, in `tests/write_pause.rs`, `tests/check_fix.rs` and `tests/two_file_update.rs`, and differ: `write_pause.rs` has no cleanup guard and does not reap a killed child; `write_pause.rs` and `two_file_update.rs` wait for the exit before reading the pipes, which can block on large output.

`tests/common/mod.rs` already has `Running`, `DEADLINE`, `output_by`, `exit_status_by` and `kill`. Relevant items: `ADR-DEBUG-PAUSE-POINT`, `REQ-NO-LOST-UPDATES`, `REQ-CHECK`.

## Tasks

- [x] Add one guarded child helper to `tests/common` that removes `ZBAN_TEST_PAUSE` unless given a pause directory, has a deadline and ends the child on drop
- [x] Move the pause-point helpers there and use them in the three files; use the guard in `tests/simultaneous_changes.rs` and `tests/issue_files.rs`

## Done when

- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, with the same test names as before
- [x] `zban check` reports no errors

## Summary of Changes

Each Running guard owns one child. Dropping it kills and reaps the child, including when a test panics or a later spawn fails. The five suites share the guard, which clears inherited ZBAN_TEST_PAUSE unless a test supplies a directory. The pause tests share marker handling and drain both pipes before waiting for exit. The race still has one deadline per round.

This change only affects tests. ADR-DEBUG-PAUSE-POINT, REQ-NO-LOST-UPDATES and REQ-CHECK are unchanged. The partial-write assertions and all 32 Mara markers in the touched tests are identical to the base.

- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` passed. All 211 tests passed. The output of `cargo test -- --list` matched 9d4e139 byte for byte.
- Both `pnpm mara --no-daemon schema validate` and `pnpm mara --no-daemon project validate` reported zero errors and warnings. `zban check` found no problems.
- Sixteen targeted tests passed with ZBAN_TEST_PAUSE set to a missing directory. A temporary probe confirmed cleanup after panic and timeout and read 1 MiB from each pipe.

Pull request CI covers formatting, Clippy, Mara validation and locked tests on Linux, macOS and the minimum Rust version.
