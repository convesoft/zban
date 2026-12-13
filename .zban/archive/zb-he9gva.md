---
title: Name the same cycle or descendant in a relation error on every run
status: done
type: bug
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:15:29Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. A bug that ordinary use reaches: an update that closes two cycles of equal length, or reparents an issue with two affected descendants.

`Graph::cycles` (`src/relations.rs`, about lines 600–608) builds its graph in listing order so that the cycle a message names is stable. `Graph::check_cycles` (about lines 369–393) and `Graph::check_blocked_by_ancestor` (about lines 418–458) iterate `self.readable()` instead, which is a hash map with a random order per process. The error then names a different cycle or descendant from run to run, and the command line and the MCP server can disagree (`REQ-SURFACE-PARITY`, `REQ-RELATIONS`).

## Tasks

- [x] Build the graph of `check_cycles` and the child map of `check_blocked_by_ancestor` in listing order
- [x] Add a test with two equal candidates that fails if the order is not fixed

## Done when

- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

Graph::check now sorts readable issues once per update. The cycle graph and child lists use that order. Siblings follow listing order, and each issue keeps its stored blocker order. Creation still checks the new issue without sorting the project. This fixes REQ-RELATIONS and REQ-SURFACE-PARITY in the shared core.

On 9d4e139, 32 identical CLI updates named one child 17 times and the other 15 times. After the fix, all 32 named the higher-priority child. The equal-length cycle stayed the same in both runs. The new test compares each CLI error with 32 MCP responses. It failed on the original descendant mismatch and passed after the fix.

Passed locally with `cargo test --test relation_errors`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (212 passed), `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate` and `zban check`. The pull request's CI will run the regression with the full suite.
