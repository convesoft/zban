---
title: Promise that an update keeps the permissions of an issue file
status: todo
type: task
priority: low
discovered_from: zb-ma79nk
created_at: 2026-12-25T15:16:41Z
---

`zban update` keeps the permissions of the file that it replaces, and a test in Blood fails without it. No Mara item promises it, so a later change could drop it on purpose without anyone noticing.

The other half of this issue is done: the content is synced before the file gets its name, and a test fails without that.

## Done when

- [ ] REQ-PRESERVE-CONTENT promises that a replaced file keeps its permissions, and the existing test has the marker `@mara verifies REQ-PRESERVE-CONTENT`.
- [x] A test fails when the content is not synced before the rename.

## Notes

- Checked on 2026-12-27: `node reference/guards.mjs 'the permissions of the file stay|the content is synced'` reports both as caught.
- Touches `docs/issues.mara.md` and `src/files_tests.blood` only.
