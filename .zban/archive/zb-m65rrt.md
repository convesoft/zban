---
title: Explain recovery after partial writes in the CLI and MCP guides
status: done
type: bug
discovered_from: zb-w9383v
created_at: 2026-12-13T19:44:33Z
closed_at: 2026-12-13T19:46:42Z
---

The CLI reference and the MCP update_issue description promise that an update applies in full or writes nothing. A disk error can leave some edits on disk. Neither guide explains how to recover, so an agent could repeat an append. See REQ-AGENT-GUIDE, REQ-BODY-EDITS, REQ-NO-LOST-UPDATES and ADR-WRITE-LOCK.

## Done when

- [x] Both guides distinguish rejected edits and pre-write conflicts from errors reporting saved changes.
- [x] Both guides tell agents to inspect saved changes, apply only missing edits and repair misplaced files without repeating the command.
- [x] Verify both renderings, their size limits and existing coverage. Leave the write path and debug pause unchanged.
- [x] Run Mara, zban and Rust checks locally. CI covers the pull request.

## Summary of Changes

Removed the promise that all writes succeed together from the CLI reference and the MCP update_issue description. Both guides now distinguish validation failures and conflicts from errors that list saved changes. Agents can inspect the files, apply only missing edits and move misplaced files without repeating an append.

The existing guarantees in REQ-BODY-EDITS, REQ-NO-LOST-UPDATES and ADR-WRITE-LOCK already cover this case. Kept the write path and debug pause unchanged. Shortened instructions in the shared template to fit the MCP budget. Updated both REQ-AGENT-GUIDE snapshots so the existing tests check the full text.

The live CLI and MCP guides match their snapshots. The CLI uses 103 lines. MCP uses 83 lines and 3,790 of 3,800 characters. A live `tools/list` comparison confirmed that `update_issue` now warns against repeating saved changes.

Passed `cargo test --test prime --test mcp`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (224 passed), `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate` and `zban check`. Pull request CI covers formatting, Clippy, Linux and macOS tests, minimum Rust and Mara validation. CI runs on each revision.
