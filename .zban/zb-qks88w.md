---
title: Test removal of a self-link through MCP
status: todo
type: task
priority: low
discovered_from: zb-q9hg97
created_at: 2026-11-30T18:25:11Z
---

Pull request #82 fixed the double write in zb-28k32g. `tests/two_file_update.rs` covers the CLI. Check the same recovery through MCP (`REQ-DAMAGED-DATA`, `REQ-SURFACE-PARITY`).

- [ ] Hand-edit an issue so its `related` list contains its own ID. Remove that link with `update_issue`, both alone and with another edit.
- [ ] Verify that each call succeeds, the self-link disappears and the other edit persists.
- [ ] Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `zban check`.
