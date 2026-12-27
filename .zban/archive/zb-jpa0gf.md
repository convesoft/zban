---
title: Keep release candidates away from latest and run dry runs without approval
status: done
type: task
priority: high
created_at: 2026-12-27T11:28:03Z
closed_at: 2026-12-27T11:38:43Z
---

Two gaps of `release.yml` that Mara's release workflow closes. `dist_tag` defaults to `latest`, and nothing stops a release candidate from going there, so one forgotten input would give it to every user. And the dry run shares the job `publish` with the real release, so it waits for the approval of the environment `npm` although it publishes nothing.

## Tasks

- [x] `dist_tag` defaults to `next`. A version with a prerelease part is refused under `latest`, in `prepare`, before anything is built.
- [x] A real release runs only from `main`. A dry run may still run from `release/*`.
- [x] The dry run is a job of its own without an environment and without the permissions `contents: write` and `id-token: write`. The real release keeps the environment `npm` in `release.yml`, because npm's trusted publishing names both.
- [x] The refusals are shown to work: the checks of `prepare` run with a prerelease under `latest`, and with a real release from a branch other than `main`.
- [x] The release steps in the README, ADR-NPM-DISTRIBUTION and AGENTS.md match.
- [x] After the merge: the environment `npm` accepts deployments from `main` only. The user allowed this change of the settings on 2026-12-27.

## Notes

- See `prepare` and `.github/scripts/release-prepare.sh` in `convesoft/mara`.
- `.github/workflows/` is a sensitive path, so the review is `thermo-nuclear-review`.
- Dispatch nothing without the user. The next release shows the whole workflow.

## Results before the merge

- `dist_tag` defaults to `next`. `prepare` calls the new `scripts/prepare-release.sh`, which holds all its checks. The two old steps are gone.
- The job `publish` is split. `dry-run` has no environment and only `contents: read`. `publish` keeps the environment `npm`, `contents: write` and `id-token: write`. Each needs `prepare` and `build`, and none needs the other, so the skipped one skips nothing else. Both share their first steps through YAML anchors, as `ci.yml` does.
- The step of `prepare`, taken from the workflow file, ran in a scratch clone with changed versions. Refused: 9.9.9-rc.1 under `latest` (from `main`, real and dry, and from `release/*`), 9.9.9 and 9.9.9-rc.1 as a real release from `release/*`, an empty `dry_run` from `release/*`, any run from another branch or a tag, the tagged 2.0.0-rc.2, an invalid dist-tag and an invalid version. Passed: 9.9.9-rc.1 under `next` and 9.9.9 under `latest` as real releases from `main`, and dry runs of both from `release/*`.
- `npm publish --dry-run` of the packed main package passes without a login. The preview of the release notes needs a token. In the source of Nx 24.0.6 a dry run only reads the release, and neither tags nor pushes. This was not run with a read-only token.
- Not run: `release.yml` itself. The dry run before the next release shows that it starts without an approval.
- Ruled out: a dry run as a step before each real release, as in Mara. It would add a job without a new check, because a release run builds and tests everything itself. zb-nq95mv covers the reuse of a dry run.
- Open: the last task, which follows the merge.

## Summary of Changes

- #147 (041e560): release candidates cannot go to `latest`, a real release runs only from `main`, and a dry run is a job of its own without an approval. The results above list the cases that ran.
- Settings, changed after the merge: the environment `npm` accepts deployments from `main` only. The GitHub API lists `main` as its only branch and still requires the user's approval.
- Checks: `dev checks`, `scripts/lint-workflows.sh` and the independent `thermo-nuclear-review` passed on #147.
- Not run: `release.yml`. The next dry run and release are its first real test.
