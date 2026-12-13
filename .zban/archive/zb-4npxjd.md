---
title: Skip the cycle and ancestor checks when an update adds no parent or blocked_by edge
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:01:31Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Structural debt: nothing is wrong, the work is repeated. Wave: behavior.

Every update calls `Graph::check` (`src/relations.rs`, about lines 354–459). `check_cycles` builds a graph of the whole project before it looks whether the update added an edge, and `check_blocked_by_ancestor` walks the ancestor chains even when the parent is unchanged and no `blocked_by` edge was added. Relevant items: `DES-RELATIONS`, `GOAL-SMALL-TOOL`.

## Tasks

- [ ] Return early from both checks when the update adds no such edge and does not change the parent

## Done when

- [ ] Output is unchanged (the existing tests pass without edits to their expectations)
- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `zban check` reports no errors

## Reasons for Cancelling

Merged into zb-mktsvr so creation and update share one review of relation validation and error order.
