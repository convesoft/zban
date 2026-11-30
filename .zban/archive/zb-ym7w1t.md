---
title: Close VER-CHECK gaps for interrupted-write temporary files and findings on moved files
status: done
type: task
parent: zb-ybvth5
blocked_by:
  - zb-kjnq43
discovered_from: zb-a76tqw
created_at: 2026-11-22T13:03:10Z
closed_at: 2026-11-30T18:38:01Z
---

Two gaps between `VER-CHECK` and its tests, both older than zb-a76tqw and found in its review.

- The temporary file of a real interrupted write is checked only through the library (`src/store.rs`, test near line 769). The CLI test in `tests/check.rs` (near line 474, `fix_moves_only_misplaced_files_and_deletes_only_temporary_files`) uses a handwritten `.zban-*.tmp` file instead, so the binary is never shown to report a file left behind by a real interrupted write.
- `VER-CHECK` says `zban check --fix` leaves every other finding "untouched", but when it moves a misplaced issue that also has an unresolved finding, the finding is still reported, now at the moved path. Either the item should say that findings on a moved file follow it, or the behaviour should change; decide which in Mara first.

## Tasks

- [x] Cover the temporary file of a real interrupted write through the binary, or record in `VER-CHECK` why the library check suffices
- [x] Reconcile `VER-CHECK`'s "untouched" with findings reported at a moved file's new path, in Mara, and test the result

Note of 2026-11-30: zb-kjnq43 adds a debug-build pause point to the write path. Use it for the first task: stop the real binary after it has written its temporary file, end that process, and run `zban check` and `zban check --fix` against what it left behind.

## Summary of Changes

- New `tests/check_fix.rs`, through the real binary. In debug builds, a `create` and an `update` are each stopped at the pause point of `ADR-DEBUG-PAUSE-POINT` (one pause directory per writer) and killed there. `zban check --json` then reports exactly their two temporary files as `temporary_file` warnings and exits 0; `zban check --fix` deletes exactly them, leaves the issue files and two lookalike files byte for byte, and the project checks clean. The MCP `check_issues` tool returns the CLI's JSON for the same project and its `fix` does the same repair.
- A misplaced file with other findings (one in each direction, plus an unmoved file with a finding as control): after `--fix`, every finding but `misplaced` is still reported with the same severity, code and message, at the moved file's new path, and a second check reports the same.
- `VER-CHECK` now says that `--fix` leaves every other file untouched, that every other finding stays as it was and is reported at the new path of a file it moves, and that a real `zban` process killed at the pause point during a `create` or an `update` leaves a temporary file that `zban check` and `check_issues` report and `--fix` deletes exactly.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass), `pnpm mara project fix`, `pnpm mara schema validate` and `pnpm mara project validate` (0 errors, 0 warnings), `zban check` (no problems).

## Decisions made

- A finding on a file that `--fix` moves follows the file: it is still reported, at the new path, and is otherwise unchanged. The behaviour stays, as `REQ-CHECK` says every other finding is left for a human or agent to edit; recorded in `VER-CHECK`. `DES-CHECK` does not say "untouched", so it is unchanged.
- `VER-CHECK` names `check_issues` for interrupted-write leftovers, because `VER-SURFACE-PARITY` names the check flow among the MCP tools.
