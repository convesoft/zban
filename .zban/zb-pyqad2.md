---
title: Run zban from tests in Blood
status: todo
type: task
parent: zb-exzx6g
created_at: 2026-12-27T11:12:29Z
---

Build what the tests in Blood need to run zban from outside, and prove it on one file of each kind.

## Tasks

- [ ] Change ADR-PURE-CORE: the outside tests are Blood. Record the lost independence and how zb-exzx6g limits it.
- [ ] Decide where the tests live. `dev verify guards` runs `blood test` for each of 47 guards in a copy of `src/` alone, so tests that start the program must not be part of that run.
- [ ] Port the helpers of `tests/suite/common/`: disposable projects, starting zban with input and a deadline, the write pause, comparing files, and an MCP client. The `ZBAN_BIN` variable keeps its meaning.
- [ ] Move `ids.rs` (2 tests), `write_pause.rs` (4) and `mcp_errors.rs` (6).
- [ ] `scripts/test.sh`, `scripts/verify-contracts.mjs` and `dev test NAME` run the Blood and the remaining Rust tests, so that later groups only add files.
- [ ] AGENTS.md says how to add and run such a test.

## Notes

- `std.sys.Process.run` waits for a program and `std.sys.spawn_io` does not. Not tried: whether tests can use them with only test capabilities, so that zban itself still cannot start a program (REQ-NO-GIT).
- If Blood cannot do one of these without a workaround, stop and tell the user before moving more tests.
- `scripts/` is a sensitive path, so the review is `thermo-nuclear-review`.
