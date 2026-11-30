---
title: Sync the directory after a write so that the change survives a power loss
status: in-progress
type: task
priority: low
parent: zb-ybvth5
blocked_by:
  - zb-kjnq43
created_at: 2026-11-30T15:47:32Z
---

`Staged::write` in `src/store.rs` syncs a temporary file before it is renamed or linked into place, but nothing syncs the directory afterwards. The contents are safe: an issue file always holds the old bytes or the new ones (`REQ-PRESERVE-CONTENT`). After a power loss, though, the directory entry may not have reached the disk. A create, update, close or delete that zban reported as done can then be undone, and a close can be left with its file in the wrong directory, which `zban check` reports as misplaced.

Mara syncs the directory after each rename: `sync_directory` in `crates/mara/src/write.rs` of https://github.com/convesoft/mara. Found on 2026-11-30 while comparing the two write paths. The behaviour is the same in 0.1.0.

Do this after zb-kjnq43, which changes the same file.

## Tasks

- [ ] Sync the directory after each rename, link or removal that a write makes in `.zban/` or `.zban/archive/`; a move between the two syncs both
- [ ] Go on where the file system cannot sync a directory, as `ADR-WRITE-LOCK` does where it has no advisory locks, and fail with `io` on any other error. Decide what a failure after the rename reports, since the change is then already in place
- [ ] State the guarantee in the design item that describes the write steps (`DES-ISSUE-FILE`, "Placement", or `DES-PROJECT-LAYOUT`), not in a requirement
- [ ] Add a test only if one can show the sync without fault injection; otherwise say in the summary that the change was checked by reading

## Done when

- [ ] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `zban check` reports no errors
