---
title: Release 2.0.0-rc.3 without Rust in the repository
status: in-progress
type: task
parent: zb-kwegj8
created_at: 2026-12-27T13:38:18Z
---

2.0.0-rc.3 is the first release after all tests moved to Blood and Rust left the repository. It goes to npm under `next`, so `latest` stays 1.0.0. It is also the first run of `release.yml` with the separate dry run (zb-jpa0gf). The dry run runs on `release/2.0.0-rc.3` before the merge.

## Tasks

- [x] Set the version to 2.0.0-rc.3.
- [ ] The dry run of `release.yml` passes with the tag `next`.
- [x] The user agrees to publish and to an approval by the agent.
- [ ] Publish from `main` with the tag `next`, and check that `latest` is still 1.0.0.
