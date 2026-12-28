---
title: Release 2.0.0-rc.6
status: done
type: task
parent: zb-kwegj8
related:
  - zb-prg5mb
  - zb-g2rr8m
created_at: 2026-12-28T10:47:30Z
closed_at: 2026-12-28T11:19:20Z
---

The next prerelease brings the fixes since 2.0.0-rc.5 to npm. It is the first release with `dev` 0.5.1. The thread that owns `dev` starts the real run and gives the approvals, once the user agrees. It goes to npm under `next`, so `latest` stays 1.0.0.

- [x] Set the version to 2.0.0-rc.6.
- [x] The dry run of `release.yml` on `main` passes, and each job that calls `dev` did its work.
- [x] Publish from `main`, and check that `latest` is still 1.0.0.
- [x] Install it from npm with npm and pnpm.

## Summary of Changes

Released 2.0.0-rc.6 on 2026-12-28 from `main` at 6819ba8.

- `dev checks` passed for the version, and an independent review cleared it.
- The first dry run on `main` failed in a test on macOS: https://github.com/convesoft/zban/actions/runs/52279699715. The test was wrong, not zban (zb-9rmrxz).
- The dry run on `main` with that fix passed, with `dev release publish --dry-run`: https://github.com/convesoft/zban/actions/runs/52281609042.
- The release run passed in every job, with `dev release publish` and `dev npm verify` of `dev` 0.5.1: https://github.com/convesoft/zban/actions/runs/52282363257. The thread that owns `dev` started it.
- All five npm packages have `next` at 2.0.0-rc.6 and `latest` still at 1.0.0.
- On a Linux machine, the version from npm runs after `pnpm add`, with the install script allowed. The thread that owns `dev` checked the installation with npm, and that the four archives match `SHA256SUMS`.

The notes come from the titles of the commits, which do not show two changes of `check --fix`: it no longer ends with `conflict` when another program changes an issue during the repair (#189), and it leaves a misplaced relative link in place (#185). The thread that owns `dev` adds both to the GitHub release by hand.

No approach was tried and ruled out.
