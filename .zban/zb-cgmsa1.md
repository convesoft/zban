---
title: Let auto-merge wait for every check, the static Linux builds included
status: todo
type: task
blocked_by:
  - zb-m318kj
created_at: 2026-12-27T11:28:03Z
---

Auto-merge waits only for the checks that the rules of `main` name. The static Linux builds of `targets.yml` are not among them, because they run only when certain files change, and a required check that never starts blocks a pull request forever. So agents hold back auto-merge by hand. A skipped job also counts as passed, which is how the macOS test is "green" today.

## Tasks

- [ ] One job, `Checks`, needs every job of a pull request, runs with `if: always()` and passes only if each of them succeeded. A cancelled or failed job fails it.
- [ ] The static Linux builds for x86_64 and arm64 are among them, so they move into `ci.yml` or are called from there. If they are left out for some changes, such as `.zban/` only, `Checks` proves that this was the reason and does not accept any skipped job.
- [ ] The macOS test stays off for now. It is not a need of `Checks` until it runs, and a comment says how to turn it on.
- [ ] Shown to work on the pull request: a deliberate failure in one build fails `Checks`.
- [ ] After the merge: `Checks` is the only required check of `main`, in place of the four names. The user allowed this change of the settings on 2026-12-27. Change the settings only once `Checks` is on `main`, because a required check that does not exist blocks every pull request. Update pull requests that are open then, so that they run it.
- [ ] AGENTS.md no longer asks to wait for these builds by hand.

## Notes

- See `checks-x64` in `.github/workflows/ci.yml` of `convesoft/mara`.
- `.github/workflows/` is a sensitive path, so the review is `thermo-nuclear-review`.
- Merge zb-m318kj first. It also edits `ci.yml`.
