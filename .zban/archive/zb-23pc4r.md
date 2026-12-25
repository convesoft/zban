---
title: Upgrade to the lean Mara template of 0.4.1-rc.3
status: done
type: task
created_at: 2026-12-25T14:44:43Z
closed_at: 2026-12-25T14:45:36Z
---

zban's `.mara/` files match the lean template of Mara 0.4.0. Mara 0.4.1-rc.3 adds change impact views, test results and revision comparison.

## Done when

- [x] Pin `@convesoft/mara` 0.4.1-rc.3 and take over its lean rules and config entries, keeping zban's `[code]` section.
- [x] Schema and project validation pass, and every new view, query and gate runs.
- [x] Cargo formatting, Clippy and tests pass.

## Summary of Changes

Upgraded `@convesoft/mara` from 0.4.0 to 0.4.1-rc.3 and took over its lean template: new `changes.dl` and `results.dl`, an updated `grounding.dl`, and their queries, views and gate in `config.toml`. The schema and `invariants.dl` did not change. `mara code add rust` pinned the test query. The `[code]` globs are unchanged.

`pnpm mara --no-daemon` project fix, schema validate and project validate passed with zero errors. Ran the new views and queries, and the `tests-passed` gate for REQ-READY on a nextest report of 228 passing tests. A snapshot comparison was complete without losses. cargo fmt --all -- --check, cargo clippy --all-targets -- -D warnings and cargo test passed.
