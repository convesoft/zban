---
title: Remove redundant tests, repeated rows and guide copies
status: done
type: task
created_at: 2026-12-28T08:12:14Z
closed_at: 2026-12-28T08:18:15Z
---

## Goal

An audit found tests that fail only when another test fails too, rows recorded twice, helpers written several times and byte copies of the guide. Remove them. No contract may lose its last check. The user approved the scope.

## Removed tests and what they duplicated

- `check_tests`: the part outside a project of `check_finds_its_project_like_every_command`. Kept by `commands_outside_a_project_fail_with_project_not_found` in `cli_errors_tests`, which now also runs `check` and compares the exit status.
- `handoff_tests`: `a_handoff_heading_in_a_fenced_code_block_is_ignored` and `a_top_level_handoff_heading_does_not_start_a_note` had the same steps. One test, `a_top_level_or_fenced_handoff_heading_is_no_note`, now runs them for both bodies. The last assertion of `prime_and_the_mcp_instructions_carry_no_handoff_notes` followed from the one above it.
- `ids_tests`: the default prefix in `init_without_prefix_writes_zb`. Kept by `init_creates_the_project_once` in `project_layout_tests`, which now has the marker of REQ-MERGE-SAFE-IDS. The rest is named `init_writes_the_given_prefix`.
- `issue_files_tests`: `unknown_block_scalars_survive_an_update_and_indented_headers_are_refused`. Kept by "an update keeps block scalars below unknown keys and refuses an indented header" in `src/lifecycle_tests.blood`, which gets the one row it lacked, and by `only_warnings_exit_zero_and_a_clean_project_says_so` in `check_tests`, where `zban check` now reads unknown keys with block scalars.
- `issue_files_tests`: `update_fails_with_conflict_when_another_run_replaced_the_file`. Kept by `parallel_updates_of_one_issue_lose_none` and the pause tests in `two_file_update_tests`.
- `mcp_tests`: the call of `init_project`. The test already requires exactly the six tools.
- `prime_tests`: `guide_vocabulary_equals_the_code`. Kept by "the guides name exactly the words of the code" in `src/vocabulary_tests.blood`.
- `prime_tests`: `guide_lists_every_command_agents_use`. Kept by `guide_lists_every_option_of_each_command`.
- `prime_tests`: `mcp_server_sends_a_short_note_outside_a_project` and the same check in `setup_line_names_the_heading_the_guide_starts_with`. Kept by `outside_a_project_every_tool_needs_a_directory` in `mcp_tests`, which compares the whole note and now has the marker of REQ-AGENT-GUIDE.
- `prime_tests`: the comparisons with `tests/snapshots/prime.md` and `mcp.md`, which were byte copies of the constants in `src/guide.blood`. The tests of the guide's structure stay. An unintended change of prose that no test names now shows only in the diff of `src/guide.blood`.
- `simultaneous_changes_tests`: `reads_see_an_issue_that_another_process_replaces`, which passed even without the lock. Kept by `reads_see_an_issue_that_another_process_closes_and_reopens`.
- `two_file_update_tests`: `an_update_replaces_both_files_only_after_staging_both`. Kept by the tests there of a changed second file, a failed rename and a failed move.
- `write_pause_tests`: the update half of `a_write_stops_at_the_pause_point_until_paused_is_removed`. Kept by its create half and by `stage_both` in `two_file_update_tests`.
- `src/testdata/issue_cases_tests.blood`: rows that occur twice. The counts and row numbers in `src/issue_tests.blood` and `src/markdown_tests.blood` follow.

## Tasks

- [x] Remove the tests, rows and guide copies above
- [x] Share the helpers `issue_of`, `system` and `Pause.Meddle` instead of repeating them

## Done when

- [x] `verification-changes` and `test-changes` against aa025ba show no contract without a check, and no lost test that this issue does not name
- [x] The four parts of `dev checks` pass

## Summary of Changes

Removed the tests, repeated rows and guide copies named above and moved the repeated helpers to `tests/json.blood` and `tests/run.blood`. The program is unchanged. The other tests in `src/` change only where they depend on this: row counts and row numbers, the added `summary: >` row and `pub` on the layer `Pause.Meddle`.

Checks:

- `verification-changes` and `test-changes` against aa025ba: both complete. 298 tests became 290. Every lost or unclear row is a test named above, and each of their contracts keeps other tests.
- `dev check`, `dev check --variant assumptions`, `dev test` (171 in `src/`, 119 in `tests/`) and `dev verify contracts` (290 results, 33 contracts, 0 problems) pass, each started by itself. The one run of `dev checks` failed in `dev test`, because its build was "superseded by a newer owner": two parts built the same checkout at once.

Ruled out: taking the smaller recorded rows without the counts in `src/`, because the tests that count rows then fail.
