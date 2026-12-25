---
title: Test that replacing an issue keeps its permissions and syncs its contents
status: draft
type: task
priority: low
discovered_from: zb-ma79nk
created_at: 2026-12-25T15:16:41Z
---

Disabling either step in `src/store.rs` leaves all tests green.

- `replace_and_place` copies the permissions of the old file. No Mara item promises this.
- `Staged::write` syncs the file before the rename. Without it, a power loss could leave an empty or partial file, which REQ-PRESERVE-CONTENT rules out for an interrupted write. A test that kills the process cannot show this.

## Done when

- [ ] Decide whether kept permissions are a promise. If so, add it to a requirement with a test.
- [ ] Find a practical check for the content sync, such as a fault at the write boundary, or record the gap as a RISK with the maintainer's decision.
