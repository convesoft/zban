---
title: Remove the finished porting notes
status: done
type: task
related:
  - zb-kwegj8
created_at: 2026-12-28T08:11:26Z
closed_at: 2026-12-28T08:11:33Z
---

## Goal

`.audit/` holds three notes of the finished port from Rust to Blood: the decision log `blood-port.tsv`, the conversion list `blood-tests.md` and the list of Rust-only tests `rust-only-tests.md`. Nothing reads them: no script, test, workflow or document. The Rust program and the tests that they describe are gone from `main`, the accepted decisions are in `docs/decisions.mara.md`, and Git keeps the files (last at aa025ba). The user approved the removal after an audit.

## Tasks

- [x] Delete `.audit/`
- [x] Correct the third rule of the open epic zb-kwegj8, which cites `rust-only-tests.md`

## Done when

- [x] A search for `.audit` finds only archived issues and the pointer to the Git history in zb-kwegj8
- [x] `dev check --variant assumptions` passes

## Summary of Changes

Deleted the three files of `.audit/` (605 lines). The third rule of zb-kwegj8 now points to the list in the Git history. Archived issues still name the files, because they are history.

Checks: `git grep` for `.audit`, and `dev check --variant assumptions` (issues, Mara schema and project valid). Tests were not run, because no code changed.
