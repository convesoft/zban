---
title: Link the integration tests into one binary
status: done
type: task
created_at: 2026-12-25T17:53:07Z
closed_at: 2026-12-25T17:53:46Z
---

Each of the 22 files in `tests/` links the crate and its dependencies into its own binary. After an edit to `src/lib.rs`, that linking takes most of the CPU time of `cargo test`. Agents repeat this build all day, in several worktrees at once.

## Done when

- [x] The same 234 tests run, 168 of them from one integration-test binary.
- [x] CPU time of a cold build and of a rebuild after an edit is lower than before, measured without a build cache.
- [x] Repeated runs on four cores pass.

## Summary of Changes

- The files of `tests/` are modules of `tests/suite/main.rs`. Test bodies are unchanged, except that `library_writes_ignore_an_inherited_pause` starts itself under its new module path.
- `tests/suite/common/mod.rs` allows dead code only without debug assertions, where the tests that pause a write do not exist. In debug builds, the compiler can now report unused helpers.
- Median CPU time of a cold build without a cache fell from 77.9 s to 58.2 s (3 runs each). After an edit to `src/lib.rs` it fell from 10.9 s to 3.7 s (6 runs each). After an edit to one test file it rose from 0.4 s to 0.8 s.
- 15 runs of the binary on 4 or 8 cores, three at a time, all passed.
- Ruled out: fewer reads in `reads_see_an_issue_that_another_process_closes_and_reopens`. It takes about half of the suite's CPU time, but the race it looks for is rare.
- Ruled out: `sccache`. It saved no measurable CPU time on a cold build.
- Checks run: `cargo test --locked` (234 tests), `pnpm run check` and `pnpm run check:assumptions`, all passing.
