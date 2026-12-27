---
title: Release 2.0.0-rc.4, the first release with dev
status: in-progress
type: task
parent: zb-kwegj8
discovered_from: zb-xab2pa
created_at: 2026-12-27T15:37:33Z
---

The program is the same as in 2.0.0-rc.3. This release tries `dev release publish` in `release.yml` before the stable 2.0.0 needs it. The user asked for it on 2026-12-27 and let the agent approve the publishing.

## Tasks

- [x] Set the version to 2.0.0-rc.4 with `dev release apply --pre rc`.
- [ ] The dry run of `release.yml` passes on `main`, with `dev release publish --dry-run`.
- [ ] Publish from `main`.
- [ ] npm has the five packages under `next`, and `latest` is still 1.0.0. The GitHub release is a prerelease with the four archives and `SHA256SUMS`.
