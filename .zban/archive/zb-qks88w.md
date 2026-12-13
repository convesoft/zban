---
title: Test removal of a self-link through MCP
status: done
type: task
priority: low
discovered_from: zb-q9hg97
created_at: 2026-11-30T18:25:11Z
closed_at: 2026-12-13T17:14:15Z
---

Pull request #82 fixed the double write in zb-28k32g. `tests/two_file_update.rs` covers the CLI. Check the same recovery through MCP (`REQ-DAMAGED-DATA`, `REQ-SURFACE-PARITY`).

- [x] Hand-edit an issue so its `related` list contains its own ID. Remove that link with `update_issue`, both alone and with another edit.
- [x] Verify that each call succeeds, the self-link disappears and the other edit persists.
- [x] Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `zban check`.

## Summary of Changes

Added a regression test in `tests/remove_related.rs` for REQ-DAMAGED-DATA and REQ-SURFACE-PARITY. Each case starts with a hand-written self-link and calls `update_issue` through the real MCP server. Both calls succeed and return an empty `related` list.

After the server exits, a fresh `zban show` checks the saved links and the exact body. This catches a successful update that loses the append. Removal alone preserves the original notes. The combined update adds the repair note once.

Local checks passed. Ran `cargo test --test remove_related`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate` and `zban check`. Pull request CI covers Linux, macOS and the minimum Rust version.
