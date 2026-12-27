---
title: Publish the npm packages with pnpm
status: draft
type: task
discovered_from: zb-wmm1zj
created_at: 2026-12-27T21:17:56Z
---

The release then needs no setup of Node and npm. It waits for a version of `dev` that reads the dist-tags from pnpm on GitHub. The cause and the outputs are in zb-wmm1zj.

- [ ] Raise `@convesoft/dev` and `@convesoft/dev-npm` to the version with the fix.
- [ ] Set `client = "pnpm"` in `[extension.npm]` of `dev.toml` and remove `actions/setup-node` from `release.yml`.
- [ ] Update `ADR-NPM-DISTRIBUTION`.
- [ ] The dry run of the release passes.
- [ ] The next prerelease shows that Trusted Publishing works with pnpm. A dry run cannot. To go back, revert this change and release the next prerelease version.
