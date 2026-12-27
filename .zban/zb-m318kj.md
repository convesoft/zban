---
title: Lint the workflows in CI
status: todo
type: task
priority: low
discovered_from: zb-yfsv2w
created_at: 2026-12-25T16:28:53Z
---

CI does not check its own workflow files. The release fixes #37 and #62 were in code that pull requests do not exercise. The dry run of a release caught the fault behind #62, and actionlint passes that broken workflow, so linting complements the dry run and does not replace it.

## Done when

- [ ] CI runs a pinned actionlint on `.github/workflows/` for pull requests, inside a job that `main` already requires.
- [ ] The check is shown to fail on a deliberate fault.

## Notes

- `.github/workflows/` is a sensitive path, so the review is `thermo-nuclear-review`.
- The last child of zb-exzx6g also edits `ci.yml`. Merge this one first, or rebase.
- Dropped on 2026-12-27: a scan of the dependencies for known vulnerabilities. `Cargo.lock` belongs to the tests only and goes with zb-exzx6g. zban itself uses only packages of the pinned Blood release (ADR-BLOOD-DEPENDENCIES).
