---
title: Run dev verify guards in CI after a merge
status: in-progress
type: task
created_at: 2026-12-28T08:53:11Z
---

`dev verify guards` shows that the tests notice each missing guard against lost or partial writes (ADR-GUARD-CHECK). It runs only when someone remembers it. No reason for leaving it out of CI is recorded.

## Tasks

- [ ] Measure the time on a runner of GitHub, whole and split
- [ ] Add a workflow that runs it after a merge to `main` that can change its result, and by hand. No pull request waits for it.
- [ ] Update ADR-GUARD-CHECK and `AGENTS.md`

## Done when

- [ ] The jobs passed on a runner, and together ran all guards, each once
- [ ] `scripts/lint-workflows.sh` and `dev checks` pass
- [ ] CI is green on the pull request
