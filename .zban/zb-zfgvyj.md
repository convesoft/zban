---
title: Test failed locks and failed directory syncs of create and delete
status: draft
type: task
priority: low
discovered_from: zb-yfsv2w
created_at: 2026-12-25T16:28:53Z
---

Two faults in the error handling of `src/store.rs` leave all tests green.

- `with_lock` ignores a lock error other than unsupported when the `!` before `unsupported(&error)` is deleted. The write then goes on without the lock that ADR-WRITE-LOCK describes.
- `sync_after` returning `Ok(())` hides a failed directory sync after `create` or `delete`, so the caller does not learn that a power loss could undo the change.

## Done when

- [ ] A test simulates one lock error other than unsupported, and fails when `with_lock` ignores it.
- [ ] A test simulates one failed directory sync after `create` and one after `delete`, and fails when `sync_after` returns `Ok(())`.
- [ ] Each fault, applied in a scratch copy, fails its test.
