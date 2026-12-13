---
title: Avoid redundant relation checks on create and update
status: done
type: task
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: zb-mpddza
created_at: 2026-11-30T17:12:00Z
closed_at: 2026-12-13T18:51:31Z
---

Keep validation order and error codes consistent across the CLI and MCP (`REQ-RELATIONS`, `REQ-SURFACE-PARITY`, `REQ-CLOSE-CHECKLIST`).

- [x] Check new relations once. Both `operations::create` and `Project::create_linking` call `Graph::check`. Preserve validation for other callers and report relation errors before `unchecked_items` (zb-mpddza).
- [x] Skip the cycle and ancestor walks when an update leaves the parent unchanged and adds no blocker (zb-4npxjd). Keep all other relation checks.

## Done when

- [x] Existing tests, including `tests/request_faults.rs`, pass without changes to expected output.
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `zban check` pass.

## Summary of Changes

CLI and MCP creation check relations once before the closing rules. Direct store callers still check relations after encoding. Both paths use the same file writer. Moving the closing rules into that writer would change what direct callers can store.

Updates validate new references first. With a known previous issue, the same parent and no new blocker, they skip sorting, cycle detection and ancestor checks. A new test covers an existing cycle with and without a previous issue. REQ-RELATIONS, REQ-DAMAGED-DATA, REQ-SURFACE-PARITY and REQ-CLOSE-CHECKLIST remain unchanged.

GDB traced two calls to Graph::check on create before the change and one afterward. A title edit and a blocker removal with a related link skipped Graph::issues and the ancestor checks. Adding a blocker or changing the parent still ran them.

cargo fmt --all -- --check, cargo clippy --all-targets -- -D warnings, cargo test (223 passed), zban check, pnpm mara --no-daemon schema validate and pnpm mara --no-daemon project validate passed. Existing expectations stayed unchanged, including tests/request_faults.rs and the directory sync tests from #95. Pull request CI covers formatting, Clippy, the locked test suite and Mara validation.
