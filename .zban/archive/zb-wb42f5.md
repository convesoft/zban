---
title: Build zban with Blood 0.0.25
status: done
type: task
parent: zb-kwegj8
created_at: 2026-12-27T11:08:09Z
closed_at: 2026-12-27T11:17:51Z
---

Blood 0.0.25 is a patch release cut from 0.0.24. It fixes a false `view_escapes` refusal, slow checks and a capability fault, and names no breaking change. `src/package.blood` pins one exact release (ADR-BLOOD-BINARY).

## Done when

- [x] `package.blood`, the lock file, the checksums in `.github/actions/install-blood` and the README name 0.0.25.
- [x] `dev checks`, `dev verify cli` and `dev verify guards` pass.
- [x] Workarounds that 0.0.24 needed and 0.0.25 does not are gone, or none exist.

## Notes

- The 0.0.25 packages that zban uses are unchanged: `blood pkg update` gives new commits with the same content hashes.
- The installed Mara has a grammar for Blood 0.0.24 only. Keep it unless Mara supports a later one.
- Found no comment in `src/` or `scripts/` that names a workaround for 0.0.24.
- `package.blood` and the install action are sensitive paths, so the review is `thermo-nuclear-review`. No CI job runs on macOS for pull requests.

## Summary of Changes

zban builds with Blood 0.0.25. Only the pin, the lock file, the checksums of the install action and the README changed, no source.

- `dev checks` passed: 281 test results, 32 contracts, 0 problems.
- `dev verify cli`: 363 of 462 cases match and 99 differ as accepted, as before.
- `dev verify guards`: all 47 broken guards were caught.
- An independent review of 21dc818 found no defect.
- CI on the pull request covers the static Linux builds. macOS is untested until the next release run.
