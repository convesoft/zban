---
title: "zban 1.0.0-rc.2: audit fixes, contract corrections and test structure"
status: done
type: epic
priority: high
tags:
  - release-1-0-rc2
created_at: 2026-11-30T15:47:06Z
closed_at: 2026-12-01T11:52:48Z
---

Milestone epic for the second release candidate of 1.0.0. It groups the bugs and the structural debt that the architecture audit found after milestone zb-v90b0k, the follow-ups that the 1.0.0-rc.1 reviews filed, the license notices of the release archives, and two additions to the write path borrowed from Mara.

The maintainer chose on 2026-11-30 to ship it as `1.0.0-rc.2`, not as `1.0.0`: several of its issues change which error a request gets, so it deserves another trial round.

The `blocked_by` edges between the children order the work so that two issues that edit the same source file are never ready at the same time: the validation and relation fixes and the write path first, then the shared inventories and the removal of repeated work, then the shared test helpers and the split of the test files.

## Done when

- [x] All child issues are closed
- [x] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

Not part of this epic, and left to the maintainer: the version bump to `1.0.0-rc.2`, the tag and the release.

## Summary of Changes

All 17 child issues are closed and merged to `main` through pull requests #65 to #84. The orchestrator ran the checks above on `main` at 54b2b94 on 2026-12-01: `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors and 0 warnings, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, and `zban check` reports no problems. The decisions made on the maintainer's behalf are listed in zb-w9383v; three questions wait on the maintainer, provisionally answered: zb-cm808e, zb-frbvjb and zb-8b8mtf. Left to the maintainer: the version bump to `1.0.0-rc.2`, the tag and the release.
