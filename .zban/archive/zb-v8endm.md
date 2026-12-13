---
title: Migrate zban to the four-flavour Mara template
status: done
type: task
created_at: 2026-12-13T16:43:26Z
closed_at: 2026-12-13T16:53:48Z
---

Keep the public guide and trace each contract to its checks. Preserve GOAL-SMALL-TOOL, ADR-SMALL-SCOPE, REQ-NO-GIT and ADR-DEPENDENCIES.

## Done when

- [x] Inventory the current items and bytes, then replace the engineering schema and prune the docs.
- [x] Link contracts to Rust declarations and checks. Update the contributor instructions.
- [x] Run Mara validation and views, zban check, Cargo formatting, Clippy and tests.
- [x] Propose triage for the 18 open issues and verify that their files are unchanged.

## Summary of Changes

Replaced the engineering template with four item types. Kept all 45 surviving IDs and anchors, including GOAL-SMALL-TOOL, ADR-SMALL-SCOPE, REQ-NO-GIT and ADR-DEPENDENCIES. The guide and contracts now take 44,317 bytes, down from 156,937. Linked checks directly instead of retaining a second description of each test. No enforcement waivers were needed.

pnpm mara --no-daemon project fix, schema validate and project validate passed with zero errors. The enforcement-map view showed checks for all 19 requirements. Checked file-grounding for src/relations.rs and grounding for REQ-READY. Removing three checks in a scratch copy triggered all three corresponding enforcement errors.

zban check, cargo fmt --all -- --check, cargo clippy --all-targets -- -D warnings and cargo test passed. The same 211 tests passed before and after. The local npm pack contained all seven pages. Prepared triage for 18 issues and verified their original SHA-256 checksums.
