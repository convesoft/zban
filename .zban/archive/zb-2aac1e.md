---
title: Fail update --remove-related when the link may be stored on a damaged issue
status: done
type: bug
tags:
  - audit
parent: zb-ybvth5
blocked_by:
  - zb-mpddza
created_at: 2026-11-22T14:28:49Z
closed_at: 2026-11-30T17:25:06Z
---

Found by the architecture audit after milestone zb-v90b0k, at e1c9354, and reproduced with the built binary. The behaviour is the same in 0.1.0.

A `related` link is stored on one of the two issues (`DES-ISSUE-FILE`: removing a link edits whichever issue stores it). When B stores `related: [A]` and B's file is unreadable, for example with merge conflict markers, or B's ID names two files, `zban update A --remove-related B` finds no link on A, writes nothing and exits 0. The link stays on B. `Graph::remove_related` returns `None` for any target that is not readable (`src/relations.rs`, about lines 465–481; called from `src/operations.rs`, about lines 372–375).

`REQ-DAMAGED-DATA` says a mutation fails when it must read or write an unreadable file, and that an ID naming more than one file is reported as ambiguous rather than resolved by guessing.

Suggested fix from the audit: still remove the link when the issue being updated stores it, so that a link to a broken issue can be cleaned up; when it does not, fail with `unreadable` or `ambiguous_id` for such a target, and keep an unknown ID a no-op.

## Tasks

- [x] Make `update --remove-related` fail with `unreadable` or `ambiguous_id` when the other issue may store the link and cannot be read or is ambiguous
- [x] Update `DES-ISSUE-FILE` or `DES-CLI` if their wording needs it
- [x] Cover both cases, and the cleanup of a link stored on the readable side, through the real binary and the MCP server

## Done when

- [x] `mara schema validate` and `mara project validate` report `valid: true` with complete evaluation
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

`Graph::remove_related` now returns a `Result`. When the issue being updated stores the link, it is removed there even if the other issue is unreadable or its ID names two files. Otherwise such an issue may store the link, so the request fails with that issue's `unreadable` or `ambiguous_id` error and writes nothing. An unknown ID is still a no-op. `update` reports this fault with the other relation faults: after the body edits and the checks of what the request adds, and before the closing rules. This is a contract change: `update A --remove-related B`, where the unreadable or duplicated B stores the link, used to exit 0 and write nothing, and now exits 1.

Mara: `DES-ISSUE-FILE` states the rule. `VER-CLI` names the new checks and where the fault falls in the order. The group 3 wording of `DES-CLI` already covers the new failures ("the error of a named issue that is unreadable or has two files"), so it is unchanged.

Tests: the new file `tests/remove_related.rs` runs the real binary and the MCP server. It covers `unreadable`, `ambiguous_id`, a failing removal after a no-op one, `text_not_found` winning over the removal fault, and the removal fault winning over `unchecked_items`. It also checks that removing each link to B, D or an unknown ID from the readable side changes only that issue, the same on both surfaces, and that removing an unknown link stored nowhere writes nothing. The failure test fails on the previous code. The library tests in `tests/relations.rs` are updated for the new signature.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass); `pnpm mara project fix`, `pnpm mara schema validate`, `pnpm mara project validate` (0 errors, 0 warnings); `zban check`.

## Decisions made

- A removal fault is reported with the relations: after the body edits and after the checks of added references (`invalid_reference`, `cycle`), before the closing rules. `DES-CLI` leaves the order within that group open, and it stays open.
- An ID that names two files fails with `ambiguous_id` even when only one copy stores the link, because zban does not guess which copy counts (`REQ-DAMAGED-DATA`).
