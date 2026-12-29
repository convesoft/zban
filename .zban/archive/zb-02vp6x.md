---
title: Release 2.0.0-rc.7
status: done
type: task
parent: zb-kwegj8
related:
  - zb-9h7qc5
created_at: 2026-12-29T20:58:21Z
closed_at: 2026-12-29T21:24:50Z
---

The next prerelease brings the TypeScript bindings (zb-9h7qc5) to npm, so that the zban tracker in araketski/t3code (t3f-8b9rk2) can use them. The program is the same as in 2.0.0-rc.6. It goes to npm under `next`, so `latest` stays 1.0.0. `release.yml` changed: it compiles the bindings, and reads an issue with the installed package.

- [x] Set the version to 2.0.0-rc.7.
- [x] The dry run of `release.yml` passes, with the new steps for the bindings on Linux and macOS.
- [x] The user agrees to publish.
- [x] Publish from `main`, and check that `latest` is still 1.0.0.
- [x] Install it from npm with npm and pnpm, and read an issue through the bindings.

## Notes

- The dry run on `release/2.0.0-rc.7` passed: https://github.com/convesoft/zban/actions/runs/52612468047. The installed bindings read an issue on Linux x64, Linux arm64 and macOS arm64.
- The dry run on `main` at eb9c631 passed, with `dev release publish --dry-run`: https://github.com/convesoft/zban/actions/runs/52613245034.

## Summary of Changes

Released 2.0.0-rc.7 on 2026-12-29 from `main` at eb9c631.

- `dev checks` passed for the version, and an independent review cleared it.
- The user agreed to publish and to the approval of the environment `npm`. It was given after every job that builds and installs had passed.
- The release run passed in every job, with `dev release publish` and `dev npm verify`: https://github.com/convesoft/zban/actions/runs/52615286068.
- All five npm packages have `next` at 2.0.0-rc.7 and `latest` still at 1.0.0. The GitHub release is a prerelease with four archives and `SHA256SUMS`.
- On a Linux machine, the version from npm runs after an installation in a project with npm 11.21.3 and with pnpm, with the install script allowed. The bindings read an issue in both.

Tried and ruled out: `npm install --allow-scripts` in a project, which npm refuses. It takes `allowScripts` in `package.json`.
