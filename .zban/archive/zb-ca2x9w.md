---
title: Test a list item with a tab after its dash
status: done
type: task
priority: low
created_at: 2026-12-28T08:53:31Z
closed_at: 2026-12-28T08:54:02Z
---

A list in a header may stand in the first column with a tab after the dash, such as `-⇥x`. `blocks_of` in `src/header.blood` handles it, but no test in `src/` fails without that handling.

## Done when

- [x] A test reads such a list, and fails when `blocks_of` no longer handles the tab
- [x] `dev checks` passes
- [x] CI is green on the pull request

## Summary of Changes

- `src/header_tests.blood` reads a list with a tab after each dash, and the key after it.
- Checks: without the tab handling in `blocks_of`, only this test fails. `dev checks` passed. CI on the pull request covers the last item.

Ruled out: a check with generated headers. A trial with 39,326 of them found no bug, and it missed this fault too.
