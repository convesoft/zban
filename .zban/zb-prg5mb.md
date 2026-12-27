---
title: Release 2.0.0-rc.5, the first with the native npm command
status: in-progress
type: task
parent: zb-kwegj8
related:
  - zb-wmm1zj
created_at: 2026-12-27T21:25:42Z
---

The npm command is now the native program, and `dev npm` packs and publishes it (zb-wmm1zj). The operator asked on 2026-12-27 to publish it and to give the approvals. It goes to npm under `next`, so `latest` stays 1.0.0.

- [ ] Set the version to 2.0.0-rc.5.
- [ ] The dry run of `release.yml` on `main` passes.
- [ ] Publish from `main`, and check that `latest` is still 1.0.0.
- [ ] Install it from npm with npm and pnpm.
