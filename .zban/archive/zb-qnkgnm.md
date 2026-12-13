---
title: Decide how to isolate in-process tests from an inherited write pause
status: done
type: task
priority: deferred
discovered_from: zb-qd0jhm
created_at: 2026-12-13T17:19:00Z
closed_at: 2026-12-13T18:41:45Z
---

With ZBAN_TEST_PAUSE pointing to a missing directory, 11 tests in tests/issue_files.rs return io on both 9d4e139 and 303548e. They call the debug library in the test process. Clearing the variable on spawned children cannot affect those calls. See ADR-DEBUG-PAUSE-POINT.

- [x] Decide whether to isolate direct library tests from an exported pause setting or document the test environment.
- [x] Check the chosen approach against the real pause tests and the normal suite.

## Summary of Changes

The debug binary reads ZBAN_TEST_PAUSE at startup and sets the pause directory once. Direct library calls ignore the environment. ADR-DEBUG-PAUSE-POINT records the choice. Documenting an environment restriction would leave library writes vulnerable to an inherited setting. Clearing the variable on CLI children cannot protect in-process calls.

- On 48b8f0f, `cargo test --test issue_files` failed 11 tests with a missing directory and timed out after 5 seconds with an existing directory and a marker. The new library regression test also failed before the fix. All 15 issue file tests and all 221 tests passed under timeouts with each setting after the fix. Neither setting left a marker.
- `cargo test --test write_pause` passed all five tests. Debug CLI init still returned io for a missing directory. After `cargo build --release --locked`, the native binary contained no ZBAN_TEST_ bytes. Release init and create finished within 30 seconds with the variable set and left the pause directory empty.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `pnpm mara --no-daemon project fix`, `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate` and `zban check` passed.

Pull request CI covers formatting, Clippy, Mara validation and locked tests on Linux, macOS and the minimum Rust version. The release workflow checks release binaries for test hooks.
