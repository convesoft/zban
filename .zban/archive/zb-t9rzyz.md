---
title: Remove repeated work from update, guide and the encoding of a written issue
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:00:49Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Structural debt: nothing is wrong, the work is repeated. Wave: behavior.

- `update` (`src/operations.rs`, about lines 431–454) builds an identical graph again when the request changes nothing.
- `guide` (`src/operations.rs`, about lines 479–491) calls `Project::discover`, which reads and parses `config.toml`, and discards the result; `Project::find_root` finds the project without it.
- `encode` (`src/store.rs`, about lines 646–655) parses the text to check the round trip, and `create_linking` and `replace_all` parse the same bytes again.
- `write_config` (`src/store.rs`, about lines 115–124) calls `self.dir()` three times.

Relevant items: `DES-SHARED-CORE`, `GOAL-SMALL-TOOL`.

## Tasks

- [ ] Return the view from the loaded graph when an update writes nothing
- [ ] Use `find_root` in `guide`, parse a written issue once, and bind the directory once in `write_config`

## Done when

- [ ] Output is unchanged (the existing tests pass without edits to their expectations)
- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `zban check` reports no errors

## Reasons for Cancelling

These unrelated optimizations have no measured impact. Revisit the affected operation if repeated work becomes a problem.
