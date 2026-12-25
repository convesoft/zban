---
title: Adopt set-up-project-commands and register the commands in t3.json
status: done
type: task
created_at: 2026-12-25T15:08:08Z
closed_at: 2026-12-25T15:09:31Z
---

Agents and skills look up the project's commands in the root `t3.json`, which zban lacks. Register the commands CI already runs and describe them in AGENTS.md.

## Done when

- [x] `t3.json` registers `test`, `check` and `check:assumptions`.
- [x] Each command ran from a clean checkout, and AGENTS.md records its duration, tools and test count.

## Summary of Changes

Registered `test`, `check` and `check:assumptions` in `t3.json`, added the two `package.json` scripts behind them and queued `pnpm check` in `.berth.toml`. AGENTS.md describes them under Commands.

In a fresh clone with an empty build directory, `test` passed 228 tests in 12 s, `check` passed in 7 s and `check:assumptions` in under 1 s. `check` failed on a formatting error and on a Clippy warning. `check:assumptions` failed on a broken Mara link and on an invalid issue status.

Ruled out: the Nx targets, because the registered commands should be the ones CI runs; cargo-nextest, which the project does not use; and `test:files`, `test:regression`, `test:affected`, `verify:*` and `benchmark:*`, because the project has no such command.
