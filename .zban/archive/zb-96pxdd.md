---
title: Split tests/cli.rs and tests/mcp.rs by concern
status: done
type: task
priority: low
parent: zb-ybvth5
blocked_by:
  - zb-apwgpv
created_at: 2026-11-22T14:29:23Z
closed_at: 2026-12-01T11:48:49Z
---

Found by the architecture audit after milestone zb-v90b0k, at e1c9354. Structural debt: `tests/cli.rs` grew from 1,224 to 1,411 lines during the milestone and `tests/mcp.rs` from 747 to 1,040, and four issues in a row had to wait for each other because they all edited these two files.

Do this after the shared helpers exist (the blocker of this issue). Each file under `tests/` is its own test binary, so the audit recommends few files, grouped by name:

- `tests/cli.rs` (about 520 lines): the core contract, mutations, body edits and human output.
- `tests/cli_list.rs` (about 290): listing, filters and `child_counts`: `list_filters_select_issues_in_listing_order`, `list_not_tag_leaves_out_issues_carrying_an_excluded_tag`, `list_short_options_select_what_the_long_options_select`, `list_parent_fails_on_an_issue_show_cannot_find`, `child_counts_count_direct_children_only`, `an_ambiguous_child_is_left_out_of_child_counts_but_blocks_closing`.
- `tests/cli_errors.rs` (about 320): errors, exit statuses and damaged data: `failures_print_an_error_object_and_exit_with_status_1`, `invalid_usage_exits_with_status_2`, `each_error_code_is_produced`, `commands_outside_a_project_fail_with_project_not_found`, `broken_files_do_not_stop_work_on_other_issues`.
- `tests/mcp.rs` (about 520): the server contract, the parity flows and project selection.
- `tests/mcp_errors.rs` (about 280): error parity, usage and refused parameters: `invalid_arguments_give_the_same_error_codes`, `an_unknown_id_hints_at_another_branch_or_worktree_on_both_surfaces`, `unpaired_replacements_and_set_and_removed_values_are_usage_errors`, `create_and_list_take_tags_and_not_tags_and_refuse_the_singular`, `a_relative_directory_is_rejected`, `mcp_takes_no_json_option`.

While moving them, fold one duplicate: `show zb-zzzzzz`, `list --parent zb-zzzzzz` and `show nonsense` run in both `invalid_arguments_give_the_same_error_codes` and `an_unknown_id_hints_at_another_branch_or_worktree_on_both_surfaces`. Keep every `not_found` code and hint check in the second, add `list --parent nonsense` to it, and drop the four repeated rows from the first.

## Tasks

- [x] Split `tests/cli.rs` into `cli.rs`, `cli_list.rs` and `cli_errors.rs`
- [x] Split `tests/mcp.rs` into `mcp.rs` and `mcp_errors.rs`, folding the repeated `not_found` rows
- [x] Keep every `// @mara implements` marker on its test

## Done when

- [x] `mara schema validate` and `mara project validate` report `valid: true` with complete evaluation
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

Split the two largest integration test binaries by concern. Test bodies moved unchanged, apart from the one fold below; each binary imports only what its tests use, so no helper in `tests/common/` changed.

- `tests/cli.rs` (584 lines): the core contract, mutations, body edits and human output. Unnamed tests kept here: `version_prints_the_package_version`, `directory_option_behaves_like_starting_there`, `init_names_the_enclosing_project`, `failed_replacements_write_nothing`, `an_update_is_all_or_nothing`, `create_reopen_and_delete_place_files_by_status`.
- `tests/cli_list.rs` (311): the six listing and `child_counts` tests the issue names.
- `tests/cli_errors.rs` (353): the five error tests the issue names, plus the unnamed `no_arguments_prints_help_as_invalid_usage` (an exit-status-2 check).
- `tests/mcp.rs` (537): the tool list, the parity flows and project selection. Unnamed tests kept here: `a_check_that_finds_errors_is_a_result` (a parity result, not an error) and `outside_a_project_every_tool_needs_a_directory` (project selection).
- `tests/mcp_errors.rs` (347): the six error and refused-parameter tests the issue names.
- Fold: `invalid_arguments_give_the_same_error_codes` no longer runs `list --parent zb-zzzzzz`, `list --parent nonsense`, `show zb-zzzzzz` and `show nonsense`. `an_unknown_id_hints_at_another_branch_or_worktree_on_both_surfaces` keeps all `not_found` and hint checks, now also checks exit status 1 for every row (which the dropped rows checked), and runs both `show nonsense` and the added `list --parent nonsense` as values that get no hint.

Evidence: `cargo test -- --list` before and after lists the same 211 test names, each once; the 18 that moved are the ones above. `// @mara implements` markers under `tests/`: 146 before and after. A script comparing each test's text (markers and doc comments included) before and after found only the two fold tests changed.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass); `pnpm mara project fix` (nothing to fix), `pnpm mara schema validate` and `pnpm mara project validate` (0 errors, 0 warnings); `zban check` (no problems).

## Decisions made

- `no_arguments_prints_help_as_invalid_usage` goes to `cli_errors.rs` with the other usage and exit-status tests; `a_check_that_finds_errors_is_a_result` and `outside_a_project_every_tool_needs_a_directory` stay in `mcp.rs`. Test placement is not a product decision, so no Mara item changed.
