---
title: Stop the guide snapshot tests racing in snapshot-update mode
status: done
type: task
priority: low
parent: zb-ybvth5
created_at: 2026-11-22T14:29:23Z
closed_at: 2026-11-30T17:09:01Z
---

Found by the architecture audit after milestone zb-v90b0k, at e1c9354. A worker hit it once during the milestone.

With `ZBAN_UPDATE_SNAPSHOTS=1 cargo test`, `prime_prints_the_guide_inside_a_project` rewrites `tests/snapshots/prime.md` with a plain `fs::write` (it repeats `assert_snapshot` inline, `tests/prime.rs` about lines 238–257), and `mcp_server_sends_the_guide_inside_a_project` rewrites `tests/snapshots/mcp.md`. In the same run, `this_repository_loads_the_guide` (`tests/prime.rs`, about line 654) and `prime_and_the_mcp_instructions_carry_no_handoff_notes` (`tests/handoff.rs`, about lines 384–401) read those files from disk, so they can see a stale or half-written snapshot. It only happens in snapshot-update mode.

Suggested fix from the audit: let only one test touch each snapshot file. `prime_prints_the_guide_inside_a_project` calls `assert_snapshot`; the two readers compare against the rendered guide (`zban::guide::render`) or against the output before and after, not against the files.

## Tasks

- [x] Make each snapshot file read and written by one test only
- [x] Check that `ZBAN_UPDATE_SNAPSHOTS=1 cargo test` passes when the guide text changes

## Done when

- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

Each guide snapshot is now read and written by one test only. `prime_prints_the_guide_inside_a_project` uses `assert_snapshot` instead of an inline copy of it. `this_repository_loads_the_guide` compares this repository's `zban prime` output with a new project's, and `prime_and_the_mcp_instructions_carry_no_handoff_notes` compares `zban prime` and the MCP instructions before and after adding a note (and checks the marker is absent), so neither reads `tests/snapshots/`.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass); `pnpm mara project fix`, `pnpm mara schema validate`, `pnpm mara project validate` (0 errors); `zban check` (no errors). With a temporary one-word change to `src/guide.md`, `ZBAN_UPDATE_SNAPSHOTS=1 cargo test` passed and rewrote both snapshots; the text and snapshots were then restored and `git status` showed no leftover change.

## Decisions made

- The handoff test compares against the same project's output before the note rather than against `zban::guide::render`, so it checks both `prime` and the MCP instructions through the real binary without needing render's inputs.
