---
title: Remove repeated whole-project work from show, list and Graph::new
status: done
type: task
priority: low
parent: zb-ybvth5
blocked_by:
  - zb-93yy22
created_at: 2026-11-22T14:29:23Z
closed_at: 2026-12-01T11:05:32Z
---

Found by the architecture audit after milestone zb-v90b0k, at e1c9354. Structural debt: nothing is wrong today, the work is repeated.

- `Graph::reverse` (`src/relations.rs`, about lines 248–266) calls `self.issues()`, which copies and sorts every readable issue, to find the few that refer to one ID. `show` calls it once per requested ID (`src/operations.rs`, about lines 308–315 and 463–477). Iterating `self.readable()` and sorting only the four small result lists gives the same order.
- `Graph::new` (`src/relations.rs`, about lines 115–128) collects `graph.readable()` into a temporary vector to build `child_counts`; building the map from `entries.values()` before constructing the graph avoids it.
- `Project::findings` (`src/check.rs`, about lines 89–119) builds its own `by_id` map to find duplicate IDs and then builds a `Graph`, which already marks them as ambiguous, as `operations::warnings` uses (`src/operations.rs`, about lines 505–513).
- `list` (`src/operations.rs`, about lines 263–290) lowercases every title and body for `--search` before the cheap filters run, and builds the full view, with its two Markdown scans, of every open issue before `--ready` drops the ones that are not ready.

None of this changes output. Relevant items: `DES-SHARED-CORE`, `GOAL-SMALL-TOOL`.

## Tasks

- [x] Make `Graph::reverse` sort only its results
- [x] Build `child_counts` without the temporary vector, and drop `by_id` from `Project::findings`
- [x] Run the cheap filters of `list` before the search, and check readiness before building the view

## Done when

- [x] Output of `list`, `show` and `check` is unchanged (the existing tests pass without edits to their expectations)
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

- `Graph::reverse` (`src/relations.rs`) walks the readable issues once and sorts only its four result lists by listing order, instead of copying and sorting every readable issue through `Graph::issues`. Listing order ends with the ID, which is unique among readable issues, so the order is the same.
- `Graph::new` builds `child_counts` from the entries before constructing the graph, without the temporary vector; a self-parented issue is still kept out of its own counts. A small `Entry::readable` helper serves this and `Graph::readable`.
- `Project::findings` (`src/check.rs`) builds one `Graph` and takes duplicate IDs from its ambiguous entries, as `operations::warnings` does, instead of its own `by_id` map. Duplicate findings are still pushed after the per-file findings, so the order before the stable sort is unchanged.
- `list` (`src/operations.rs`) runs the search, which lowercases title and body, after the cheap filters, and computes readiness before building the view, so `--ready` no longer builds views (checklist and handoff scans) of issues it drops. The reasons computed for the filter are reused for the view (`IssueView::with_reasons`), so readiness is computed once per issue.
- `show` and `warnings` needed no change beyond what `Graph::reverse` gives `show`.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass with no test expectations edited; `zban check` reports no problems; `pnpm mara project fix`, `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors. On this repository's backlog, the JSON output of `list`, `list --all`, `list --ready`, `list --all --search READINESS`, `show` of all 85 issues and `check` is byte-identical between the installed zban 1.0.0-rc.1 and this branch.

## Decisions made

None: a pure refactor with no change to output or to any Mara item.
