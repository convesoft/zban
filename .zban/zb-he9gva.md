---
title: Name the same cycle or descendant in a relation error on every run
status: in-progress
type: bug
created_at: 2026-12-01T12:03:37Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. A bug that ordinary use reaches: an update that closes two cycles of equal length, or reparents an issue with two affected descendants.

`Graph::cycles` (`src/relations.rs`, about lines 600–608) builds its graph in listing order so that the cycle a message names is stable. `Graph::check_cycles` (about lines 369–393) and `Graph::check_blocked_by_ancestor` (about lines 418–458) iterate `self.readable()` instead, which is a hash map with a random order per process. The error then names a different cycle or descendant from run to run, and the command line and the MCP server can disagree (`REQ-SURFACE-PARITY`, `REQ-RELATIONS`).

## Tasks

- [ ] Build the graph of `check_cycles` and the child map of `check_blocked_by_ancestor` in listing order
- [x] Add a test with two equal candidates that fails if the order is not fixed

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `zban check` reports no errors
