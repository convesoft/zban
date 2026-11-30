---
title: State the exact tag rule in DES-ISSUE-FILE
status: done
type: task
parent: zb-ybvth5
blocked_by:
  - zb-mpddza
discovered_from: zb-esx9nv
created_at: 2026-11-22T14:13:28Z
closed_at: 2026-11-30T17:25:11Z
---

`DES-ISSUE-FILE` (`docs/issues.mara.md`, the `tags` row of the header table) describes tags as "distinct lowercase words: letters, digits and single hyphens, starting with a letter". The rule zban enforces (`valid_tag` in `src/issue.rs`) is narrower: ASCII lowercase letters and digits only, a letter first, and hyphens only between words (no trailing hyphen, no `--`). "Lowercase letters" reads as admitting non-ASCII lowercase letters such as `é`, and "single hyphens" does not say a tag cannot end with one.

Since zb-esx9nv, `list --tag` and `list --not-tag` refuse values by this rule with `invalid_value`, so users meet it outside issue files too, and the item should state it exactly.

Found while working on zb-esx9nv. The gap predates that change.

## Tasks

- [x] Reword the `tags` row of `DES-ISSUE-FILE` to state the enforced rule exactly (ASCII lowercase letters and digits, starting with a letter, hyphens only between words); also align the error message in `src/issue.rs` if it differs
- [x] Add a test case for a non-ASCII lowercase tag and a trailing hyphen if none exists
- [x] `mara schema validate` and `mara project validate` report `valid: true` with complete evaluation; `cargo test` passes

## Summary of Changes

- `DES-ISSUE-FILE` (`docs/issues.mara.md`): the `tags` row now states the rule `valid_tag` enforces: one or more words of ASCII lowercase letters (`a`–`z`) and ASCII digits (`0`–`9`), joined by single hyphens and starting with a letter, with no other character (so no non-ASCII letter or digit), no trailing hyphen and no two hyphens in a row. `valid_tag` is unchanged.
- `src/issue.rs`: `check_tag`, the one place for the message, now says `invalid tag "…": use words of ASCII lowercase letters (a-z) and ASCII digits (0-9) joined by single hyphens, starting with a letter`. No test or Mara item quoted the old message.
- `VER-ISSUE-FILES` (`docs/verification.mara.md`) names the new check.
- `tests/tags.rs` (new): through the real binary and through the MCP server, accepted tags (`x`, `storage`, `release-2`, `a1b2`, `multi-word-tag`, `v2-rc1`, `y-2`) are stored by create and update and select issues in `list --tag`/`tags` and `--not-tag`/`not_tags`; refused tags (`é`, `café`, `naïve-tag`, `wip-`, `release-2-`) fail with `invalid_value` and the exact message in create, update `--add-tag`/`add_tag` and both list filters, each alone and beside an accepted tag (also in the same filter), without writing any file, and `check`/`check_issues` reports exactly the hand-written files that carry one between accepted tags. Loosening `valid_tag` to accept a trailing hyphen, or to accept non-ASCII lowercase letters, makes both tests fail (checked by temporary mutation, then reverted).
- No other Mara item, the user guide or the README states the tag rule; `DES-CLI` and `VER-CLI` only refer to `DES-ISSUE-FILE`.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass), `pnpm mara project fix` (nothing to fix), `pnpm mara schema validate` and `pnpm mara project validate` (0 errors, 0 warnings), `zban check`.

## Decisions made

- The rule is phrased as words joined by single hyphens, which rules out a leading or trailing hyphen and `--` without listing them, plus an explicit note for readers; the example `release-2` shows that a word after a hyphen may start with a digit, as `valid_tag` allows.
- The binary and MCP tests live in a new `tests/tags.rs` rather than `tests/issue_files.rs`, which is past 900 lines and exercises the library.
- `update --remove-tag` is left out of the tests: it still accepts an invalid tag, which is zb-32nknc.
