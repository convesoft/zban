---
title: Release and check zban with dev, without Nx and Berth
status: done
type: task
created_at: 2026-12-27T14:28:31Z
closed_at: 2026-12-27T14:42:11Z
---

zban builds, tests, checks and releases through `dev` 0.4.0, in CI too. Nx and Berth leave the repository. The user agreed to this plan on 2026-12-27.

Nx only computes the version and writes the release notes. The npm part is a script in `release.yml`. `dev release` does the first, `@convesoft/dev-npm` the second. `dev` has its own queue, so `.berth.toml` has no effect any more.

Different for the user: the tag comes before npm, the version decides the dist-tag, and the notes also list tests, chores and documentation.

What stays: the file name `release.yml` and the environment `npm`, which the Trusted Publishers name, the approval of each release, the archive names and the packages.

## Tasks

- [x] `dev.toml` has `[release]`, and `scripts/version.mjs` can write the version from the command line.
- [x] `release.yml` publishes with `dev release publish`, without a cache. The input `dist_tag` is gone.
- [x] `scripts/prepare-release.sh` lets a stopped release go on.
- [x] `ci.yml` and `targets.yml` run the tasks of `dev.toml` with a pinned, cached `dev`.
- [x] The files, packages and settings of Nx and Berth are gone.
- [x] ADR-NPM-DISTRIBUTION, README.md and AGENTS.md describe the new way.

## Done when

- [x] `dev checks` and `scripts/lint-workflows.sh` pass.
- [x] `dev release plan` and `plan --pre rc` give 2.0.0 and 2.0.0-rc.4.
- [x] A dry run of `release.yml` passes on a `release/*` branch.
- [x] An independent review of the pushed commit has no open findings.
- [x] CI on the pull request is green.

## Summary of Changes

`dev.toml` declares the release, and `release.yml` runs `dev release publish`. It pushes the tag, publishes through `@convesoft/dev-npm` and creates the GitHub release last. CI runs the tasks of `dev.toml` with the programs that `pnpm-lock.yaml` pins. Nx and `.berth.toml` are gone. Changed item: ADR-NPM-DISTRIBUTION.

Checks:

- `dev checks` (165 and 127 tests, 32 contracts) and `scripts/lint-workflows.sh` pass.
- `dev release plan` gives 2.0.0, and 2.0.0-rc.4 with `--pre rc`.
- The dry run of `release.yml` passed for b6bc295 with the version 2.0.0-rc.4 (https://github.com/convesoft/zban/actions/runs/52123932639). It used a temporary branch, because npm already has rc.3.
- `targets.yml` passed for ab20d12.
- Three independent reviews. The first two had two small findings each, all fixed. The third, of b6bc295, had none.
- CI on the pull request covers the last commit.

Not run: the job `publish`, and `dev release publish --dry-run`, which works only on `main`.

Ruled out:

- `dev` in the macOS builds, because it runs only on Linux.
- One pattern `dist/zban-*.tar.gz` for the archives, because it also fits when one is missing.
- A second pattern for versions in `prepare-release.sh`. `scripts/version.mjs` checks them alone.
