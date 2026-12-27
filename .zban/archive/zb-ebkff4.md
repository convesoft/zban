---
title: Replace the Rust program with the Blood port
status: done
type: task
parent: zb-kwegj8
created_at: 2026-12-27T00:30:45Z
closed_at: 2026-12-27T08:20:45Z
---

## Goal

`main` holds and releases the Blood version. The user decided this on 2026-12-27 after the trial of zb-kwegj8. Nothing is published here.

## Tasks

- [x] `src/` holds the Blood package. The Rust program is gone.
- [x] `tests/` drives the Blood program from outside. It stays in Rust as an independent check and uses nothing of the program's code.
- [x] CI builds, tests and compares the program on the two Linux targets. The macOS jobs are off by the user's order until a Mac is available.
- [x] `release.yml`, the npm packages, the licence notices and the version come from the Blood package.
- [x] Mara 0.4.1-rc.4 indexes the Blood sources. Every accepted requirement and decision keeps its links and checks, compared with `verification-changes` and `test-changes`.
- [x] The Blood decisions supersede ADR-RUST-BINARY, ADR-DEPENDENCIES and ADR-CLI-AND-MCP.
- [x] README, user guide, AGENTS.md and t3.json describe the Blood version.

## Done when

- [x] All registered commands pass, and CI is green on Linux, apart from the required check that the user removes.
- [x] The tests and the comparison pass on a Mac.
- [x] The dry run of `release.yml` passes.

## Notes

- Blood reads every `.blood` file below `package.blood`. At the root of the repository that would include `node_modules/` and nested worktrees, so the whole package is in `src/`.
- The ruleset "Protect main" no longer requires "Test (minimum Rust version)". Removed on 2026-12-27 with the user's consent.
- The dry run of `release.yml` runs only on `main` or `release/*`, so it follows the merge.

- Checked on 666a5fa: every registered command, the first four in fresh clones, and all CI jobs on Linux. All 47 broken guards were caught.

- macOS: one run at 58a6862 on a GitHub runner, from a branch that is deleted (https://github.com/convesoft/zban/actions/runs/52077727282). On Apple silicon, and for the Intel build under Rosetta, all 279 tests pass and the comparison gives the accepted result.

## Summary of Changes

#130 replaced the Rust program on `main` with the Blood package in `src/`, with its release scripts, CI, Mara links and documentation.

Checks: `test`, `check`, `check:assumptions`, `verify:contracts`, `verify:cli`, `verify:guards` and `benchmark:cli`, CI on both Linux targets, one macOS run for both Mac targets, and the dry run of `release.yml` for all four targets with version 2.0.0-rc.1 (https://github.com/convesoft/zban/actions/runs/52079937011).

Tried and ruled out:

- The Blood package at the root of the repository, because Blood would read `node_modules/` and nested worktrees.
- A dry run with version 1.0.0, because `release.yml` refuses a version that has a tag. It ran on `release/2.0.0-rc.1` instead (zb-djbzmx).
- Rewriting `tests/` in Blood, because the Rust suite is an independent check.
