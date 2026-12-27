---
title: Build the static Linux programs after each merge, not on pull requests
status: done
type: task
blocked_by:
  - zb-m318kj
created_at: 2026-12-27T11:28:03Z
closed_at: 2026-12-27T11:45:15Z
---

`targets.yml` builds and tests the static Linux programs on pull requests, but auto-merge does not wait for it, so agents hold back auto-merge by hand. It also does not run on `main`, so two changes that break the build only together stay unnoticed until the next release.

The user decided on 2026-12-27: tests run on the pull request, and the static builds after the merge. `ci.yml` stays as it is. A broken build cannot ship, because the dry run and the release build and test every target again.

## Tasks

- [x] `targets.yml` runs on a push to `main` with the present path filter, and by hand (`workflow_dispatch`). It no longer runs on pull requests.
- [x] Runs on `main` do not cancel each other, so that a failure points to its commit.
- [x] AGENTS.md: auto-merge needs no wait for these builds. Nobody waits for the run on `main` either. A failure there stops no other work and needs no revert. It is fixed in a pull request of its own.
- [x] AGENTS.md: before the merge of another Blood release or of a change to `scripts/build-release.sh`, run the workflow by hand on the branch, because the tests of the pull request do not cover these.
- [x] The comments in `targets.yml` and `ci.yml`, ADR-BLOOD-BINARY and ADR-REFERENCE-CHECK still hold, or are corrected.
- [x] After the merge, the run on `main` passes.

## Notes

- `.github/workflows/` is a sensitive path, so the review is `thermo-nuclear-review`.
- Merge zb-m318kj first. It lints the workflows and also edits AGENTS.md.
- Rejected: one required check that includes these builds, as Mara has. It makes every pull request wait for builds that seldom fail when the tests pass.
- The required checks of `main` stay as they are.

- The user plans a webhook that starts work in T3 Code when a run on `main` fails (2026-12-27). It is not part of this issue. Until then, GitHub reports a failure only by its usual notifications.

## Results before the merge

- `targets.yml` starts on a push to `main` with the same nine paths, and on `workflow_dispatch`.
- The filter means the same for a push. GitHub compares a push with the commit before it and a pull request with its merge base. A squash merge is one commit, so both list the files of the pull request.
- The workflow has no `concurrency` any more. Rejected: a group per branch with `cancel-in-progress: false`, because GitHub still cancels a waiting run when a newer one joins the group.
- The comments in `ci.yml`, ADR-BLOOD-BINARY and ADR-REFERENCE-CHECK still hold: none says when the static builds run. The header of `targets.yml` now does.
- `scripts/lint-workflows.sh` and `dev checks` pass. The changed workflow has not run: that needs the merge.
- Open: the run on `main` after the merge.

## Summary of Changes

- #149 (3e22260): `targets.yml` runs on a push to `main` and by hand, and no longer on pull requests. The results above hold the details and the rejected concurrency group.
- The merge started [the first run on `main`](https://github.com/convesoft/zban/actions/runs/52103125559), and both builds passed.
- Checks: `dev checks`, `scripts/lint-workflows.sh` and the independent `thermo-nuclear-review` passed on #149.
- Not run: `workflow_dispatch`. The next Blood release or change to `scripts/build-release.sh` uses it first.
