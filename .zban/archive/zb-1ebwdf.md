---
title: Use the shared helpers of tests/common in the test files that still have their own
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
blocked_by:
  - zb-qd0jhm
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:00:49Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Test debt. Wave: behavior, after zb-qd0jhm.

After zb-apwgpv, some test files still define local wrappers that repeat `tests/common/mod.rs` (`run`, `succeed`, `cli`, `refused`, `find`, `snapshot`), and some skip the checks of `error_of`: `tests/two_file_update.rs`, `tests/remove_related.rs`, `tests/request_faults.rs`, `tests/tags.rs`, `tests/handoff.rs`, `tests/simultaneous_changes.rs`, `tests/lifecycle.rs` and `tests/relations.rs`. zb-apwgpv left those that do something different; check each. The module comment of `tests/common/mcp.rs` names only `tests/mcp.rs`, and `tests/mcp_errors.rs` uses the fixture too.

## Tasks

- [ ] Replace the wrappers that only repeat a shared helper, and correct the module comment

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, with the same test names as before
- [ ] `zban check` reports no errors

## Reasons for Cancelling

Remove redundant wrappers when a test needs work. A separate sweep would touch unrelated tests without changing coverage.
