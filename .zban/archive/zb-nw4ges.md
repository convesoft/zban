---
title: Split src/store.rs into the store, its write primitives and its tests
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
blocked_by:
  - zb-k9w0th
  - zb-sqj01y
  - zb-t9rzyz
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:00:49Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Structural debt. Wave: split, after the issues that change `src/store.rs`.

`src/store.rs` is 1,215 lines and holds three concerns: the project and issue store (about 600 lines); the file-system primitives for locking, syncing, staging and linking with their error helpers (`with_lock`, `sync_dirs`, `Staged`, `Link`, `hard_link`, the temporary-file names, `unsupported`, `unchanged`, `conflict`, `already_applied`; about 250 lines); and its unit tests (about 350 lines). The audit recommends `src/store.rs`, `src/store/write.rs` and `src/store/tests.rs`, in the way `src/cli.rs` has `src/cli/`, and not a smaller `staged.rs`. If `src/operations.rs` (777 lines) passes about 800, move its view types to a private `src/operations/views.rs` in the same way.

## Tasks

- [ ] Move the write primitives to `src/store/write.rs` and the unit tests to `src/store/tests.rs`, changing no behaviour
- [ ] Keep every `// @mara implements` marker on its declaration

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, with the same test names as before
- [ ] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [ ] `zban check` reports no errors

## Reasons for Cancelling

File length alone does not justify moving the write path and its tests. Revisit the split if a specific change needs it.
