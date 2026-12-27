---
title: Release 2.0.0-rc.4, the first release with dev
status: done
type: task
parent: zb-kwegj8
discovered_from: zb-xab2pa
created_at: 2026-12-27T15:37:33Z
closed_at: 2026-12-27T15:55:38Z
---

The program is the same as in 2.0.0-rc.3. This release tries `dev release publish` in `release.yml` before the stable 2.0.0 needs it. The user asked for it on 2026-12-27 and let the agent approve the publishing.

## Tasks

- [x] Set the version to 2.0.0-rc.4 with `dev release apply --pre rc`.
- [x] The dry run of `release.yml` passes on `main`, with `dev release publish --dry-run`.
- [x] Publish from `main`.
- [x] npm has the five packages under `next`, and `latest` is still 1.0.0. The GitHub release is a prerelease with the four archives and `SHA256SUMS`.

## Summary of Changes

Released 2.0.0-rc.4 on 2026-12-27 from `main` at c935325, the first release with `dev release publish`.

- `dev checks` passed for the version, and an independent review had no findings.
- The dry run on `main` passed, with `dev release publish --dry-run`: https://github.com/convesoft/zban/actions/runs/52131624323.
- The release run passed at the first attempt, with the smoke test of the public registry: https://github.com/convesoft/zban/actions/runs/52132206295. The agent approved it at the user's request.
- npm has the five packages with provenance. `next` is 2.0.0-rc.4 and `latest` is still 1.0.0. `npx @convesoft/zban@2.0.0-rc.4 --version` answers `zban 2.0.0-rc.4`.
- The GitHub release `v2.0.0-rc.4` is a prerelease with five files, and the archives match `SHA256SUMS`.

No release has stopped halfway yet, so "Re-run failed jobs" is untested. No approach was tried and ruled out.
