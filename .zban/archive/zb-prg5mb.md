---
title: Release 2.0.0-rc.5, the first with the native npm command
status: done
type: task
parent: zb-kwegj8
related:
  - zb-wmm1zj
created_at: 2026-12-27T21:25:42Z
closed_at: 2026-12-27T21:46:59Z
---

The npm command is now the native program, and `dev npm` packs and publishes it (zb-wmm1zj). The operator asked on 2026-12-27 to publish it and to give the approvals. It goes to npm under `next`, so `latest` stays 1.0.0.

- [x] Set the version to 2.0.0-rc.5.
- [x] The dry run of `release.yml` on `main` passes.
- [x] Publish from `main`, and check that `latest` is still 1.0.0.
- [x] Install it from npm with npm and pnpm.

## Summary of Changes

Released 2.0.0-rc.5 on 2026-12-27 from `main` at 8040a6a.

- `dev checks` passed for the version, and an independent review had no findings.
- The dry run on `main` passed, with `dev release publish --dry-run`: https://github.com/convesoft/zban/actions/runs/52174208539.
- The release run passed at the first attempt, with `dev npm verify` on Linux x64 and arm64: https://github.com/convesoft/zban/actions/runs/52174771126. The agent approved it at the user's request.
- npm has the five packages with provenance. `next` is 2.0.0-rc.5 and `latest` is still 1.0.0.
- On a Linux machine, the version from npm runs with `npm install -g` and `pnpm add`, and the MCP server answers through `npx`, each with the install script allowed.
- The GitHub release `v2.0.0-rc.5` is a prerelease with five files, and the archives match `SHA256SUMS`.

No approach was tried and ruled out.
