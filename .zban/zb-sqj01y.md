---
title: Compare the file's bytes under the lock before moving it
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
blocked_by:
  - zb-k9w0th
created_at: 2026-12-01T12:03:37Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Exotic: it needs another zban process to change the issue between a load and the move. Wave: behavior, after zb-k9w0th.

`Project::place` (`src/store.rs`, about lines 514–547) moves a file between `.zban/` and the archive without the byte comparison that `replace_all` and `delete` make under the lock (`ADR-WRITE-LOCK`, `REQ-NO-LOST-UPDATES`). If `zban check --fix` loads a misplaced closed issue and another process reopens it before the move, the open issue lands in the archive. The same window exists between the replacements and the move of a close. Its fallback test for a vanished source also follows symbolic links, unlike the rest of the file.

## Tasks

- [ ] Compare the bytes under the lock in `place` before the move, and use `symlink_metadata` in the fallback
- [ ] Cover it with the pause point if that is straightforward

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `zban check` reports no errors
