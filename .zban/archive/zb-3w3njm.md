---
title: Allow the repository round-trip test to run with all issues archived
status: done
type: bug
discovered_from: zb-r2nnaz
created_at: 2026-12-14T20:34:07Z
closed_at: 2026-12-14T20:34:56Z
---

Closing the last draft in #100 left no active files. The repository test failed on 560b10d before it could exercise REQ-PRESERVE-CONTENT.

## Done when

- [x] Verify a nonempty repository corpus byte for byte even if every issue is archived.
- [x] Check active and archived paths explicitly in the fixed examples under ADR-MERGE-FRIENDLY-FORMAT.
- [x] Run the suite with the issue archived and confirm the backlog is empty.

## Summary of Changes

The repository test still requires a nonempty collection, rejects file problems and compares every rewritten file byte for byte. The canonical examples now check the active file alongside the existing archived file assertion. No production code or Mara contract changed.

At 560b10d the test failed because it expected an active issue. With the fix, all 15 issue-file tests passed with this issue open. In a separate copy with this issue archived, `zban list --json` returned no issues and `cargo test --locked` passed all 224 tests. Both Mara validations, `zban check`, `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings` passed. Pull request CI covers macOS and the minimum Rust version.
