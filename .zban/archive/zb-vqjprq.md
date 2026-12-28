---
title: Run every test once in dev checks
status: done
type: task
discovered_from: zb-cey1jh
created_at: 2026-12-28T08:32:54Z
closed_at: 2026-12-28T08:34:14Z
---

`dev checks` runs every test twice: in `test`, and again in `verify contracts`, which fails when a test failed or did not run. Since zb-cey1jh, `dev verify contracts` alone does so too, because it needs `test`.

## Tasks

- [x] Take `test` out of `checks`, and let `verify contracts` need `check` instead of `test`
- [x] Update `AGENTS.md`

## Done when

- [x] `dev checks` passes several times in a row, also from a clean build, with 298 test results
- [x] `dev checks` fails when a test in `src/` or in `tests/` fails
- [x] `check`, `test` and `verify contracts` still cannot overlap in one call
- [x] CI is green on the pull request

## Summary of Changes

- `checks` no longer names `test`, and `verify contracts` needs `check` instead of `test`. So each call runs every test once.
- No task needs both `test` and `verify contracts`, and both need `check`, so the three cannot overlap in one call.
- Checks: `dev checks` passed once from a clean build and three times after it, with 298 test results (171 and 127). In scratch clones, it failed and named the test for a failing test in `src/` and for one in `tests/`. CI on the pull request covers the last item.

Ruled out: letting `test` save its results and `verify contracts` only judge them. Both scripts would change, and Mara could judge old results.
