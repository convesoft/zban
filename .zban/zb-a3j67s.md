---
title: Release 2.0.0-rc.2 with Blood's own packages
status: in-progress
type: task
parent: zb-kwegj8
blocked_by:
  - zb-1zkwdc
  - zb-t966mx
  - zb-cfw6j5
created_at: 2026-12-27T10:41:54Z
---

2.0.0-rc.2 replaces three parts of zban by packages that come with Blood: `cli` for options and help, `yaml` for issue headers and `md` for tasks and handoff notes. Goes to npm under `next`, so `latest` stays 1.0.0. The dry run runs on `release/2.0.0-rc.2` before the merge, as for 2.0.0-rc.1.

## Tasks

- [x] Set the version to 2.0.0-rc.2.
- [ ] The dry run of `release.yml` passes with the tag `next`.
- [ ] The user agrees to publish.
- [ ] Publish from `main` with the tag `next`, and check that `latest` is still 1.0.0.
- [ ] The user's machine runs 2.0.0-rc.2, and all projects there read the same.
