---
title: Promise that an update keeps the permissions of an issue file
status: done
type: task
priority: low
discovered_from: zb-ma79nk
created_at: 2026-12-25T15:16:41Z
closed_at: 2026-12-27T11:24:12Z
---

`zban update` keeps the permissions of the file that it replaces, and a test in Blood fails without it. No Mara item promises it, so a later change could drop it on purpose without anyone noticing.

The other half of this issue is done: the content is synced before the file gets its name, and a test fails without that.

## Done when

- [x] REQ-PRESERVE-CONTENT promises that a replaced file keeps its permissions, and the existing test has the marker `@mara verifies REQ-PRESERVE-CONTENT`.
- [x] A test fails when the content is not synced before the rename.

## Notes

- Checked on 2026-12-27: `node reference/guards.mjs 'the permissions of the file stay|the content is synced'` reports both as caught.
- Touches `docs/issues.mara.md` and `src/files_tests.blood` only.

## Summary of Changes

`REQ-PRESERVE-CONTENT` now promises that a replacement keeps the read, write and execute permissions of the old file, as far as the system lets zban read and set them. The test "a real update takes real locks and keeps the file's permissions" in `src/files_tests.blood` has the marker `@mara verifies REQ-PRESERVE-CONTENT`. No behaviour changed.

The wording leaves out what the code or the test does not show:

- Owner, group, access control lists and the special mode bits: the test compares only the read, write and execute bits.
- An unconditional promise: `write_synced` ignores a failure to set the permissions, and `mode_of` one to read them.
- A promise that the update succeeds after such a failure. The code does this, but no test covers it, so a first draft that said so was dropped.

Checks: `dev verify guards 'the permissions of the file stay|the content is synced'` (both caught), Mara's `project fix`, `schema validate` and `project validate` (0 errors), and `dev checks` (all four passed).
