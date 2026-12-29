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
- [x] The dry run of `release.yml` passes with the tag `next`.
- [x] The user agrees to publish.
- [x] Publish from `main` with the tag `next`, and check that `latest` is still 1.0.0.
- [ ] The user switches the installed zban to the release candidate and uses it for daily work.

## Notes

- Published on 2026-12-27 from dfb88b3 (https://github.com/convesoft/zban/actions/runs/52081016620). npm has `next` at 2.0.0-rc.1 and `latest` at 1.0.0. The GitHub release is marked as a prerelease.
- The user's machine runs 2.0.0-rc.1. `check` and `list --all` gave the same output as 1.0.0 on all seven projects there. The last task stays open until the user has worked with it for a while.

- 2.0.0-rc.2 replaced it on this machine on the same day (zb-a3j67s). The trial goes on with rc.2, and 2.0.0 can follow after about a week without problems.

- 2.0.0-rc.3 is on npm under `next` since 2026-12-27 (zb-d6za8y). It has the features of rc.2 and is built with Blood 0.0.25.

- 2.0.0-rc.4 is on npm under `next` since 2026-12-27 (zb-rqgdnw). The program is the same as rc.3. It is the first release with `dev`.

- 2.0.0-rc.5 is on npm under `next` since 2026-12-27 (zb-prg5mb). Its npm command is the native program, so an update must allow the install script.

- 2.0.0-rc.6 is on npm under `next` since 2026-12-28 (zb-g6tjmf). It has the fixes since rc.5, most of them for `check` and for issue files that are links.

- 2.0.0-rc.7 is on npm under `next` since 2026-12-29 (zb-02vp6x). It adds the TypeScript bindings. The program is the same as rc.6.
