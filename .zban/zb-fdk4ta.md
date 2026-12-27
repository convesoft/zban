---
title: Move the tests of commands, lists and handoff notes to Blood
status: todo
type: task
parent: zb-exzx6g
blocked_by:
  - zb-pyqad2
created_at: 2026-12-27T11:12:29Z
---

Move these files of `tests/suite/` to Blood with the helpers of zb-pyqad2: `cli.rs`, `cli_errors.rs`, `cli_list.rs`, `tags.rs` and `handoff.rs`. That is 38 tests.

Follow the rules in zb-exzx6g. The other two groups can run at the same time. Add a helper that only this group needs next to its tests, and change shared helpers only if you must.

## Done when

- [ ] Each test has a Blood counterpart with the same assertions and markers, or a recorded reason to drop it.
- [ ] Deliberate faults fail the Rust test and its counterpart, at least one for each file. They are listed here.
- [ ] The moved Rust files are gone, and `dev checks` passes.
