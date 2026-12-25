---
title: Test loops of three issues, existing ancestor blockers and handoff ages
status: done
type: task
created_at: 2026-12-25T16:18:50Z
closed_at: 2026-12-25T16:29:07Z
---

A fault-injection run on `src/` left three kinds of breakage undetected by all 229 tests. Make the tests notice them, without changing behaviour.

- `Graph::cycles` in `src/relations.rs` skipping loops of three or more issues, so that `zban check` misses them.
- `check_blocked_by_ancestor` in `src/relations.rs` refusing unrelated changes to an issue that is already blocked by its own ancestor, for example after a merge.
- `age` in `src/cli/human.rs` computing a wrong handoff age, and `detail` in the same file printing `child_counts` for an issue without children or a wrong line end after the body.

Mara items: REQ-CHECK, REQ-RELATIONS, REQ-HANDOFF.

## Done when

- [x] `zban check` is tested to report a loop of three issues with `cycle`.
- [x] Unrelated changes to an issue blocked by its ancestor, and to its ancestors, are tested to succeed, and a new blocker on an ancestor to fail with `cycle`.
- [x] The handoff age is tested for "just now", minutes, hours and days, singular and plural.
- [x] `show` is tested to leave out `child_counts` without children and to end each body with one line end.
- [x] Each fault, applied in a scratch copy, fails a named test, and the unmodified code passes.

## Summary of Changes

Added two tests and extended two. No behaviour changed.

| Fault | Test that fails |
| --- | --- |
| `Graph::cycles`: `component.len() < 2` changed to `> 2` | `each_broken_project_reports_its_code_severity_and_path` in `tests/check.rs` (extended) |
| `check_blocked_by_ancestor`: arm `(Some(then), Some(before))` deleted | `existing_blockers_on_ancestors_do_not_block_unrelated_changes` in `tests/relations.rs` (new) |
| `age`: each of the three bounded match arms deleted, each `/` changed to `%` and to `*`, `count == 1` changed to `!=` | `age_counts_whole_units` in `src/cli/human.rs` (new) |
| `detail`: `child_counts.total > 0` changed to `>= 0` | `human_output_is_text` in `tests/cli.rs` (extended) |
| `detail`: `!` deleted before `text.ends_with('\n')` | `human_output_is_text` in `tests/cli.rs` (extended) |

Each of the 14 faults was applied alone in a scratch copy and run against the binary's unit tests, `tests/check.rs`, `tests/cli.rs` and `tests/relations.rs`. The unmodified copies passed.

`cargo test --locked` (231 tests), `pnpm run check` and `pnpm run check:assumptions` passed.

No Mara item promises the human layout of `show`, so `human_output_is_text` stays without a marker.

Ruled out: testing the age through the binary, because starting a process adds a delay between taking the time and computing its age; and a test for `<` changed to `<=` in the `other < id` filter of `Graph::problems`, because the result looks equivalent. Failed locks and directory syncs are in zb-zfgvyj, workflow linting and dependency scans in zb-m318kj.
