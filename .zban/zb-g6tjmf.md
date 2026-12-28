---
title: Release 2.0.0-rc.6
status: in-progress
type: task
parent: zb-kwegj8
related:
  - zb-prg5mb
  - zb-g2rr8m
created_at: 2026-12-28T10:47:30Z
---

The next prerelease brings the fixes since 2.0.0-rc.5 to npm. It is the first release with `dev` 0.5.1. The thread that owns `dev` starts the real run and gives the approvals, once the user agrees. It goes to npm under `next`, so `latest` stays 1.0.0.

- [x] Set the version to 2.0.0-rc.6.
- [ ] The dry run of `release.yml` on `main` passes, and each job that calls `dev` did its work.
- [ ] Publish from `main`, and check that `latest` is still 1.0.0.
- [ ] Install it from npm with npm and pnpm.
