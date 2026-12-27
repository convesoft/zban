---
title: Test failed locks and failed directory syncs of create and delete
status: done
type: task
priority: low
discovered_from: zb-yfsv2w
created_at: 2026-12-25T16:28:53Z
closed_at: 2026-12-27T11:12:29Z
---

Two faults in the error handling of `src/store.rs` leave all tests green.

- `with_lock` ignores a lock error other than unsupported when the `!` before `unsupported(&error)` is deleted. The write then goes on without the lock that ADR-WRITE-LOCK describes.
- `sync_after` returning `Ok(())` hides a failed directory sync after `create` or `delete`, so the caller does not learn that a power loss could undo the change.

## Done when

- [x] A test simulates one lock error other than unsupported, and fails when `with_lock` ignores it.
- [x] A test simulates one failed directory sync after `create` and one after `delete`, and fails when `sync_after` returns `Ok(())`.
- [x] Each fault, applied in a scratch copy, fails its test.

## Summary of Changes

The Blood version has these tests in `src/files_tests.blood`, so nothing was left to write. `src/store.rs` is gone.

Checked on 2026-12-27 with `node reference/guards.mjs`, which breaks one guard at a time in a scratch copy and requires a failing test. It caught each of these faults:

- lock: an error other than a missing feature stops the write
- create: the directories are synced
- delete: the directory is synced
- sync: an error other than a missing feature is reported
