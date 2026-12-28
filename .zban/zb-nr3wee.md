---
title: Run the tests on macOS before the dry run of a release
status: todo
type: task
priority: low
discovered_from: zb-9rmrxz
created_at: 2026-12-28T11:19:25Z
---

The tests run on macOS only in `release.yml`. The job `test-macos` in `ci.yml` is off, and `targets.yml` leaves out both macOS targets, each because no macOS runner was available. So a test from #177 that failed on macOS showed up only in the dry run of 2.0.0-rc.6 (zb-9rmrxz), and the release had to wait for a fix.

`release.yml` got a `macos-15` runner in each of its runs on 2026-12-28, so the reason may be gone. Before that, macOS jobs were cancelled or waited for a long time (zb-j6z3c9, zb-j2br0w). `targets.yml` runs after a merge, so a slow runner there would hold up no pull request. `main` requires `test-macos`, so turning that one on would.

## Done when

- [ ] The tests run on macOS after a merge to `main` that changes `src/` or `tests/`, or the reason against it is recorded here.
- [ ] A failure there is visible without starting `release.yml`.
- [ ] `AGENTS.md` and the comments in the workflows say what runs on macOS.
