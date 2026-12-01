---
title: Share one child-process guard and the pause-point helpers in tests/common
status: todo
type: task
priority: deferred
tags:
  - deferred
  - backlog
created_at: 2026-12-01T12:03:37Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Test debt, with hangs and leaked processes when a test fails. Wave: seam.

- `tests/simultaneous_changes.rs` (about lines 119–147 and 201–211) starts `zban` itself: it does not remove `ZBAN_TEST_PAUSE`, waits without a deadline and leaves children running when an assertion fails. `tests/issue_files.rs` (about line 873) also keeps the variable.
- The pause-point helpers (start, wait for the pause, resume, finish, list names) are written three times, in `tests/write_pause.rs`, `tests/check_fix.rs` and `tests/two_file_update.rs`, and differ: `write_pause.rs` has no cleanup guard and does not reap a killed child; `write_pause.rs` and `two_file_update.rs` wait for the exit before reading the pipes, which can block on large output.

`tests/common/mod.rs` already has `Running`, `DEADLINE`, `output_by`, `exit_status_by` and `kill`. Relevant items: `ADR-DEBUG-PAUSE-POINT`, `VER-ISSUE-FILES`, `VER-CHECK`.

## Tasks

- [ ] Add one guarded child helper to `tests/common` that removes `ZBAN_TEST_PAUSE` unless given a pause directory, has a deadline and ends the child on drop
- [ ] Move the pause-point helpers there and use them in the three files; use the guard in `tests/simultaneous_changes.rs` and `tests/issue_files.rs`

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, with the same test names as before
- [ ] `zban check` reports no errors
