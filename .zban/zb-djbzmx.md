---
title: Release 2.0.0-rc.1, the first Blood version
status: in-progress
type: task
parent: zb-kwegj8
created_at: 2026-12-27T08:12:47Z
---

The Blood program is on `main` since #130, still as 1.0.0. The user chose a release candidate, because nothing is missing and the file format is settled. It goes to npm under `next`, so `latest` stays 1.0.0. The major version changes because issue headers are stricter and macOS needs 14.4 or later.

`release.yml` refuses a version that has a tag, so the version changes before the dry run. The dry run runs on `release/2.0.0-rc.1` before the merge.

## Tasks

- [x] Set the version to 2.0.0-rc.1.
- [ ] The dry run of `release.yml` passes with the tag `next`.
- [ ] The user agrees to publish.
- [ ] Publish from `main` with the tag `next`, and check that `latest` is still 1.0.0.
- [ ] The user switches the installed zban to the release candidate and uses it for daily work.
