---
title: Do not treat an unreadable name as free when placing an issue file
status: done
type: bug
discovered_from: zb-cz3s5t
created_at: 2026-12-26T21:44:52Z
closed_at: 2026-12-26T21:59:43Z
---

## Problem

`Project::add_file` in `src/store.rs` decides whether a name is taken with `fs::symlink_metadata(path).is_ok()`. `Project::destination` does the same before it moves a file into or out of the archive. Any error counts as "free", not only `NotFound`, and the rename that follows then replaces an existing issue file (`REQ-NO-LOST-UPDATES`).

- **Moving** a file, by closing or reopening an issue: on any file system.
- **Creating** one: only where the file system has no hard links (`ADR-CREATE-WITHOUT-HARD-LINKS`).

Both need a metadata error such as `EIO` on a name that is taken, so it is rare. Reviews of the Blood port reproduced both there by injecting `EIO`. In Rust it follows from the code and is not reproduced yet. `is_taken` in `port/files.blood` copies the behaviour.

## Tasks

- [x] Add a test that injects a metadata error other than `NotFound` on a taken name and expects an `io` error and the old file unchanged
- [x] In `port/files.blood`, treat only `NotFound` as free, and report any other error as `io`, when creating and when moving a file

## Done when

- [x] The test fails with the old check and passes with the new one

## Summary of Changes

Fixed in the Blood port only. The user decided not to spend time on Rust fixes, so the Rust version keeps this bug until the port replaces it.

`is_taken` in `port/files.blood` now fails with `io` when a name cannot be checked. The test "a taken name that cannot be checked is never replaced" covers an update, a move, a create and the rename without hard links. With the old check it fails, because the update replaces the archived file.

Checks: `blood test` 90 of 90, `verify:cli` 75 of 75 update cases on Linux x64.
