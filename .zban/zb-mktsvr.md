---
title: Check the relations of a new issue once
status: todo
type: task
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: zb-mpddza
created_at: 2026-11-30T17:12:00Z
---

Since zb-mpddza, `operations::create` checks the new issue's relations with `Graph::check` before the closing rule, so that `DES-CLI`'s order holds (relations before `unchecked_items`). `Project::create_among` in `src/store.rs` checks them again before writing. The second check finds nothing new and costs one walk of the new issue's relations. `src/store.rs` was off-limits during zb-mpddza.

- [ ] Check the relations once: either let `create_among` skip the check for callers that already ran it, or move the closing rule for a new issue into the store after its check, keeping `DES-CLI`'s order
- [ ] Keep `tests/request_faults.rs` passing

Relevant items: `DES-CLI`, `DES-SHARED-CORE`.

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `zban check` reports no errors
