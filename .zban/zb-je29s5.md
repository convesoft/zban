---
title: Move the tests of writes, relations and files to Blood
status: todo
type: task
parent: zb-exzx6g
blocked_by:
  - zb-pyqad2
created_at: 2026-12-27T11:12:29Z
---

Move these files of `tests/suite/` to Blood with the helpers of zb-pyqad2: `lifecycle_cli.rs`, `issue_files.rs`, `remove_related.rs`, `relation_errors.rs`, `self_reference.rs`, `simultaneous_changes.rs`, `two_file_update.rs`, `project_layout.rs` and `no_git.rs`. That is 31 tests.

Follow the rules in zb-exzx6g. The other two groups can run at the same time. Add a helper that only this group needs next to its tests, and change shared helpers only if you must.

## Done when

- [ ] Each test has a Blood counterpart with the same assertions and markers, or a recorded reason to drop it.
- [ ] Deliberate faults fail the Rust test and its counterpart, at least one for each file. They are listed here.
- [ ] The moved Rust files are gone, and `dev checks` passes.
