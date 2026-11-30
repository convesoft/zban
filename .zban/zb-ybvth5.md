---
title: "zban 1.0.0-rc.2: audit fixes, contract corrections and test structure"
status: todo
type: epic
priority: high
tags:
  - release-1-0-rc2
created_at: 2026-11-30T15:47:06Z
---

Milestone epic for the second release candidate of 1.0.0. It groups the bugs and the structural debt that the architecture audit found after milestone zb-v90b0k, the follow-ups that the 1.0.0-rc.1 reviews filed, the license notices of the release archives, and two additions to the write path borrowed from Mara.

The maintainer chose on 2026-11-30 to ship it as `1.0.0-rc.2`, not as `1.0.0`: several of its issues change which error a request gets, so it deserves another trial round.

The `blocked_by` edges between the children order the work so that two issues that edit the same source file are never ready at the same time: the validation and relation fixes and the write path first, then the shared inventories and the removal of repeated work, then the shared test helpers and the split of the test files.

## Done when

- [ ] All child issues are closed
- [ ] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `zban check` reports no errors

Not part of this epic, and left to the maintainer: the version bump to `1.0.0-rc.2`, the tag and the release.
