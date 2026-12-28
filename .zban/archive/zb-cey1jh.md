---
title: Move to dev 0.5.0
status: done
type: task
created_at: 2026-12-28T08:15:49Z
closed_at: 2026-12-28T08:18:18Z
---

CI, releases and local work use `@convesoft/dev` and `@convesoft/dev-npm` 0.5.0 instead of 0.4.1, and `dev checks` stays as reliable as before.

dev 0.5.0 runs the steps of one call side by side. The order in the `needs` of a group no longer keeps them apart, and `test` and `verify contracts` both write `src/out/zban-debug` and the stores of `scripts/blood`.

## Tasks

- [x] Pin 0.5.0 in `package.json`, `pnpm-lock.yaml` and `pnpm-workspace.yaml`
- [x] Keep steps that write the same files apart in `dev.toml`
- [x] Compare each `dev` call of `release.yml` and `[release]` with the documentation of 0.5.0
- [x] Update `AGENTS.md`

## Done when

- [x] `dev checks` passes several times in a row with 0.5.0, also from a clean build
- [x] No two steps that write the same files can overlap
- [x] The test counts are the same as with 0.4.1 (171 and 127)
- [x] CI is green on the pull request

## Summary of Changes

- `package.json`, `pnpm-lock.yaml` and `pnpm-workspace.yaml` pin 0.5.0.
- In `dev.toml`, `verify contracts` needs `test`, and `test` needs `check`. All three write the Blood stores of the checkout, and `test` and `verify contracts` also write `src/out/zban-debug`. Only `check --variant assumptions` runs beside them, because it only reads.
- `release.yml` and `[release]` stay as they are. With 0.5.0, `dev npm pack`, `dev npm publish --dry-run`, `dev release publish --dry-run`, `dev npm check` and `dev npm verify` all pass on the published files of 2.0.0-rc.5.
- Checks: `dev checks` with 0.5.0, twice from a clean build and three times after it, each with 171 and 127 tests, as with 0.4.1. CI on the pull request covers the last item.

Ruled out:

- Leaving `check` beside the tests. In a scratch copy with an empty store, Blood stopped the check with `source was superseded by a newer owner`.
- Dropping `test` from `checks`, because `verify contracts` runs the same tests. That removes a check, which this move does not need.
