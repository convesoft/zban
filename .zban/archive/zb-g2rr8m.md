---
title: Move to dev 0.5.1
status: done
type: task
created_at: 2026-12-28T10:45:05Z
closed_at: 2026-12-28T10:45:11Z
---

CI, releases and local work use `@convesoft/dev` and `@convesoft/dev-npm` 0.5.1 instead of 0.5.0. Its only change is that `--changed` passes its base commit in `DEV_BASE`, and that no `env` may declare that variable.

- [x] Pin 0.5.1 in `package.json`, `pnpm-lock.yaml` and `pnpm-workspace.yaml`
- [x] Compare `dev.toml` and `AGENTS.md` with the skill `set-up-project-commands` for 0.5.1

## Done when

- [x] `dev doctor` and `dev checks` pass with 0.5.1
- [x] CI is green on the pull request

## Summary of Changes

- `package.json`, `pnpm-lock.yaml` and `pnpm-workspace.yaml` pin 0.5.1.
- `dev.toml` and `AGENTS.md` stay as they are. zban has no variant `affected`, calls nothing with `--changed` and declares no `env`, so `DEV_BASE` changes nothing here. `AGENTS.md` still asks for 0.5.0 or later, because `dev.toml` needs nothing of 0.5.1.
- Checks: `dev doctor` and `dev checks` passed with 0.5.1. CI on the pull request covers the last item.

No approach was tried and ruled out.
