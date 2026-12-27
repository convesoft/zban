---
title: Keep release candidates away from latest and run dry runs without approval
status: todo
type: task
priority: high
created_at: 2026-12-27T11:28:03Z
---

Two gaps of `release.yml` that Mara's release workflow closes. `dist_tag` defaults to `latest`, and nothing stops a release candidate from going there, so one forgotten input would give it to every user. And the dry run shares the job `publish` with the real release, so it waits for the approval of the environment `npm` although it publishes nothing.

## Tasks

- [ ] `dist_tag` defaults to `next`. A version with a prerelease part is refused under `latest`, in `prepare`, before anything is built.
- [ ] A real release runs only from `main`. A dry run may still run from `release/*`.
- [ ] The dry run is a job of its own without an environment and without the permissions `contents: write` and `id-token: write`. The real release keeps the environment `npm` in `release.yml`, because npm's trusted publishing names both.
- [ ] The refusals are shown to work: the checks of `prepare` run with a prerelease under `latest`, and with a real release from a branch other than `main`.
- [ ] The release steps in the README, ADR-NPM-DISTRIBUTION and AGENTS.md match.
- [ ] After the merge: the environment `npm` accepts deployments from `main` only. The user allowed this change of the settings on 2026-12-27.

## Notes

- See `prepare` and `.github/scripts/release-prepare.sh` in `convesoft/mara`.
- `.github/workflows/` is a sensitive path, so the review is `thermo-nuclear-review`.
- Dispatch nothing without the user. The next release shows the whole workflow.
