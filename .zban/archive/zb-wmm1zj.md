---
title: Pack, publish and check the npm packages with dev npm and start zban directly
status: done
type: task
created_at: 2026-12-27T20:50:49Z
closed_at: 2026-12-27T21:22:29Z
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
- The dry run of `release.yml` on throwaway branches `release/npm-direct-dry-run` and `release/npm-pnpm-dry-run`, with the version raised to 2.0.0-rc.5, because npm refuses other content for rc.4. The second one releases with pnpm. The pull request links it.
- The commands in the README and in `docs/mcp.mara.md` against a registry on one Linux machine: npm 10.9, 11.21 and 12.2, pnpm 12.30 and mise 2026.12. The MCP server answered through `npx` with each npm.
- The packages compared with the published 2.0.0-rc.4. The programs are the same bytes.

Not run: the real publishing and `dev npm verify`, which only a release does, and the npm package for Intel Macs, which was not tested before either.

Tried and ruled out:

- Packing in CI on pull requests: `dev npm pack` needs the programs of all four platforms. CI runs `dev npm check` instead.
- `npx` without `--allow-scripts`: npm 12 blocks the script and keeps the blocked copy in its cache.
- Only repeating `mise use` to update: mise keeps the installed version until `mise upgrade`.

Extended by the operator on the same day: `dev npm` publishes, checks and verifies with pnpm, so no release job sets up Node. Only the CI job that runs Mara still does. The install test covers npm and pnpm. Trusted Publishing with pnpm is unproven until the next prerelease. To go back, remove `client` from `dev.toml` and set up npm 11.5.1 or later in the jobs that publish and verify.

## Ruled out for now: publishing with pnpm

`dev npm` reads the dist-tags from the standard output of `pnpm dist-tag ls` and refuses any other line. In GitHub Actions pnpm prints more there:

- In a job without `id-token: write`, pnpm 12.21 prints `[WARN] Skipped OIDC`. CI failed on this at 4f6590a. pnpm 12.31 does not print it.
- In a job with it, such as `publish`, also pnpm 12.31 prints a line `GET ... 200 1ms` for the request of the token. Shown with a token service on one machine, not on GitHub. `dev npm publish` then fails before the first upload, after `dev release publish` has pushed the tag.

Missing in `dev npm`: ask for the dist-tags so that only they are on the standard output, such as with `--loglevel=error` for this call, or skip lines that are none.

Not taken: `loglevel: error` in `pnpm-workspace.yaml`. `dev npm check` then works, but pnpm also hides its warnings while it publishes, which say why Trusted Publishing failed.

The operator then chose npm for now. The jobs that preview and publish set up Node 26 for its npm, and every other release job uses the npm of the runner. zb-nc888q switches to pnpm when `dev` has the fix.

Final checks: the dry run 52172907884 passed on commit a5a1a42 with the version raised to 2.0.0-rc.5, with the install test with npm and pnpm on Linux x64, Linux arm64 and macOS arm64. An independent review approved that commit. Later commits change only this issue.
