---
title: Report partial writes without misleading retry advice
status: done
type: task
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:18:23Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94.

Three functions build an error that says a change is already applied and must not be repeated, each in other words: `sync_dirs` and `already_applied` (`src/store.rs`, about lines 490–500 and 706–751) and `moved_after_batch` (`src/lifecycle.rs`, about lines 111–152). At their seams:

- a directory sync that fails after the move of a batch succeeded is wrapped again by `moved_after_batch`, which repeats the advice and warns of a misplaced file although the move succeeded;
- a failed rename plus a failed sync in `replace_all` repeats the list of replaced files and the advice;
- `moved_after_batch` strips `store::RETRY` from a message text to undo `store::conflict`;
- a close or reopen of one file whose move fails after the content was written still returns the plain error of the move, with retry advice for a vanished source. Milestone zb-ybvth5 kept that on purpose for one file (zb-w9383v, `REQ-AUTO-ARCHIVE`); decide here whether one file should get the same message as a batch.

Relevant items: `REQ-AUTO-ARCHIVE`, `ADR-WRITE-LOCK`, `ADR-DIRECTORY-SYNC`.

## Tasks

- [x] Build these messages in one place in the store, from the failed path and the OS error, and tell a failed move from a failed sync after a move
- [x] Decide what to report for a single file and cover the choice in a regression test. Update `REQ-AUTO-ARCHIVE` if the guarantee changes.

## Done when

- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [x] `zban check` reports no errors

## Summary of Changes

The store now reports completed writes once and keeps the failed path and OS error for each rename and directory sync. Only a failed move suggests `zban check --fix`. A successful move followed by a failed sync reports the move and the risk of power loss.

REQ-AUTO-ARCHIVE, ADR-WRITE-LOCK and ADR-DIRECTORY-SYNC now cover single-file and batch updates. A vanished source after a single save now gives `io` because retrying `conflict` could duplicate an append. A taken target still gives `ambiguous_id`. Pre-write conflicts still advise a retry. The store decides this before formatting the error, so the lifecycle no longer strips advice from messages.

The single-file regression failed before the fix and passed afterward. A debug CLI run reproduced a blocked move, a failed sync after a successful move, and a failed rename plus failed sync. Each now warns once. The existing two-file assertions are unchanged.

Passed locally with `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (214 passed), `pnpm mara --no-daemon project fix`, `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate` and `zban check`. Pull request CI covers formatting, Clippy, tests on Linux and macOS, the minimum Rust version, and Mara validation. CI has not run here.
