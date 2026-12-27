---
title: Move the remaining Rust tests to Blood and remove Rust
status: done
type: epic
parent: zb-kwegj8
blocked_by:
  - zb-wb42f5
created_at: 2026-12-27T11:08:09Z
closed_at: 2026-12-27T13:54:07Z
---

zban itself is Blood. Rust is left in `tests/` (117 tests that run the program from outside), in the build of the last Rust version for `reference/`, and in the toolchain, lint and CI files for both. The user asked on 2026-12-27 to move the tests to Blood.

ADR-PURE-CORE keeps the suite in Rust because it judges the Blood sources independently. Tests in Blood share a compiler and standard library with the program, so a fault there can hide from both. To limit that, each moved test must catch the faults that its Rust original catches, and the comparison with the Rust version stays until the last step.

## Order

1. The base: decision, helpers and the first 12 tests.
2. Three groups of tests, which can run at the same time because they share no test file.
3. Remove `reference/` and everything that is left of Rust.

## Rules for every group

- A test keeps its assertions, its name and its `@mara verifies` markers. Compare the revisions with `verification-changes` and `test-changes` (`/govern-verification`).
- A moved Rust file goes in the same pull request, with its line in `tests/suite/main.rs`. Leave `tests/suite/common/` to the last step.
- Prove each moved file: break the program in a scratch copy in a way that fails the Rust test, and show that the Blood test fails too.
- Record a test that is dropped, with the reason, in the issue.

## Done when

- [x] No Rust is left except the recorded results in `src/testdata/`, and `dev checks` passes without `cargo` on `PATH`.

## Summary of Changes

All 117 Rust tests that ran the program from outside are in Blood (#151, #153, #154, #155), and Rust is gone from the repository (#157). No test or `@mara` marker was lost. `dev checks` passes without `cargo` on `PATH`, with 165 tests in `src/` and 127 in `tests/`. 2.0.0-rc.3 is the first release from this state (zb-d6za8y).
