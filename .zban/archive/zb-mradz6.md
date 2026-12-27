---
title: Skip the parent chain of issues without blockers
status: done
type: task
priority: low
created_at: 2026-12-27T17:44:50Z
closed_at: 2026-12-27T17:51:57Z
---

**Goal:** `zban check` and `zban update --parent` no longer walk the parent chain of an issue without blockers (`REQ-CHECK`, `REQ-RELATIONS`).

`Graph.problems` in `src/check.blood` and `refuse_ancestor` in `src/relations.blood` build the whole chain of every issue and then only compare it with `blocked_by`. With an empty `blocked_by` the result is unused, and the total cost grows with the square of the depth. This matters only for very deep parent chains, which real projects are unlikely to have.

- [x] Measure both commands before the change, on deep chains and on the normal benchmark projects
- [x] Skip the walk when `blocked_by` is empty
- [x] Decide by measurement whether `Graph.check_new` needs the same

**Done when:**

- [x] The output, errors and files of the old and new program are identical on the measured projects and on projects with cycles, blockers on an ancestor, unknown parents and a self parent
- [x] `check` and `update --parent` are faster on deep chains, and no slower on normal projects and on a chain in which every issue has a blocker
- [x] A test covers a blocker that is an ancestor for `check` and for `update --parent`
- [x] `dev checks` passes


## Summary of Changes

- `Graph.problems` (`src/check.blood`) and `refuse_ancestor` (`src/relations.blood`) no longer build the parent chain of an issue whose `blocked_by` is empty. They only looked blockers up in it.
- Measured on an i5-7300HQ with release musl builds, medians of 10 alternating runs a side, old to new. One chain of 500, 1,000, 2,000 and 4,000 issues: `check` 29 to 9, 86 to 15, 358 to 30 and 1,595 to 57 ms. `update --parent` on its root: 46 to 10, 149 to 17, 685 to 30 and 2,946 to 55 ms.
- 5,000 issues in chains of 3, 10, 30 and 100: `check` 66 to 66, 65 to 63, 70 to 63 and 87 to 64 ms. `update --parent` there, the normal projects of 1,000 and 10,000 issues, and chains in which every issue has a blocker show no measurable difference.
- In a profile at 4,000 deep, `chain_above` took 91% of both commands before. Now loading the files is the largest part, about 56%.
- The old and new program gave identical output, errors and files on 150 generated projects with 900 updates. These had cycles, blockers on an ancestor, unknown parents, self parents, unreadable files and duplicated IDs. `check --json` was also identical on five larger projects.
- No new test. `tests/check_tests.blood` (case `cycle`, C under D) covers a blocker on an ancestor for `check`. `src/relations_tests.blood`, `src/update_tests.blood` and `tests/relation_errors_tests.blood` cover it for `update --parent`.
- Rejected: the same in `Graph.check_new`. It walks one chain per command, at most about 0.8 ms of 55 ms at 4,000 deep, calculated from the times above.
- Rejected: a cache of chains, which would also help issues with blockers but adds state for a shape that real projects are unlikely to have.
- Not changed: `list` still grows with the square of the depth, because `Graph.not_ready` needs the ancestors for its reasons.
- Checks run: `dev checks`, all passing.
