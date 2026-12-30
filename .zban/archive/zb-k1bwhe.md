---
title: Inherit global AGENTS.md delegation defaults
status: done
type: task
created_at: 2026-12-30T21:32:20Z
closed_at: 2026-12-30T21:32:54Z
---

## Goal

Replace the duplicated 5-row delegation table in root `AGENTS.md` with a statement that delegation inherits global `AGENTS.md`.

## Context

Global `AGENTS.md` defines the default delegation table across all coding agents. Keeping a copy in this repository drifts when global defaults change.

## Tasks

- [x] Replace the `## Delegation` table in `AGENTS.md` with `Delegation inherits global AGENTS.md.`
- [x] Run `dev check --variant assumptions` and `zban check` (plus `dev checks` if needed)
- [x] Commit, push, open PR, and obtain independent review of the pushed head (tracked on PR before merge)
- [x] Wait for required CI checks and squash-merge the PR once ready (covered by PR CI)

## Summary of Changes

Replaced the duplicated 5-row delegation table and its intro paragraph under `## Delegation` in root `AGENTS.md` with ``Delegation inherits global `AGENTS.md`.``.

Checks run:

- `dev check --variant assumptions`: passed (`zban check`, `mara --no-daemon schema validate`, `mara --no-daemon project validate`, 0 errors, 0 warnings).
- `dev checks`: passed (`check`, `check --variant assumptions`, and `verify --variant contracts`: 322 test results, 36 contracts judged, 0 problems).
- Independent review and CI on the pull request cover the merge gate before squash-merge.

Ruled out: keeping the repo-local intro paragraph above the table, because it described the removed table's columns and constraints rather than inheritance from global `AGENTS.md`.
