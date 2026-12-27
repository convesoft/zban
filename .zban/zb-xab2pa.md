---
title: Release and check zban with dev, without Nx and Berth
status: in-progress
type: task
created_at: 2026-12-27T14:28:31Z
---

zban builds, tests, checks and releases through `dev` 0.4.0, in CI too. Nx and Berth leave the repository. The user agreed to this plan on 2026-12-27.

Nx only computes the version and writes the release notes. The npm part is a script in `release.yml`. `dev release` does the first, `@convesoft/dev-npm` the second. `dev` has its own queue, so `.berth.toml` has no effect any more.

Different for the user: the tag comes before npm, the version decides the dist-tag, and the notes also list tests, chores and documentation.

What stays: the file name `release.yml` and the environment `npm`, which the Trusted Publishers name, the approval of each release, the archive names and the packages.

## Tasks

- [ ] `dev.toml` has `[release]`, and `scripts/version.mjs` can write the version from the command line.
- [ ] `release.yml` publishes with `dev release publish`, without a cache. The input `dist_tag` is gone.
- [ ] `scripts/prepare-release.sh` lets a stopped release go on.
- [ ] `ci.yml` and `targets.yml` run the tasks of `dev.toml` with a pinned, cached `dev`.
- [ ] The files, packages and settings of Nx and Berth are gone.
- [ ] ADR-NPM-DISTRIBUTION, README.md and AGENTS.md describe the new way.

## Done when

- [ ] `dev checks` and `scripts/lint-workflows.sh` pass.
- [ ] `dev release plan` and `plan --pre rc` give 2.0.0 and 2.0.0-rc.4.
- [ ] A dry run of `release.yml` passes on a `release/*` branch.
- [ ] An independent review of the pushed commit has no open findings.
- [ ] CI on the pull request is green.
