---
title: Sync the directory after a write so that the change survives a power loss
status: done
type: task
priority: low
parent: zb-ybvth5
blocked_by:
  - zb-kjnq43
created_at: 2026-11-30T15:47:32Z
closed_at: 2026-11-30T18:40:05Z
---

`Staged::write` in `src/store.rs` syncs a temporary file before it is renamed or linked into place, but nothing syncs the directory afterwards. The contents are safe: an issue file always holds the old bytes or the new ones (`REQ-PRESERVE-CONTENT`). After a power loss, though, the directory entry may not have reached the disk. A create, update, close or delete that zban reported as done can then be undone, and a close can be left with its file in the wrong directory, which `zban check` reports as misplaced.

Mara syncs the directory after each rename: `sync_directory` in `crates/mara/src/write.rs` of https://github.com/convesoft/mara. Found on 2026-11-30 while comparing the two write paths. The behaviour is the same in 0.1.0.

Do this after zb-kjnq43, which changes the same file.

## Tasks

- [x] Sync the directory after each rename, link or removal that a write makes in `.zban/` or `.zban/archive/`; a move between the two syncs both
- [x] Go on where the file system cannot sync a directory, as `ADR-WRITE-LOCK` does where it has no advisory locks, and fail with `io` on any other error. Decide what a failure after the rename reports, since the change is then already in place
- [x] State the guarantee in the design item that describes the write steps (`DES-ISSUE-FILE`, "Placement", or `DES-PROJECT-LAYOUT`), not in a requirement
- [x] Add a test only if one can show the sync without fault injection; otherwise say in the summary that the change was checked by reading

## Done when

- [x] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

`src/store.rs` gains `sync_dirs`, which opens a directory and syncs it with `File::sync_all`, and calls it after each rename, link or removal of a write, once the exclusive lock is released: `replace` syncs the file's directory, `place` syncs both directories of a move (target first), `delete` syncs the file's directory, `create` syncs its directory once the temporary name is gone, and `.zban/` as well for a create in the archive, `write_config` syncs `.zban/`, and `init` syncs the directory that holds the new `.zban/`. The pause point keeps its place at the end of `Staged::write`; no locking, read or write was reordered. The guarantee is in `DES-SHARED-CORE`, the design item that describes the write steps, and the decision in the new `ADR-DIRECTORY-SYNC`, both provisional until the maintainer reviews them. `REQ-PRESERVE-CONTENT` is unchanged.

No test was added: no test can show a directory sync without fault injection or a power loss, so the change was checked by reading. The existing tests run every synced path (init, create open and closed, update, close, reopen, delete, check --fix moves) on a real file system, where a failing sync would fail them. `strace` is not installed and `perf trace` lacks BPF permission here, so the syscalls were not traced either.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass; `pnpm mara project fix` has nothing to fix; `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors and 0 warnings; `zban check` reports no problems.

## Decisions made

- The sync happens after the exclusive lock is released, not inside it: `ADR-WRITE-LOCK` ends the lock with the rename or removal, and holding it through an fsync would make every other zban read and write wait for the disk. Another process can read a change just before it is synced, as with any change not yet reported.
- A failed sync after the rename fails with `io`, and the message names what is in place (`created`, `replaced`, `moved ... to`, `deleted`, `wrote`), says a power loss may undo it, and says not to repeat the command, which could create a duplicate issue or append text twice. A close whose first sync fails stops before the move; `check --fix` moves the file.
- "Cannot sync a directory" means unsupported as for the lock (`Unsupported`, `ENOSYS`, `ENOTSUP`, `EOPNOTSUPP`) or `EINVAL`, which `fsync(2)` documents for a file that does not support synchronization.
- A move syncs the directory that gained the entry first, so a power loss between the two syncs can leave the file in both directories, never in neither.
- Creating the archive and creating `.zban/` in `init` are synced too, as part of the same defect. Deleting leftover temporary files in `check --fix` is not synced: a power loss can only bring back a leftover that `check` reports again.
