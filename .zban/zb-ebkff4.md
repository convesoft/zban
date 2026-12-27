---
title: Replace the Rust program with the Blood port
status: in-progress
type: task
parent: zb-kwegj8
created_at: 2026-12-27T00:30:45Z
---

## Goal

`main` holds and releases the Blood version. The user decided this on 2026-12-27 after the trial of zb-kwegj8. Nothing is published here.

## Tasks

- [ ] `src/` holds the Blood package. The Rust program is gone.
- [ ] `tests/` drives the Blood program from outside. It stays in Rust as an independent check and uses nothing of the program's code.
- [ ] CI builds, tests and compares the program on the four targets.
- [ ] `release.yml`, the npm packages, the licence notices and the version come from the Blood package.
- [ ] Mara 0.4.1-rc.4 indexes the Blood sources. Every accepted requirement and decision keeps its links and checks, compared with `verification-changes` and `test-changes`.
- [ ] The Blood decisions supersede ADR-RUST-BINARY, ADR-DEPENDENCIES and ADR-CLI-AND-MCP.
- [ ] README, user guide, AGENTS.md and t3.json describe the Blood version.

## Done when

- [ ] All registered commands pass, and CI is green on every target, apart from the required check that the user removes.

## Notes

- Blood reads every `.blood` file below `package.blood`. At the root of the repository that would include `node_modules/` and nested worktrees, so the whole package is in `src/`.
- The ruleset "Protect main" requires "Test (minimum Rust version)", which has no purpose any more. Only the user changes it.
- The dry run of `release.yml` runs only on `main` or `release/*`, so it follows the merge.
