---
title: Refuse an invalid tag in update --remove-tag
status: done
type: task
parent: zb-ybvth5
blocked_by:
  - zb-2aac1e
discovered_from: zb-esx9nv
created_at: 2026-11-22T14:01:49Z
closed_at: 2026-11-30T17:57:31Z
---

`zban update ID --remove-tag "Bad Tag"` succeeds and changes nothing, although `DES-CLI` says a value that breaks `DES-ISSUE-FILE` fails with `invalid_value`. A tag that no readable issue can carry is a typo, and removing it silently hides that. `--add-tag` already refuses such a value (through `Issue::validate`), and since zb-esx9nv so do `list --tag` and `list --not-tag` (`check_tag` in `src/issue.rs`). Removing a valid tag the issue does not carry stays a no-op.

Found while working on zb-esx9nv. The gap predates that change.

## Tasks

- [x] Validate `--remove-tag` / `remove_tag` values with `check_tag` in `operations::update`, failing with `invalid_value` without writing
- [x] State the rule in `DES-CLI` and cover it in `VER-CLI` and the MCP parity error-code test (`VER-SURFACE-PARITY`)
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `mara project validate` pass

## Summary of Changes

`update --remove-tag` / `remove_tag` values are now checked with `check_tag` in `operations::update` among the request's values (group 1 of `DES-CLI`), right after the added tags and before the project is loaded, so an invalid one fails with `invalid_value` and writes nothing, also ahead of `not_found` and of the closing rules. A request that used to exit 0 now fails: this is a contract change.

- `DES-CLI` names removed tags in the fault-order paragraph and states the rule next to the one for `list --tag`/`--not-tag`; `VER-CLI` and `VER-SURFACE-PARITY` name the removal values.
- `tests/tags.rs`: refused removal values alone and next to a carried, accepted tag, through the binary and the MCP server, with no file written; removing a valid tag the issue does not carry stays a no-op; the carried tag is then removable.
- `tests/request_faults.rs`: an invalid removal value before `not_found`, before a refused `done`, and before the `io` of a project that cannot be loaded, with the same requests without the fault failing with `not_found` or `unchecked_items`.

Checks run: the new tests fail without the change in `src/operations.rs` and pass with it; `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass), `pnpm mara project fix`, `pnpm mara schema validate` and `pnpm mara project validate` (0 errors, 0 warnings). CI on the pull request covers the CI run.

## Decisions made

- Removal values are checked after the added tags, as `blocked_by` and `related` check their added values before their removed ones; both sit at the `tags` key of `DES-ISSUE-FILE` (recorded in `DES-CLI`).
- Removing a valid tag the issue does not carry still succeeds and changes nothing (recorded in `DES-CLI`).
