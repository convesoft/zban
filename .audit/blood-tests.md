# Counterparts of the Rust-only tests in the Blood port

`.audit/rust-only-tests.md` lists 121 tests in groups (b) and (c) that need more than a run of
the suite against the port. Each one now has a counterpart or a reason to drop it:

| Result | Tests |
| --- | --- |
| before: existing tests covered it | 60 |
| new: at least one counterpart was written for this list | 55 |
| dropped, with the reason | 6 |
| Total: 4 of group (b) and 117 of group (c) | 121 |

The 47 new tests are in `port/`. Their expected values come from the Rust tests or from running the
Rust version. No difference from Rust was found apart from the accepted ones below the table.
A case is a case ID of `reference/cases.mjs`, which `pnpm run verify:cli` compares with Rust.
Tests in `tests/suite/` count here when they run with `ZBAN_BIN` set to the port.

| Rust test | Result | Counterpart, or the reason to drop it |
| --- | --- | --- |
| `check::each_broken_project_reports_its_code_severity_and_path` | **new** | `check::each_broken_project_reports_its_code_severity_and_path` in `tests/suite/check.rs`; "the problem codes and their severities are those of the Rust version" in `port/vocabulary_tests.blood` |
| `cli_errors::each_error_code_is_produced` | **new** | `cli_errors::each_error_code_is_produced` in `tests/suite/cli_errors.rs`; "the error codes are those of the Rust version" in `port/vocabulary_tests.blood` |
| `issue_files::unknown_block_scalars_survive_an_update_in_indented_headers` | **new** | "an update keeps block scalars below unknown keys and refuses an indented header" in `port/lifecycle_tests.blood`. Dropped half: the port refuses indented headers (`ADR-BLOOD-DEPENDENCIES`), so the suite test fails there. The new test requires the refusal |
| `prime::guide_vocabulary_equals_the_code` | **new** | `prime::guide_vocabulary_equals_the_code` in `tests/suite/prime.rs`; "the guides name exactly the words of the code" in `port/vocabulary_tests.blood` |
| `check::findings_carry_severity_code_absolute_path_and_message` | **new** | "findings carry severity, code, absolute path and message in order" in `port/project_tests.blood` |
| `ids::collision_analysis_holds_for_the_alphabet_and_length` | **new** | "the ID alphabet and length give 2^30 IDs" in `port/vocabulary_tests.blood` |
| `ids::create_draws_again_when_the_id_exists_in_either_directory` | before | "create links a complete file into place and never takes a used name" in `port/files_tests.blood` |
| `ids::generated_ids_match_the_pattern` | before | "new IDs use every character of the alphabet" in `port/create_tests.blood`; case `create/title/json` |
| `issue_files::blank_line_after_the_header_is_not_part_of_the_body` | before | "files read as in the Rust version, apart from the strict format" in `port/issue_tests.blood` |
| `issue_files::canonical_files_are_written_back_byte_identical` | before | "files read as in the Rust version, apart from the strict format" in `port/issue_tests.blood` |
| `issue_files::concurrent_change_fails_with_conflict_and_survives` | before | "a file changed since it was read fails the batch with conflict before any rename" in `port/files_tests.blood`; "a file that vanished since it was read fails the batch with conflict" in `port/files_tests.blood` |
| `issue_files::create_and_update_reject_invalid_values_without_writing` | before | "issues are encoded or refused as in the Rust version" in `port/issue_tests.blood`; "create refuses invalid requests in a fixed order and writes nothing" in `port/create_tests.blood`; case `update/fault-order` |
| `issue_files::create_never_replaces_an_existing_file` | before | "create links a complete file into place and never takes a used name" in `port/files_tests.blood` |
| `issue_files::hand_written_header_is_rewritten_in_canonical_form` | **new** | "a hand-written header is rewritten in canonical form" in `port/lifecycle_tests.blood`. The Rust fixture has a quoted item in `[a, b]`, which the port refuses. The new test has it without quotes |
| `issue_files::loading_reports_each_broken_file_and_keeps_the_others` | **new** | "files read as in the Rust version, apart from the strict format" in `port/issue_tests.blood`; "a damaged file is reported and hides no other" in `port/lifecycle_tests.blood`; case `file/not-utf8`; case `project/odd-names` |
| `issue_files::metadata_updates_keep_body_bytes_and_unknown_keys` | **new** | "a metadata update keeps the body bytes and the unknown keys" in `port/lifecycle_tests.blood` |
| `issue_files::repository_backlog_is_written_back_byte_identical` | dropped | Dropped: It tests this repository's issues, not the program. "files read as in the Rust version, apart from the strict format" covers writing canonical files, and `check::this_repository_backlog_is_clean` in `tests/suite/` reads the issues with the port |
| `issue_files::titles_that_look_like_other_yaml_survive_a_write_and_a_read` | before | "scalars are written as in the Rust version" in `port/header_tests.blood`; "written scalars read back unchanged" in `port/header_tests.blood`; case `create/title-null` |
| `issue_files::values_outside_the_vocabulary_are_rejected` | before | "faults are reported in the order of the Rust version" in `port/update_tests.blood` |
| `lifecycle::a_failed_move_after_one_write_reports_the_saved_contents` | **new** | "a move blocked by a file named archive reports the saved contents" in `port/project_tests.blood`; "a move that fails after the write names the written files" in `port/files_tests.blood` |
| `lifecycle::a_failed_replacement_sync_marks_the_reopen_move_pending` | before | "a failed directory sync names what was applied" in `port/files_tests.blood` |
| `lifecycle::a_failed_sync_after_a_move_does_not_suggest_repair` | **new** | "a failed sync after the last move suggests no repair" in `port/project_tests.blood`; "a failed directory sync names what was applied" in `port/files_tests.blood` |
| `lifecycle::a_failed_sync_after_the_first_close_marks_only_the_second_move_pending` | before | "a failed directory sync names what was applied" in `port/files_tests.blood` |
| `lifecycle::a_misplaced_file_ends_where_its_new_status_belongs` | **new** | "a misplaced closed file stays when it reopens and moves when it closes again" in `port/lifecycle_tests.blood`; "a misplaced file moves only when it opens or closes" in `port/update_tests.blood` |
| `lifecycle::a_taken_target_name_fails_with_ambiguous_id_and_changes_nothing` | before | "a taken destination is refused before anything is written" in `port/files_tests.blood` |
| `lifecycle::an_unreadable_file_fails_with_unreadable` | **new** | "an unreadable issue cannot be updated and the error names the field" in `port/lifecycle_tests.blood` |
| `lifecycle::archived_issues_stay_loaded_and_closed_children_do_not_block` | **new** | "archived issues keep their relations and closed children do not block" in `port/lifecycle_tests.blood` |
| `lifecycle::changes_among_closed_statuses_keep_closed_at_and_the_archive` | **new** | "done needs every task item checked unless it is forced" in `port/lifecycle_tests.blood` |
| `lifecycle::closing_archives_and_reopening_moves_back` | **new** | "closing and reopening change only the status and the closing time" in `port/lifecycle_tests.blood`; "closing archives the file and reopening brings it back" in `port/update_tests.blood` |
| `lifecycle::closing_with_an_open_child_fails_names_it_and_changes_nothing` | **new** | "closing names each open child and changes none" in `port/lifecycle_tests.blood` |
| `lifecycle::done_with_an_unchecked_task_item_fails_and_changes_nothing_unless_forced` | **new** | "done needs every task item checked unless it is forced" in `port/lifecycle_tests.blood` |
| `lifecycle::every_task_item_form_counts` | **new** | "every form of an unchecked task item blocks done" in `port/lifecycle_tests.blood` |
| `lifecycle::fences_open_blocks_only_where_markdown_opens_them` | **new** | "task items count only outside the blocks that Markdown opens" in `port/lifecycle_tests.blood` |
| `lifecycle::forced_close_leaves_the_open_child_unchanged` | **new** | "closing names each open child and changes none" in `port/lifecycle_tests.blood` |
| `lifecycle::one_update_can_check_the_last_item_append_a_summary_and_close` | **new** | "one update can check the last item, append a summary and close" in `port/lifecycle_tests.blood` |
| `lifecycle::task_items_inside_fenced_code_blocks_do_not_count` | **new** | "task items count only outside the blocks that Markdown opens" in `port/lifecycle_tests.blood` |
| `no_git::zban_starts_no_external_processes` | **new** | "no source of the port can start a program" in `port/project_tests.blood`. The missing `.Process` capability is not enough: a call of `std.sys.ProcSys.execve` in `main` builds and runs |
| `project_layout::discovery_outside_a_project_fails` | before | "discover finds the nearest project above a directory" in `port/files_tests.blood` |
| `project_layout::discovery_walks_up_to_the_nearest_project` | **new** | "discovery walks up to the nearest configuration" in `port/project_tests.blood`; case `list/nearest-project` |
| `project_layout::invalid_configuration_is_reported` | before | "Config rejects anything else" in `port/config_tests.blood`; case `project/config-empty`; case `project/config-syntax`; case `project/config-version`; case `project/config-prefix` |
| `project_layout::only_markdown_files_in_the_two_directories_are_issues` | **new** | "only Markdown files in the two directories are issues" in `port/project_tests.blood` |
| `relations::a_draft_ancestor_holds_back_every_descendant` | **new** | "a draft ancestor holds back every descendant" in `port/relations_tests.blood` |
| `relations::an_id_with_two_files_is_ambiguous` | **new** | "an ID with two files is ambiguous and never ready" in `port/relations_tests.blood` |
| `relations::checking_an_id_without_a_previous_issue_still_detects_cycles` | dropped | Dropped: The port has no such call: `Graph.check` always takes the old issue, and `Graph.check_new` checks an issue that has no ID yet |
| `relations::closing_blockers_makes_dependents_ready` | **new** | "closing blockers makes dependents ready" in `port/relations_tests.blood` |
| `relations::cycles_and_blockers_on_ancestors_fail_with_cycle` | **new** | "cycles and blockers on ancestors are refused with their path" in `port/relations_tests.blood`; "a new issue may name only readable issues and no ancestor as blocker" in `port/relations_tests.blood` |
| `relations::deleting_a_referenced_issue_is_refused` | **new** | "every relation counts as a reference that blocks a delete" in `port/relations_tests.blood`; "delete refuses an issue that another one names" in `port/create_tests.blood` |
| `relations::each_issue_that_is_not_ready_reports_every_reason` | **new** | "each issue that is not ready reports every reason" in `port/relations_tests.blood` |
| `relations::existing_blockers_on_ancestors_do_not_block_unrelated_changes` | **new** | "an existing blocker on an ancestor blocks no unrelated change" in `port/relations_tests.blood` |
| `relations::existing_cycles_do_not_block_unrelated_changes` | **new** | "an existing cycle blocks no unrelated change" in `port/relations_tests.blood` |
| `relations::ready_list_is_ordered_by_priority_age_and_id` | **new** | "the ready list is ordered by priority, age and ID" in `port/relations_tests.blood` |
| `relations::related_links_are_stored_once` | **new** | "related links are stored once" in `port/relations_tests.blood` |
| `relations::show_lists_reverse_relations` | **new** | "show lists the relations from the other side" in `port/relations_tests.blood` |
| `relations::unknown_and_self_references_fail_with_invalid_reference` | **new** | "every relation refuses an unknown, an unreadable and the same issue" in `port/relations_tests.blood`; "a new issue may name only readable issues and no ancestor as blocker" in `port/relations_tests.blood` |
| `write_pause::library_writes_ignore_an_inherited_pause` | dropped | Dropped: The port has no library. Its release program provides `Pause.Off`, and `port/release.sh` refuses a build that contains `ZBAN_TEST_` |
| `config::tests::accepts_hand_written_toml` | before | "Config accepts hand-written TOML" in `port/config_tests.blood` |
| `config::tests::rejects_anything_else` | before | "Config rejects anything else" in `port/config_tests.blood` |
| `config::tests::renders_and_parses_the_default` | before | "Config renders and parses the default" in `port/config_tests.blood` |
| `guide::tests::calls_render_for_each_surface` | dropped | Dropped: The port has no template. It holds the finished guides, which the snapshot tests in `prime` compare |
| `guide::tests::every_tag_is_filled_on_both_surfaces` | before | `prime::prime_prints_the_guide_inside_a_project` in `tests/suite/prime.rs`; `prime::mcp_server_sends_the_guide_inside_a_project` in `tests/suite/prime.rs` |
| `guide::tests::unknown_parameters_are_rejected` | dropped | Dropped: The port has no template |
| `handoff::tests::only_handoff_headings_outside_fences_count` | before | "only handoff headings outside fences count" in `port/handoff_tests.blood` |
| `handoff::tests::reads_the_first_section_up_to_the_next_heading` | before | "a handoff is the first section up to the next heading" in `port/handoff_tests.blood` |
| `handoff::tests::rejects_a_note_that_would_not_read_back` | before | "a handoff that would not read back is rejected" in `port/handoff_tests.blood` |
| `handoff::tests::rejects_text_that_would_move_the_section_end` | before | "handoff text that would move the section end is rejected" in `port/handoff_tests.blood` |
| `handoff::tests::removing_drops_the_section` | before | "removing a handoff drops the section" in `port/handoff_tests.blood` |
| `handoff::tests::several_sections_make_both_edits_fail` | before | "several handoff sections make both edits fail" in `port/handoff_tests.blood` |
| `handoff::tests::writing_appends_or_replaces_in_place` | before | "writing a handoff appends or replaces in place" in `port/handoff_tests.blood` |
| `id::tests::bits_map_onto_the_alphabet` | before | "prefixes and IDs follow the Rust version" in `port/id_tests.blood` |
| `id::tests::id_rule` | before | "prefixes and IDs follow the Rust version" in `port/id_tests.blood` |
| `id::tests::input_ids_match_case_insensitively` | before | "prefixes and IDs follow the Rust version" in `port/id_tests.blood` |
| `id::tests::prefix_rule` | before | "prefixes and IDs follow the Rust version" in `port/id_tests.blood` |
| `issue::tests::vocabulary_is_fixed` | **new** | "the guides name exactly the words of the code" in `port/vocabulary_tests.blood`; "the order of a vocabulary is the documented one" in `port/issue_tests.blood` |
| `lifecycle::tests::checklist_counts_task_items_outside_fences` | before | "checklists and stored text follow the Rust version" in `port/markdown_tests.blood` |
| `markdown::tests::atx_headings` | before | "atx headings" in `port/handoff_tests.blood` |
| `markdown::tests::blocks_that_end_with_their_item_agree_with_commonmark` | **new** | "a task item counts wherever CommonMark finds it outside a fenced block" in `port/commonmark_tests.blood`. The scanner is private to its file, so the test appends a task item to each of the 5,000 bodies at 4 columns and compares what `checklist` counts |
| `markdown::tests::closing_fence_needs_the_same_character_and_enough_length` | **new** | "lines in fenced code blocks are skipped" in `port/markdown_tests.blood` |
| `markdown::tests::closing_fences_keep_the_margin_of_the_opening_one` | **new** | "closing fences keep the margin of the opening one" in `port/markdown_tests.blood` |
| `markdown::tests::fenced_code_blocks_are_skipped` | **new** | "lines in fenced code blocks are skipped" in `port/markdown_tests.blood` |
| `markdown::tests::fences_follow_the_content_of_their_list_item` | **new** | "fences follow the content of their list item" in `port/markdown_tests.blood` |
| `markdown::tests::fences_in_list_items_and_line_endings` | **new** | "lines in fenced code blocks are skipped" in `port/markdown_tests.blood` |
| `markdown::tests::fences_indented_by_four_columns_outside_list_items_open_nothing` | **new** | "a fence opens a block at up to three columns of indentation" in `port/markdown_tests.blood` |
| `markdown::tests::fences_indented_by_up_to_three_columns_open_blocks` | **new** | "a fence opens a block at up to three columns of indentation" in `port/markdown_tests.blood` |
| `markdown::tests::joining_leaves_one_blank_line` | **new** | "checklists and stored text follow the Rust version" in `port/markdown_tests.blood`; "appending nothing keeps the body as it ends" in `port/markdown_tests.blood` |
| `markdown::tests::lines_carry_their_offsets` | before | "headings outside fences carry their offsets" in `port/handoff_tests.blood` |
| `markdown::tests::short_runs_and_backticks_in_the_info_string_are_not_fences` | **new** | "lines in fenced code blocks are skipped" in `port/markdown_tests.blood` |
| `markdown::tests::stored_text_ends_with_one_line_feed` | before | "checklists and stored text follow the Rust version" in `port/markdown_tests.blood` |
| `markdown::tests::task_items` | **new** | "only bullets with a box are task items" in `port/markdown_tests.blood` |
| `markdown::tests::task_lines_leave_out_only_what_both_readings_leave_out` | **new** | "a doubtful fence never hides a task item" in `port/markdown_tests.blood` |
| `markdown::tests::unclosed_fence_runs_to_the_end` | **new** | "lines in fenced code blocks are skipped" in `port/markdown_tests.blood` |
| `markdown::tests::unclosed_fences_are_detected` | before | "unclosed fences are detected" in `port/handoff_tests.blood` |
| `operations::tests::a_multiline_search_shows_where_the_match_starts` | before | "a multiline search shows where the match starts" in `port/list_tests.blood` |
| `operations::tests::appending_joins_after_one_blank_line` | before | "checklists and stored text follow the Rust version" in `port/markdown_tests.blood`; case `update/append`; case `update/append-to-empty` |
| `operations::tests::excerpts_center_the_match_in_the_original_line` | before | "excerpts center the match in the original line" in `port/list_tests.blood` |
| `operations::tests::replacements_need_exactly_one_occurrence` | before | "a text to replace must occur exactly once" in `port/update_tests.blood` |
| `store::tests::a_batch_that_names_one_file_twice_writes_nothing` | before | "a batch that names one file twice writes nothing" in `port/files_tests.blood` |
| `store::tests::a_failed_init_removes_only_the_empty_directory_it_created` | before | "a failed init removes only the empty directory it created" in `port/files_tests.blood` |
| `store::tests::a_failed_rename_and_sync_report_the_replacement_once` | before | "a failed rename and a failed directory sync are reported together" in `port/files_tests.blood` |
| `store::tests::a_stale_delete_keeps_the_changed_issue` | before | "delete removes a file only as it was read" in `port/files_tests.blood` |
| `store::tests::a_vanished_source_is_a_conflict_only_before_writing` | before | "a stale standalone move is a conflict" in `port/files_tests.blood`; "a move that fails after the write names the written files" in `port/files_tests.blood` |
| `store::tests::a_write_proceeds_unlocked_only_where_locking_is_unsupported` | **new** | "only errors for a missing feature allow a write without a lock or a hard link" in `port/project_tests.blood`; "a file system without locks still compares bytes" in `port/files_tests.blood`; "any other lock error stops the read or write" in `port/files_tests.blood` |
| `store::tests::check_reports_and_fix_deletes_what_interrupted_writes_leave` | before | "fix moves misplaced files and deletes temporary ones" in `port/create_tests.blood` |
| `store::tests::failed_writes_remove_their_temporary_file` | before | "a file changed since it was read fails the batch with conflict before any rename" in `port/files_tests.blood`; "a failed write or file sync replaces nothing and leaves no temporary file" in `port/files_tests.blood` |
| `store::tests::init_and_create_fail_with_io_on_any_other_linking_error` | before | "create reports a refused hard link" in `port/files_tests.blood`; "a failed init removes only the empty directory it created" in `port/files_tests.blood` |
| `store::tests::init_and_create_rename_into_place_without_hard_links` | before | "create renames under the lock only where hard links are unsupported" in `port/files_tests.blood`; "init creates a project with and without hard links" in `port/files_tests.blood` |
| `store::tests::interrupted_write_leaves_the_original_and_no_partial_issue` | before | "a power loss at any step of a batch leaves each issue old or new in full" in `port/files_tests.blood`; "a power loss during create leaves no partial issue" in `port/files_tests.blood` |
| `store::tests::linking_falls_back_only_where_the_file_system_has_no_hard_links` | **new** | "only errors for a missing feature allow a write without a lock or a hard link" in `port/project_tests.blood`; "create renames under the lock only where hard links are unsupported" in `port/files_tests.blood` |
| `timestamp::tests::converts_back_to_unix_times` | before | "timestamps follow the Rust version" in `port/timestamp_tests.blood` |
| `timestamp::tests::formats_unix_times` | before | "timestamps follow the Rust version" in `port/timestamp_tests.blood` |
| `timestamp::tests::now_is_canonical` | before | `lifecycle_cli::closing_and_reopening_follow_the_rules_and_move_the_file` in `tests/suite/lifecycle_cli.rs`; case `create/title/json` |
| `timestamp::tests::parses_only_the_canonical_form` | before | "timestamps follow the Rust version" in `port/timestamp_tests.blood` |
| `yaml::tests::core_schema_resolution` | before | "scalars are written as in the Rust version" in `port/header_tests.blood` |
| `yaml::tests::empty_header_has_no_entries` | before | "headers read as in the Rust version, apart from the strict format" in `port/issue_tests.blood` |
| `yaml::tests::errors_give_file_line_numbers` | before | "the reader refuses the rest with a line and a way out" in `port/header_tests.blood` |
| `yaml::tests::keeps_block_scalars_whole` | **new** | "lines below an unknown key are kept up to the next key" in `port/header_tests.blood`; "an update keeps block scalars below unknown keys and refuses an indented header" in `port/lifecycle_tests.blood`. Dropped half: block scalars in indented headers, which the port refuses |
| `yaml::tests::rejects_yaml_outside_the_plain_subset` | before | "headers read as in the Rust version, apart from the strict format" in `port/issue_tests.blood` |
| `yaml::tests::removes_the_mapping_indentation` | dropped | Dropped: The port refuses indented headers (`ADR-BLOOD-DEPENDENCIES`). "an update keeps block scalars below unknown keys and refuses an indented header" requires the refusal |
| `yaml::tests::splits_entries_and_keeps_their_text` | before | "entries hold their key, value and text" in `port/header_tests.blood` |
| `yaml::tests::writes_plain_only_when_it_reads_back_the_same` | before | "scalars are written as in the Rust version" in `port/header_tests.blood` |
| `yaml::tests::written_scalars_read_back_unchanged` | before | "written scalars read back unchanged" in `port/header_tests.blood` |
| `cli::human::tests::age_counts_whole_units` | before | "an age counts whole units" in `port/human_tests.blood` |

## Accepted differences from Rust

- The port refuses indented headers, quoted items in `[a, b]` and other YAML outside its strict
  subset (`ADR-BLOOD-DEPENDENCIES`). With `ZBAN_BIN` set to the port, the suite test
  `issue_files::unknown_block_scalars_survive_an_update_in_indented_headers` therefore fails.
- The message for a header that neither version can read differs. For conflict markers, Rust reports
  `invalid YAML on line 3: mapping values are not allowed in this context` and the port
  ``unsupported header on line 2: expected `key: value` ``.

## How the tests were checked

Port code was broken in a scratch copy at 40 places, one at a time, and the test that should notice
was run. This sampled new and existing counterparts, not every row. Six breaks went unnoticed
at first and led to stronger tests: a new closing time for a closed issue, an edit that moves a misplaced
file, a list marker of ten digits, a cycle of parents, `1__0` as a number in `config.toml`, and an
empty text appended to a body without a line end. All 40 are now caught.
Two of the new tests are in no row, because no Rust-only test asks for them: "fix moves an open
issue out of the archive" and "Config refuses two underscores between digits".

## Expected values of `port/commonmark_tests.blood`

This script, run as `python3 oracle.py DIR` in the repository root, writes `DIR/main.rs` from
`src/markdown.rs`. As the main file of a crate with `pulldown-cmark` 0.13 it prints the hash of the bodies
and then the digits in `COUNTED`. It stops if the Rust version counts a task item
otherwise than `pulldown-cmark` requires.

```python
import sys
src=open('src/markdown.rs').read()
def item(start):
    i=src.index(start); return src[i:src.index('\n    }\n',i)+7]
seq=src[src.index('let mut state = 7_u64;'):src.index('for _ in 0..5000 {')]
main='''

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag};
'''+item('fn outside_by_commonmark')+item('fn generated_body')+'''
fn main() {
    '''+seq+'''
    let mut digest = 0xcbf2_9ce4_8422_2325_u64;
    let (mut masks, mut hidden, mut ended) = (Vec::new(), 0, 0);
    for _ in 0..5000 {
        let body = generated_body(&mut next);
        for b in body.bytes().chain([0]) { digest = (digest ^ u64::from(b)).wrapping_mul(0x100_0000_01b3); }
        let last = body.lines().count();
        let mut mask = 0;
        for (bit, column) in [0, 2, 4, 6].into_iter().enumerate() {
            let probed = format!("{body}{}- [ ] b\\n", " ".repeat(column));
            // The program leaves a task out only if CommonMark and the other reading both do.
            let commonmark = outside_by_commonmark(&probed).contains(&last);
            let counted = commonmark || !ends_in_fence(&body);
            assert_eq!(task_lines(&probed).filter(|line| line.contains("- [ ] b")).count(), usize::from(counted), "{probed:?}");
            if counted { mask |= 1 << bit } else { hidden += 1 }
            if commonmark && ends_in_fence(&body) { ended += 1 }
        }
        masks.push(format!("{mask:x}"));
    }
    eprintln!("{hidden} hidden, {ended} counted only because the block ends with its item");
    println!("{digest}");
    for row in masks.chunks(100) { println!("{}", row.concat()); }
}
'''
head=src[:src.index('#[cfg(test)]')]
open(sys.argv[1]+'/main.rs','w').write(head.replace('//!','//')+main)
```
