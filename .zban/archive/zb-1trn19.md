---
title: Show the matching body line in issue search results
status: done
type: feature
created_at: 2026-12-15T12:53:29Z
closed_at: 2026-12-15T13:27:33Z
---

Help readers judge why an issue matched without opening each result. Keep the existing search inputs and preserve REQ-SURFACE-PARITY.

## Done when

- [x] Ground the change and document the CLI and MCP contracts in REQ-LIST-FILTERS and REQ-JSON-OUTPUT.
- [x] Implement one bounded body excerpt in the shared list operation and render it in human output.
- [x] Verify Unicode windows, omissions, and open and archived results with unit, CLI, and MCP tests.
- [x] Run Mara, zban and Rust checks, review the diff, and resolve findings.
- [x] Set zban to 1.0.0 with the search change and verify the binary and npm package versions under ADR-NPM-DISTRIBUTION.

## Summary of Changes

Added the first matching body line to human list output, CLI JSON and MCP list_issues. Updated REQ-LIST-FILTERS and REQ-JSON-OUTPUT. The shared result keeps REQ-SURFACE-PARITY. MatchField has only Body because title-only hits already show the title.

Kept the line scan for single-line searches and verified that literal multiline searches still match. Lowercase offsets cannot index the source text because İ expands. The 140-character window maps matches back to the original characters. Review caught a blank excerpt on whitespace-only lines. A failing CLI test reproduced it and passed after the fix preserved the row and omitted the empty excerpt.

All checks passed after review. `pnpm mara --no-daemon project fix` found nothing to fix. `pnpm mara --no-daemon schema validate` and `pnpm mara --no-daemon project validate` returned zero errors and warnings. `zban check` found no problems. `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings` passed. `cargo test` passed all 228 tests, including the real CLI and MCP stdio tests.

The maintainer chose 1.0.0 for this change in place of another release candidate. `pnpm nx release version 1.0.0` changed only the zban version in Cargo.toml and Cargo.lock. All checks above passed again. After `cargo build --locked`, `target/debug/zban --version` printed `zban 1.0.0`. `npm pack` produced the 1.0.0 dispatcher with all four platform dependencies pinned to 1.0.0 and both updated guides. The release workflow on the pull request covers platform builds and smoke tests. Tagging and publication are separate.
