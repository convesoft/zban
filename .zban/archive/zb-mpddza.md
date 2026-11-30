---
title: Validate every value of create and update before loading the project
status: done
type: bug
tags:
  - audit
parent: zb-ybvth5
created_at: 2026-11-22T14:28:49Z
closed_at: 2026-11-30T17:12:10Z
---

Found by the architecture audit after milestone zb-v90b0k, at e1c9354, and reproduced with the built binary. The behaviour is the same in 0.1.0.

`create` and `update` check their values in three phases (`src/operations.rs`, about lines 210–235 and 326–395; `Issue::validate` in `src/issue.rs`, about lines 378–399): some before the project is loaded, some after the issue is resolved, and the title and tags only when the file is encoded, after the closing rules ran. So which error a request gets depends on what else is wrong with it:

- `zban update zb-000000 --add-blocked-by nonsense` fails with `invalid_reference`, but `zban update zb-000000 --status nope` fails with `not_found`.
- `zban update ID --add-tag "Bad Tag" --status done` on an issue with an unchecked task item fails with `unchecked_items`, while the same tag alone fails with `invalid_value`.
- `zban create "" -s done --body "- [ ] x"` fails with `unchecked_items`, not `invalid_value`, and `zban create ""` loads the whole project before refusing the title.

Nothing is written in any of these cases. `list` already validates its values before loading (`src/operations.rs`, about lines 241–255).

The audit also found that `Issue::parse` repeats the messages of `check_tag` and of the title check (`src/issue.rs`, about lines 316–328, 378–384 and 473–488). Sharing a `check_title` next to `check_tag` gives this fix its seam.

Relevant items: `DES-CLI` (error codes), `DES-SHARED-CORE`, `DES-ISSUE-FILE`. Related: zb-32nknc (`update --remove-tag` accepts an invalid tag) and zb-rby6kf (the tag rule in `DES-ISSUE-FILE`).

## Tasks

- [x] Decide in `DES-CLI` which error wins when a request has several faults, and record it
- [x] Share `check_title` and `check_tag` between `Issue::parse`, `Issue::validate` and the operations, so each message exists once
- [x] Validate every value of `create` and `update` before loading the project and before the closing rules
- [x] Cover the cases above through the real binary and the MCP server

## Done when

- [x] `mara schema validate` and `mara project validate` report `valid: true` with complete evaluation
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

`create` and `update` now check every value before loading the project: title, status, type, priority, added tags and relation IDs, in the key order of `DES-ISSUE-FILE`. An update looks up its issue only after that, and the closing rules run last. In `create` this means after the relations are checked against the loaded project. `check_title` sits next to `check_tag` in `src/issue.rs`, and `Issue::parse`, `Issue::validate` and the operations all use both, so each message exists once. The title message is now "`title` must be a non-empty single line" everywhere. `DES-CLI` records the order, and `VER-CLI` and `VER-SURFACE-PARITY` cover it.

Changed files: `src/issue.rs`, `src/operations.rs`, `tests/request_faults.rs` (new), `docs/cli.mara.md`, `docs/verification.mara.md`.

Checks run: `tests/request_faults.rs` runs every case of this issue and more through the real binary and the MCP server. It failed on the old code (`not_found` instead of `invalid_value`, and `io` instead of `invalid_value` when the project cannot be loaded) and passes now. `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` passed, `pnpm mara project fix` found nothing to fix, `pnpm mara schema validate` and `pnpm mara project validate` reported 0 errors and 0 warnings, and `zban check` reported no problems.

## Decisions made

- Order, recorded in `DES-CLI`: usage errors aside, first the values before loading (`invalid_value`, and `invalid_reference` for a value that is not an ID), then the issue an update names (`not_found`, `ambiguous_id`, `unreadable`), then the body edits (`text_not_found`, `text_ambiguous`, `invalid_handoff`) and the relations checked against the project (`invalid_reference` for an unknown issue, `cycle`), then the closing rules (`unchecked_items`, `open_children`).
- Handoff text is checked with the other body edits, after the issue is found, because two of its three faults depend on the body.
- An unknown relation target is `invalid_reference` and comes after `not_found`, because it needs the loaded project. In `create` it now comes before `unchecked_items`.
- `--remove-tag` values are still not checked: that is zb-32nknc.

Follow-up: zb-mktsvr (`create` and `create_among` both check the new issue's relations).
