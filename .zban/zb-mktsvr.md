---
title: Avoid redundant relation checks on create and update
status: draft
type: task
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: zb-mpddza
created_at: 2026-11-30T17:12:00Z
---

Keep validation order and error codes consistent across the CLI and MCP (`REQ-RELATIONS`, `REQ-SURFACE-PARITY`, `REQ-CLOSE-CHECKLIST`).

- [ ] Check new relations once. Both `operations::create` and `Project::create_linking` call `Graph::check`. Preserve validation for other callers and report relation errors before `unchecked_items` (zb-mpddza).
- [ ] Skip the cycle and ancestor walks when an update leaves the parent unchanged and adds no blocker (zb-4npxjd). Keep all other relation checks.

## Done when

- [ ] Existing tests, including `tests/request_faults.rs`, pass without changes to expected output.
- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `zban check` pass.
