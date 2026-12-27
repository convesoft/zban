---
title: Release 2.0.0-rc.3 without Rust in the repository
status: done
type: task
parent: zb-kwegj8
created_at: 2026-12-27T13:38:18Z
closed_at: 2026-12-27T13:54:07Z
---

2.0.0-rc.3 is the first release after all tests moved to Blood and Rust left the repository. It goes to npm under `next`, so `latest` stays 1.0.0. It is also the first run of `release.yml` with the separate dry run (zb-jpa0gf). The dry run runs on `release/2.0.0-rc.3` before the merge.

## Tasks

- [x] Set the version to 2.0.0-rc.3.
- [x] The dry run of `release.yml` passes with the tag `next`.
- [x] The user agrees to publish and to an approval by the agent.
- [x] Publish from `main` with the tag `next`, and check that `latest` is still 1.0.0.

## Summary of Changes

Released 2.0.0-rc.3 on 2026-12-27 from `main` at 620b0e7. The program has the features of rc.2 and is built with Blood 0.0.25.

- Dry run with the tag `next`, passed on all four systems: https://github.com/convesoft/zban/actions/runs/52116917497. It ran on dcecdff, which has the same files as 620b0e7.
- Release run, passed with the smoke test of the public registry: https://github.com/convesoft/zban/actions/runs/52117488086. The agent approved it at the user's request.
- npm: `next` is 2.0.0-rc.3 and `latest` is still 1.0.0. The GitHub release `v2.0.0-rc.3` is a prerelease with five files. `npx @convesoft/zban@2.0.0-rc.3 --version` answers `zban 2.0.0-rc.3`.

No approach was tried and ruled out.
