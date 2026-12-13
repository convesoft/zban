---
title: Compare the file's bytes under the lock before moving it
status: done
type: bug
priority: high
blocked_by:
  - zb-k9w0th
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:39:31Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Exotic: it needs another zban process to change the issue between a load and the move. Wave: behavior, after zb-k9w0th.

`Project::place` (`src/store.rs`, about lines 514–547) moves a file between `.zban/` and the archive without the byte comparison that `replace_all` and `delete` make under the lock (`ADR-WRITE-LOCK`, `REQ-NO-LOST-UPDATES`). If `zban check --fix` loads a misplaced closed issue and another process reopens it before the move, the open issue lands in the archive. The same window exists between the replacements and the move of a close. Its fallback test for a vanished source also follows symbolic links, unlike the rest of the file.

## Tasks

- [x] Compare the bytes under the lock in `place` before the move, and use `symlink_metadata` in the fallback
- [x] Cover it with the pause point if that is straightforward

## Done when

- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

The store checks the destination first, then compares the source bytes under the same lock as the rename. A taken destination still gives `ambiguous_id`. The rename fallback uses `symlink_metadata` to distinguish a missing source from a dangling link.

REQ-NO-LOST-UPDATES, REQ-AUTO-ARCHIVE and ADR-WRITE-LOCK cover both outcomes. A stale standalone move gives `conflict`. After a save, a changed or missing source gives `io` with the written paths and repair instructions. Retrying the update could duplicate an append.

ADR-DEBUG-PAUSE-POINT now covers the pause before a move. Both CLI regressions in `cargo test --test write_pause a_stale_move` failed before the fix and passed afterward. A concurrent reopen stays in place. A concurrent append survives the failed close and a later `check --fix` with both edits intact.

Passed locally with `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (220 passed), `pnpm mara --no-daemon project fix`, `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate` and `zban check`. Pull request CI covers formatting, Clippy, tests on Linux and macOS, the minimum Rust version, and Mara validation. CI has not run here.
