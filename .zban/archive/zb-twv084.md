---
title: Build with line tables instead of full debug info
status: done
type: task
created_at: 2026-12-25T17:53:07Z
closed_at: 2026-12-25T17:53:46Z
---

Debug builds write full debug info for every crate and test binary. Agents read panics and backtraces, which need only file and line.

## Done when

- [x] A test's backtrace still names file and line.
- [x] CPU time and the size of `target/` are lower than before, measured without a build cache.

## Summary of Changes

- `[profile.dev]` sets `debug = "line-tables-only"`. The test profile inherits it. Release builds are unchanged.
- Median CPU time of a cold build without a cache fell from 77.9 s to 62.7 s (3 runs each). After an edit to `src/lib.rs` it fell from 10.9 s to 7.9 s (6 runs each). `target/` fell from 1485 MB to 992 MB.
- A backtrace of a failing test still names `tests/write_pause.rs:29`.
- A debugger can no longer show local variables. `CARGO_PROFILE_DEV_DEBUG=full` restores them for one build.
- Not pursued: `debug = false` for dependencies on top. One run showed no clear further saving in CPU time, and it removes lines from their frames.
- Checks run: `cargo test --locked` (234 tests), `pnpm run check` and `pnpm run check:assumptions`, all passing.
