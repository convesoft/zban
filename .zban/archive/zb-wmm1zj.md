---
title: Pack, publish and check the npm packages with dev npm and start zban directly
status: done
type: task
created_at: 2026-12-27T20:50:49Z
closed_at: 2026-12-27T20:59:32Z
---

zban makes its npm packages with scripts of its own, and its npm command is a Node process around the program. `dev npm` 0.4.1 packs, publishes and checks packages from `dev.toml`. The operator agreed on 2026-12-27 to use it, with the launcher `direct`: an install script puts the program in the place of the command, so nothing runs before it. Users must allow that script, so this is a breaking change for 2.0.0.

Read `ADR-NPM-DISTRIBUTION`, `ADR-BLOOD-BINARY`, and `docs/npm.mara.md` in https://github.com/convesoft/dev.

## Done when

- [x] `@convesoft/dev` and `@convesoft/dev-npm` are at 0.4.1, and pnpm allows their install scripts, also in CI.
- [x] `dev.toml` declares `@convesoft/zban` with its four platforms.
- [x] `release.yml` packs once, and installs, previews, publishes and verifies exactly these files.
- [x] `scripts/package-npm.mjs`, `scripts/pack-npm-main.sh` and `npm/zban.cjs` are gone.
- [x] README and `docs/mcp.mara.md` show how to allow the script, and each command was tried.
- [x] `ADR-NPM-DISTRIBUTION` describes the new way and says why the launcher is `direct`.
- [x] The old and new tarballs are compared, and the pull request explains each difference.
- [x] The dry run of the release passes, with the install test on Linux and macOS.
- [x] `dev checks` passes.

## Summary of Changes

`dev.toml` declares the npm packages, and `dev npm` 0.4.1 packs, publishes, checks and verifies them. `release.yml` packs once and installs these files on Linux x64, Linux arm64 and macOS arm64 before it can publish. The npm command is the native program, which an install script puts in place. The three npm scripts are gone. `ADR-NPM-DISTRIBUTION` holds the decision and the rejected launchers.

Checks:

- `dev checks` and `scripts/lint-workflows.sh`.
- The dry run of `release.yml`, run 52170191869, on `release/npm-direct-dry-run`. That branch is commit be7e75e with the version 2.0.0-rc.5, because npm refuses other content for rc.4. Later commits change only the README and this issue.
- The commands in the README and in `docs/mcp.mara.md` against a registry on one Linux machine: npm 10.9, 11.21 and 12.2, pnpm 12.30 and mise 2026.12. The MCP server answered through `npx` with each npm.
- The packages compared with the published 2.0.0-rc.4. The programs are the same bytes.

Not run: the real publishing and `dev npm verify`, which only a release does, and the npm package for Intel Macs, which was not tested before either.

Tried and ruled out:

- Packing in CI on pull requests: `dev npm pack` needs the programs of all four platforms. CI runs `dev npm check` instead.
- `npx` without `--allow-scripts`: npm 12 blocks the script and keeps the blocked copy in its cache.
- Only repeating `mise use` to update: mise keeps the installed version until `mise upgrade`.
