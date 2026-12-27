---
title: Delete the comparison with the Rust version and the Rust toolchain
status: in-progress
type: task
parent: zb-exzx6g
blocked_by:
  - zb-fdk4ta
  - zb-je29s5
  - zb-hskh3m
  - zb-jpa0gf
  - zb-cgmsa1
created_at: 2026-12-27T11:12:29Z
---

With all outside tests in Blood, delete the comparison with the Rust version, as ADR-REFERENCE-CHECK says, and what is left of Rust.

## Tasks

- [ ] Run `dev verify cli`, `reference/sessions.mjs` and `reference/headers.mjs` one last time on the candidate and note the results here.
- [ ] Give each `@mara` marker and each case of `reference/cases.mjs` that no test covers a test in Blood, or record why not.
- [ ] Delete `reference/` except `guards.mjs`, `tests/` as far as it is Rust, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.config/nextest.toml` and `src/testdata/issue_cases.rs` if nothing reads it. Keep `issue_cases_tests.blood`.
- [ ] Remove Rust from `ci.yml`, `targets.yml`, `release.yml`, `dev.toml`, `.berth.toml`, `package.json`, `.mara/config.toml`, AGENTS.md and the README. `main` requires the CI check "Format and clippy" by name, so ask the user before renaming it.
- [ ] Retire ADR-REFERENCE-CHECK or reduce it to `guards.mjs`.
- [ ] `dev checks` passes without `cargo` on `PATH`, and a dry run of `release.yml` passes.

## Notes

- `.github/` and `scripts/` are sensitive paths, so the review is `thermo-nuclear-review`.
- Hyperfine for the benchmark is installed with cargo today. Name another way or keep that one line.
