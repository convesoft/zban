---
title: Pack, publish and check the npm packages with dev npm and start zban directly
status: in-progress
type: task
created_at: 2026-12-27T20:50:49Z
---

zban makes its npm packages with scripts of its own, and its npm command is a Node process around the program. `dev npm` 0.4.1 packs, publishes and checks packages from `dev.toml`. The operator agreed on 2026-12-27 to use it, with the launcher `direct`: an install script puts the program in the place of the command, so nothing runs before it. Users must allow that script, so this is a breaking change for 2.0.0.

Read `ADR-NPM-DISTRIBUTION`, `ADR-BLOOD-BINARY`, and `docs/npm.mara.md` in https://github.com/convesoft/dev.

## Done when

- [ ] `@convesoft/dev` and `@convesoft/dev-npm` are at 0.4.1, and pnpm allows their install scripts, also in CI.
- [ ] `dev.toml` declares `@convesoft/zban` with its four platforms.
- [ ] `release.yml` packs once, and installs, previews, publishes and verifies exactly these files.
- [ ] `scripts/package-npm.mjs`, `scripts/pack-npm-main.sh` and `npm/zban.cjs` are gone.
- [ ] README and `docs/mcp.mara.md` show how to allow the script, and each command was tried.
- [ ] `ADR-NPM-DISTRIBUTION` describes the new way and says why the launcher is `direct`.
- [ ] The old and new tarballs are compared, and the pull request explains each difference.
- [ ] The dry run of the release passes, with the install test on Linux and macOS.
- [ ] `dev checks` passes.
