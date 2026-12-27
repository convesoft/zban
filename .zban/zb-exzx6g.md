---
title: Move the remaining Rust tests to Blood and remove Rust
status: todo
type: task
parent: zb-kwegj8
blocked_by:
  - zb-wb42f5
related:
  - zb-k3hs7p
created_at: 2026-12-27T11:08:09Z
---

The program is Blood. Rust is left in `tests/` (117 tests that run the program from outside), in the build of the last Rust version for `reference/`, and in the toolchain, lint and CI files for both. The user asked on 2026-12-27 to move the tests to Blood.

ADR-PURE-CORE keeps the suite in Rust because it judges the Blood sources independently, so that decision changes first. ADR-REFERENCE-CHECK already says to delete `reference/`, except `guards.mjs`, once a release ships the Blood version. The comparison stays until the moved tests are proven.

## Done when

- [ ] ADR-PURE-CORE, ADR-REFERENCE-CHECK and AGENTS.md describe the new state.
- [ ] Each of the 117 tests has a Blood counterpart that starts the real program, with the same assertions, or a recorded reason to drop it. No `@mara verifies` link is lost.
- [ ] Deliberate faults that fail a Rust test also fail its counterpart.
- [ ] `reference/` is gone except `guards.mjs`, as are `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and the Rust steps of CI and `dev.toml`.
- [ ] `dev checks` passes on a machine without `cargo` on `PATH`.

## Notes

- Blood can start programs with `std.sys.Process.run` and `std.sys.spawn_io`. Whether tests can use them with only test capabilities is not tried yet.
- Tests in Blood share a compiler and standard library with the program, so a fault there can hide from both. That is what the Rust suite guards against today.
- `src/testdata/issue_cases.rs` holds results of the Rust version for the unit tests. Its Blood copy stays.
- zb-k3hs7p is about `reference/sessions.mjs`, which this deletes. Cancel it then.
