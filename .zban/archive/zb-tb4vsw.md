---
title: Run dev verify guards in CI after a merge
status: done
type: task
created_at: 2026-12-28T08:53:11Z
closed_at: 2026-12-28T08:57:29Z
---

`dev verify guards` shows that the tests notice each missing guard against lost or partial writes (ADR-GUARD-CHECK). It runs only when someone remembers it. No reason for leaving it out of CI is recorded.

## Tasks

- [x] Measure the time on a runner of GitHub, whole and split
- [x] Add a workflow that runs it after a merge to `main` that can change its result, and by hand. No pull request waits for it.
- [x] Update ADR-GUARD-CHECK and `AGENTS.md`

## Done when

- [x] The jobs passed on a runner, and together ran all guards, each once
- [x] `scripts/lint-workflows.sh` and `dev checks` pass
- [x] CI is green on the pull request

## Summary of Changes

- `guards.yml` runs `dev verify guards` in four jobs after a merge to `main` that changes `src/`, the script, `scripts/blood`, `dev.toml`, the packages of pnpm, `.github/actions/` or the workflow.
- `scripts/verify-guards.mjs` also takes `PART/PARTS`, such as `2/4`. The workflow takes the number of parts from the number of its jobs.
- ADR-GUARD-CHECK, `AGENTS.md` and the comments in both files describe it.

Measured on `ubuntu-24.04`, with a temporary trigger for the branch: one job took 2 min 45 s (run 52260658864). Four jobs took 1 min 24 s (run 52261011770) and caught 47 guards, each once.

Checks: `scripts/lint-workflows.sh`, `dev checks` and the runs above passed. CI on the pull request covers the last item.

Ruled out:

- Splitting by patterns of descriptions. A guard with a new kind of name could be in no part.
- Writing `1/4` to `4/4` in the workflow. A change of only some of them would skip guards.
- Running on pull requests. ADR-GUARD-CHECK asks for a run by hand after a change to `src/files.blood`.
