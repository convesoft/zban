---
title: Check the release for test hooks once
status: done
type: task
created_at: 2026-12-28T08:15:11Z
closed_at: 2026-12-28T08:21:29Z
---

`release.yml` searches each program for `ZBAN_TEST_`, which `scripts/build-release.sh` already does when it builds them (`ADR-DEBUG-PAUSE-POINT`). Remove the second search from the workflow. Keep the check that a write ignores `ZBAN_TEST_PAUSE`.

## Done when

- [x] `scripts/lint-workflows.sh` passes
- [x] `dev check --variant assumptions` passes
- [x] `scripts/build-release.sh` still refuses a program that holds the name of the variable

## Summary of Changes

`release.yml` no longer searches the programs for `ZBAN_TEST_`. `scripts/build-release.sh`, which the same job runs for each target, refuses such a program. The workflow still checks that a write with `ZBAN_TEST_PAUSE` set does not pause.

`scripts/lint-workflows.sh` and `dev check --variant assumptions` passed. That the build script still has its search was read in the source, not run. `release.yml` has not run. The next dry run exercises it.
