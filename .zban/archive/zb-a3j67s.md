---
title: Release 2.0.0-rc.2 with Blood's own packages
status: done
type: task
parent: zb-kwegj8
blocked_by:
  - zb-1zkwdc
  - zb-t966mx
  - zb-cfw6j5
created_at: 2026-12-27T10:41:54Z
closed_at: 2026-12-27T10:57:40Z
---

2.0.0-rc.2 replaces three parts of zban by packages that come with Blood: `cli` for options and help, `yaml` for issue headers and `md` for tasks and handoff notes. Goes to npm under `next`, so `latest` stays 1.0.0. The dry run runs on `release/2.0.0-rc.2` before the merge, as for 2.0.0-rc.1.

## Tasks

- [x] Set the version to 2.0.0-rc.2.
- [x] The dry run of `release.yml` passes with the tag `next`.
- [x] The user agrees to publish.
- [x] Publish from `main` with the tag `next`, and check that `latest` is still 1.0.0.
- [x] The user's machine runs 2.0.0-rc.2, and all projects there read the same.

## Summary of Changes

Released 2.0.0-rc.2 on 2026-12-27 from `main` at 94aee97.

- Dry run with the tag `next`, passed on all four systems: https://github.com/convesoft/zban/actions/runs/52096639838
- Release run, passed with the smoke test of the public registry: https://github.com/convesoft/zban/actions/runs/52097231821
- npm: `next` is 2.0.0-rc.2 and `latest` is still 1.0.0. The GitHub release `v2.0.0-rc.2` is a prerelease with five files.
- The user's machine went from rc.1 to rc.2. `zban check` and `zban list --all --json`, run on its seven projects just before and after the switch, agree except for the checklist of nxr-jb6g5y in nx-rust. That is expected: lines such as `- [x]- [ ]` are not tasks for the `md` package.

Before the merge, `dev checks` and the comparison with the Rust version passed for this version, and its review found no defect.
