---
title: Treat only a level 2 Handoff heading as the handoff section
status: done
type: bug
priority: high
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T17:14:31Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. A bug that ordinary use reaches: an issue body with a top-level `# Handoff` heading.

`handoff::sections` (`src/handoff.rs`, about lines 115–143) lets a level 1 or level 2 heading end a section, and then opens a handoff section for any such heading whose text names a handoff, without looking at the level. `REQ-HANDOFF` defines the section as a level 2 heading only. So a body with `# Handoff` is reported as a handoff by `show` and `list`, is replaced by `update --handoff` and removed by `update --no-handoff`, and makes a real `## Handoff` in the same body fail with `invalid_handoff`. The function also parses each heading line twice.

## Tasks

- [x] Parse each heading once; close an open section at level 1 or 2, and open a handoff section only at level 2
- [x] Cover `# Handoff` alone and next to `## Handoff`, through the real binary and check that updating or clearing the note preserves the top-level section

## Done when

- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [x] `zban check` reports no errors

## Summary of Changes

The section parser now reads each heading once. Levels 1 and 2 end a note. Only level 2 can start one. REQ-HANDOFF and ADR-HANDOFF-ON-ISSUE already specify this behavior, so the contract stays unchanged.

Both real CLI tests failed before the fix and passed afterward with `cargo test --test handoff top_level`. The tests check what `show` and `list` report and compare the issue file after writing, replacing and clearing a note.

`cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` passed locally. All 213 tests passed. `pnpm mara --no-daemon schema validate` and `pnpm mara --no-daemon project validate` reported zero errors and warnings. `zban check` found no problems.

PR CI covers formatting, Clippy, Mara validation and tests on Linux, macOS and the minimum Rust version.
