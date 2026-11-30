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

`src/store.rs` gains `sync_dirs`, which opens a directory and syncs it with `File::sync_all`. After publishing or deleting an issue or publishing the configuration, zban attempts the directory syncs in order, after any exclusive lock used for the change is released, and stops on the first error other than unsupported: `replace` syncs the file's directory, `place` syncs the destination directory of a move, then the source, `delete` syncs the file's directory, `create` syncs its directory after trying to remove the temporary name, and `.zban/` as well for a create in the archive, `write_config` syncs `.zban/`, and `init` then syncs the directory that holds the new `.zban/`. A newly created archive or `.zban/` is synced when the issue or configuration has been published and no preceding sync returned a fatal error. Cleanup after an abandoned write or failed init is not synced. The pause point keeps its place at the end of `Staged::write`; no locking, read or write was reordered. The guarantee is in `DES-SHARED-CORE`, the design item that describes the write steps (rather than `DES-ISSUE-FILE`, "Placement" or `DES-PROJECT-LAYOUT`, which the task named), and the decision in the new `ADR-DIRECTORY-SYNC`, both provisional until the maintainer reviews them. `REQ-PRESERVE-CONTENT` is unchanged.

No test was added. The existing fixtures check the write results. The directory sync calls and their order were checked by reading.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass; `pnpm mara project fix` has nothing to fix; `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors and 0 warnings; `zban check` reports no problems.

## Decisions made

- The sync runs after any exclusive lock used for the change is released, not inside it; a create that hard-links its file holds none. For a replacement or deletion, `ADR-WRITE-LOCK` ends the lock with the rename or removal, and holding it through an fsync would make every other zban read and write wait for the disk. Another process can read a change just before it is synced, as with any change not yet reported. A successful sync also flushes earlier pending changes to that directory's entries. The maintainer's review kept this choice.
- A failed sync fails with `io`. The file or directory change is already applied by then, so the message names it (`created`, `replaced`, `moved ... to`, `deleted`, `wrote`), says that a power loss may undo it, and says not to repeat the command, which could create a duplicate issue or append text twice. If syncing the replacement fails during a close, the file stays in `.zban/` with its new closed status. `check` reports it as misplaced. Once the filesystem is working, `check --fix` can move it if the destination is free. The reverse applies to reopening.
- "Cannot sync a directory" means unsupported as for the lock (`Unsupported`, `ENOSYS`, `ENOTSUP`, `EOPNOTSUPP`) or `EINVAL`. On Linux, `fsync(2)` documents `EINVAL` for an object that does not support synchronization; on macOS, Rust's directory sync uses `fcntl(F_FULLFSYNC)`. The maintainer's review kept `EINVAL`.
- A move syncs the destination directory first. Once the destination directory has been synced successfully and its own entry is durable, a power loss before the source directory is synced can leave both names. `check` reports that as `duplicate_id`.
- Creating the archive and creating `.zban/` in `init` are synced too, as part of the same defect. Deleting leftover temporary files in `check --fix` is not synced: a power loss can only bring back a leftover that `check` reports again.
- The `io` message after a failed sync says "that change is already applied", naming the step it follows, instead of "the change is in place", which was untrue for a close whose replacement sync failed before the move.
