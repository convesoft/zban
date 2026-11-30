---
title: "Self-parented issue: child_counts counts itself and mutation results can be stale"
status: done
type: bug
priority: low
parent: zb-ybvth5
blocked_by:
  - zb-32nknc
discovered_from: zb-y2kwfz
created_at: 2026-11-22T13:27:04Z
closed_at: 2026-11-30T18:25:47Z
---

A hand-edited issue file can name its own ID as `parent`; the CLI and MCP refuse to create such a reference, and `zban check` is the place that reports it. For such an issue, `child_counts` (`DES-CLI`) counts the issue as its own child in `show` and `list`, while the close guard (`open_children`, `DES-LIFECYCLE`) skips it.

The result of an update that closes such an issue or clears its parent is built from the graph loaded before the write (`update` in `src/operations.rs`, the `view_of` call), so its `child_counts` can carry the count from before the update.

Found while reviewing zb-y2kwfz. Exotic: it needs a hand edit that the tools refuse.

- [x] Decide whether `child_counts` should skip an issue that names itself as parent, matching the close guard
- [x] Make mutation results report counts that match the written state, with a test through the real binary

## Summary of Changes

- `child_counts` (`Graph::new`, `src/relations.rs`) skips an issue that names itself as parent, as the close guard `open_children` (`src/lifecycle.rs`) does; the two stay separate functions. `show`'s `children` and `list --parent` still list what the files say. Recorded in `DES-CLI` and `DES-LIFECYCLE`.
- `update` (`src/operations.rs`) builds its result from the loaded files with the written files put in their place, so the result is the written state without a second load. With the first fix, the counts of an updated issue no longer depend on the issue itself, but readiness still could: reopening an issue that names itself as blocker returned `ready: true` while `show` said `blocked_by:<itself>`. `create` needs no change: the written state differs from the loaded one only by the new file, and its view already counts any reference to the new ID. `delete` returns the issue as it was, by design. Recorded in `DES-CLI`.
- New `tests/self_reference.rs` (`VER-CLI`, extended): through the real binary and the MCP server, `list` and `show` leave a self-parented issue out of its own `child_counts`; closing, reopening and detaching it, creating a child under it, and reopening and closing a self-blocked issue each return exactly the issue that a following `show` returns. Each test fails without its fix (checked by reverting each fix in turn).

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass), `pnpm mara project fix`, `pnpm mara schema validate` and `pnpm mara project validate` (0 errors, 0 warnings), `zban check`.

## Decisions made

- `child_counts` does not count an issue as its own child, matching the close guard, so a self-reference does not make the count disagree with the close guard; `zban check` stays the place that reports the self-reference (`DES-CLI`, `DES-LIFECYCLE`). `DES-CLI` now names this as the one difference between `child_counts` and `show`'s `children` / `list --all --parent`, which keep listing what the files say.
- A mutation's result is the issue as the project stands after the write, so its `child_counts` and readiness are those a following `show` reports (`DES-CLI`); `update` gets it by substituting the written files, not by loading again.

Discovered: zb-qks88w (removing a self-related link writes, then fails with `conflict`; a separate code path).
