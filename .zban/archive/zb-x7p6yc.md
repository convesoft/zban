---
title: Remove duplicated logic and comments from src/
status: done
type: task
created_at: 2026-12-28T08:15:11Z
closed_at: 2026-12-28T08:21:26Z
---

The slop audit of 2026-12-27 found helpers in `src/` that repeat the standard library or another function, and comments that repeat the code or name the Rust version. Remove them without a change in behaviour.

`src/files.blood`, `src/header.blood` and the helpers they share with `src/config.blood` have an issue of their own.

## Done when

- [x] `dev checks` passes
- [x] No `@mara` marker is gone

## Summary of Changes

`src/` uses the standard library for dates, white space, digits and hexadecimal text in place of its own copies. `check --fix` no longer sorts a list that is not read in order afterwards, and the check for a blocker among the ancestors no longer has an early return that only saved work. Comments that repeat the code or name the Rust version are gone. Behaviour is unchanged.

Left out: the smaller test data and the row counts that go with it, which another pull request changes, and `src/config.blood`, which goes with `src/files.blood` in zb-r6jpjp. A reorder of two asserts in `src/issue_tests.blood` removed nothing and was dropped.

`dev checks` passed with 171 tests in `src/` and 127 in `tests/`, and 33 contracts were judged without a problem.
