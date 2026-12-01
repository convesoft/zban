---
title: Build the already-applied errors of the write path in one place
status: todo
type: task
priority: deferred
tags:
  - deferred
  - backlog
created_at: 2026-12-01T12:03:37Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Structural debt with rare wrong messages. Wave: seam.

Three functions build an error that says a change is already applied and must not be repeated, each in other words: `sync_dirs` and `already_applied` (`src/store.rs`, about lines 490–500 and 706–751) and `moved_after_batch` (`src/lifecycle.rs`, about lines 111–152). At their seams:

- a directory sync that fails after the move of a batch succeeded is wrapped again by `moved_after_batch`, which repeats the advice and warns of a misplaced file although the move succeeded;
- a failed rename plus a failed sync in `replace_all` repeats the list of replaced files and the advice;
- `moved_after_batch` strips `store::RETRY` from a message text to undo `store::conflict`;
- a close or reopen of one file whose move fails after the content was written still returns the plain error of the move, with retry advice for a vanished source. Milestone zb-ybvth5 kept that on purpose for one file (zb-w9383v, `DES-LIFECYCLE`); decide here whether one file should get the same message as a batch.

Relevant items: `DES-SHARED-CORE`, `DES-LIFECYCLE`, `ADR-WRITE-LOCK`, `ADR-DIRECTORY-SYNC`.

## Tasks

- [ ] Build these messages in one place in the store, from the failed path and the OS error, and tell a failed move from a failed sync after a move
- [ ] Decide the single-file case and record it in `DES-LIFECYCLE`

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [ ] `zban check` reports no errors
