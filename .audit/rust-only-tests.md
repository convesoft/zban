# Tests that say nothing about another executable

`ZBAN_BIN=/absolute/path cargo test --locked` runs the suite against any zban
executable. This file lists the tests for which that is not enough.

| Group | Meaning | Tests |
| --- | --- | --- |
| (a) | Drives only the executable | 113 |
| (b) | Runs the executable and also uses the `zban` library | 4 |
| (c) | Exercises only Rust code, so `ZBAN_BIN` has no effect | 117 |
| Total | As `cargo test --locked` reports: 65 + 1 + 168 | 234 |

Group (c) is the 66 unit tests in `src/` and 51 tests in `tests/suite/`.
A port that passes the suite has therefore passed 117 tests, not 234.

Before this change the groups were 102, 15 and 117. Eleven tests moved from (b) to (a):

- Six in `handoff` and `lifecycle_cli::closing_and_reopening_follow_the_rules_and_move_the_file`
  used `Timestamp` to check a time. They now use `assert_time_since` in `tests/suite/common/mod.rs`.
- `mcp::outside_a_project_every_tool_needs_a_directory` compared with `zban::guide::NOTE`.
  It now holds the text itself.
- `prime::guide_names_only_commands_and_options_that_exist` parsed example words with the
  library. It now passes them to `zban list`.
- `issue_files::update_fails_with_conflict_when_another_run_replaced_the_file` and
  `issue_files::update_renames_a_new_file_over_the_issue` created and read their issue
  through the library. They now use `create` and `show`.

## What a port should know about group (a)

- The four tests in `write_pause`, and others that stop a write, need `ZBAN_TEST_PAUSE` as
  `ADR-DEBUG-PAUSE-POINT` describes it. They fail with `zban ended without pausing` otherwise.
- `simultaneous_changes` locks `.zban/` from the test, so the port must use a compatible lock.
- `cli::version_prints_the_package_version` expects the version in `Cargo.toml`.
- The guide must match `tests/snapshots/` byte for byte.
- A wrapper script must `exec` the port. Otherwise a test that kills zban kills only the wrapper.

## Group (b)

These four stay mixed. For three, the library supplies the list that the executable must
cover, and a copy of the list in the test would no longer fail when a word is added.
The fourth reads `Issue.unknown`, which no command prints.

| Test | Behaviour it protects | Verifies | How a port can cover it |
| --- | --- | --- | --- |
| `check::each_broken_project_reports_its_code_severity_and_path` | Every problem code of `check` is produced with its severity and path | REQ-CHECK | Runs as it is with `ZBAN_BIN`: the library only supplies the list of codes to cover (`ProblemCode::ALL`). Add a unit test in the port that its own code list equals this one |
| `cli_errors::each_error_code_is_produced` | Every error code is reachable and leaves the files alone | REQ-JSON-OUTPUT | Runs as it is: the library only supplies `ErrorCode::ALL`. Add a unit test in the port that its own code list equals this one |
| `issue_files::unknown_block_scalars_survive_an_update_in_indented_headers` | Unknown entries with block scalars keep their text through an update, in flush and indented headers | REQ-PRESERVE-CONTENT | Black-box part runs as it is and compares the whole file. Unit test of the port's header parser for the split into entries (`Issue.unknown`), which the executable does not print |
| `prime::guide_vocabulary_equals_the_code` | The guide names the exact types, statuses, priorities and `not_ready` reasons | REQ-AGENT-GUIDE | Runs as it is against the Rust vocabulary. Add a unit test in the port that compares its guide with its own word lists |

## Group (c)

"Black-box" is a check of the executable, "unit test" is a test inside the port. "Covered
by" names a group (a) test that already checks the behaviour. All other checks are
proposals that nobody has written or run.

### In `tests/suite/`

| Test | Behaviour it protects | Verifies | How a port can cover it |
| --- | --- | --- | --- |
| `check::findings_carry_severity_code_absolute_path_and_message` | Order, severity, code, path and full message of findings | REQ-CHECK | Black-box: `check --json` on the same project, with the same expected list |
| `ids::collision_analysis_holds_for_the_alphabet_and_length` | 32 characters and 6 places, so 2^30 IDs | ADR-RANDOM-IDS | Unit test on the port's alphabet and length |
| `ids::create_draws_again_when_the_id_exists_in_either_directory` | A taken ID is drawn again, open or archived | REQ-MERGE-SAFE-IDS | Unit test with a replaced source of random IDs. The executable cannot be told which ID to draw |
| `ids::generated_ids_match_the_pattern` | Form of new IDs, and that all 32 characters occur | REQ-MERGE-SAFE-IDS | Unit test for 5,000 draws. Black-box: `create` 20 times and check the names |
| `issue_files::blank_line_after_the_header_is_not_part_of_the_body` | Which blank line belongs to the header | REQ-ONE-FILE | Black-box: `show` gives `body` for the same files. `update --priority` and read the file for the written form |
| `issue_files::canonical_files_are_written_back_byte_identical` | A canonical file keeps its bytes, and every field is read | REQ-PRESERVE-CONTENT, ADR-MERGE-FRIENDLY-FORMAT | Black-box: change a field and change it back, compare the bytes, and compare the fields with `show`. Unit test for `Issue.unknown` |
| `issue_files::concurrent_change_fails_with_conflict_and_survives` | A file changed or removed since the read gives `conflict` | REQ-NO-LOST-UPDATES | Black-box with `ZBAN_TEST_PAUSE`: edit or remove the file at the pause. `two_file_update::a_second_file_changed_before_the_save_leaves_the_first_unwritten` does this for two files |
| `issue_files::create_and_update_reject_invalid_values_without_writing` | Invalid values are refused and nothing is written | REQ-ONE-FILE | Black-box: `create` and `update` for titles, tags and references. Unit test for values that no option can express, such as unknown keys and `closed_at` |
| `issue_files::create_never_replaces_an_existing_file` | `create` never writes over an existing file | REQ-NO-LOST-UPDATES | Unit test with a replaced source of random IDs |
| `issue_files::hand_written_header_is_rewritten_in_canonical_form` | A hand-written header is read and rewritten in canonical form | REQ-ONE-FILE | Black-box: `show` for the fields, then `update --title` and compare the whole file |
| `issue_files::loading_reports_each_broken_file_and_keeps_the_others` | 18 kinds of broken file, with code and reason, and the rest still load | REQ-DAMAGED-DATA | Black-box: `check --json` for codes and messages, `list` for the readable issue |
| `issue_files::metadata_updates_keep_body_bytes_and_unknown_keys` | An update of metadata keeps the body bytes and unknown keys | REQ-PRESERVE-CONTENT | Black-box: one `update` with the same changes, then compare the whole file |
| `issue_files::repository_backlog_is_written_back_byte_identical` | This repository's issues survive a rewrite byte for byte | REQ-PRESERVE-CONTENT | Black-box on a copy: change the priority of each issue and change it back, then compare the bytes |
| `issue_files::titles_that_look_like_other_yaml_survive_a_write_and_a_read` | 41 titles survive a write and a read | REQ-PRESERVE-CONTENT | Black-box: `create TITLE`, `show`, `update --priority`, `show` |
| `issue_files::values_outside_the_vocabulary_are_rejected` | Unknown words give `invalid_value` and name the choices | REQ-FIXED-VOCABULARY | Black-box: `list --status`, `--type` and `--priority` with those words, and compare the message |
| `lifecycle::a_failed_move_after_one_write_reports_the_saved_contents` | The error after a write whose move failed | REQ-AUTO-ARCHIVE | Black-box with `ZBAN_TEST_PAUSE`: create a file named `archive` at the pause |
| `lifecycle::a_failed_replacement_sync_marks_the_reopen_move_pending` | A failed sync names the move still to do | REQ-AUTO-ARCHIVE, ADR-DIRECTORY-SYNC | Unit test with a replaced sync operation |
| `lifecycle::a_failed_sync_after_a_move_does_not_suggest_repair` | A failed sync after a finished move suggests no repair | REQ-AUTO-ARCHIVE, ADR-DIRECTORY-SYNC | Unit test with a replaced sync operation. Black-box for one file, with `ZBAN_TEST_PAUSE`: set `.zban/archive` to mode 0300 at the pause |
| `lifecycle::a_failed_sync_after_the_first_close_marks_only_the_second_move_pending` | Two closes in one save: only the second move is pending | REQ-AUTO-ARCHIVE, ADR-DIRECTORY-SYNC | Unit test with a replaced sync operation. No command closes two issues |
| `lifecycle::a_misplaced_file_ends_where_its_new_status_belongs` | A misplaced file goes where its new status belongs | REQ-AUTO-ARCHIVE | Black-box: `update --status` on a misplaced file. `check::fix_moves_only_misplaced_files_and_deletes_only_temporary_files` covers the second part |
| `lifecycle::a_taken_target_name_fails_with_ambiguous_id_and_changes_nothing` | A move never replaces a file in the archive | REQ-AUTO-ARCHIVE | Unit test of the file module. `update` on such an ID already stops earlier with `ambiguous_id` |
| `lifecycle::an_unreadable_file_fails_with_unreadable` | A broken issue cannot be updated, and the error names the field | REQ-DAMAGED-DATA | Black-box: `update` on that file and compare code and message |
| `lifecycle::archived_issues_stay_loaded_and_closed_children_do_not_block` | Archived issues keep their relations, and closed children do not block | REQ-AUTO-ARCHIVE | Black-box: `update --status` and `show`. Partly covered by `lifecycle_cli::archived_issues_appear_everywhere_but_the_default_listing` |
| `lifecycle::changes_among_closed_statuses_keep_closed_at_and_the_archive` | `closed_at` stays from `done` to `cancelled`, and `done` checks again | REQ-AUTO-ARCHIVE | Black-box: `update --status` and `--title` on an archived file |
| `lifecycle::closing_archives_and_reopening_moves_back` | Close and reopen move the file and change only two lines | REQ-AUTO-ARCHIVE, ADR-AUTO-ARCHIVE | Black-box: the same `update --status` calls and file contents. Mostly covered by `lifecycle_cli::closing_and_reopening_follow_the_rules_and_move_the_file` |
| `lifecycle::closing_with_an_open_child_fails_names_it_and_changes_nothing` | Open children block a close and are named | REQ-CLOSE-CHECKLIST | Black-box: `update --status` for both closed statuses, and compare the message |
| `lifecycle::done_with_an_unchecked_task_item_fails_and_changes_nothing_unless_forced` | Unchecked items block `done` without `--force` | REQ-CLOSE-CHECKLIST | Black-box: `update --status done`, then with `--force`. Partly covered by `lifecycle_cli::closing_and_reopening_follow_the_rules_and_move_the_file` |
| `lifecycle::every_task_item_form_counts` | Each form of unchecked item blocks `done` | REQ-CLOSE-CHECKLIST | Black-box: `update --status done` for each body |
| `lifecycle::fences_open_blocks_only_where_markdown_opens_them` | Indented fences do not hide task items | REQ-CLOSE-CHECKLIST | Black-box: `checklist` in `show`, then `update --status done` |
| `lifecycle::forced_close_leaves_the_open_child_unchanged` | A forced close does not touch the children | ADR-NO-CASCADE, REQ-CLOSE-CHECKLIST | Black-box: `update --status cancelled --force` and compare the child's file |
| `lifecycle::one_update_can_check_the_last_item_append_a_summary_and_close` | The rules judge the issue as the update leaves it | REQ-CLOSE-CHECKLIST | Black-box: one `update` with `--replace-old`, `--append` and `--status done`. The first part is covered by `lifecycle_cli::closing_and_reopening_follow_the_rules_and_move_the_file` |
| `lifecycle::task_items_inside_fenced_code_blocks_do_not_count` | Items in fences do not block `done` | REQ-CLOSE-CHECKLIST | Black-box: `checklist` in `show`, then `update --status done` |
| `no_git::zban_starts_no_external_processes` | The Rust sources use no API that starts a process | REQ-NO-GIT | A scan of the port's own sources for its process API. Black-box: run commands under `strace -f -e trace=execve` |
| `project_layout::discovery_outside_a_project_fails` | No project gives `project_not_found` | REQ-ONE-FILE | Black-box: covered by `cli_errors::commands_outside_a_project_fail_with_project_not_found` |
| `project_layout::discovery_walks_up_to_the_nearest_project` | The nearest `config.toml` wins, and a bare `.zban/` is no project | REQ-ONE-FILE | Black-box: `create` from the nested directories, and compare the path and the prefix of the new ID |
| `project_layout::invalid_configuration_is_reported` | Four invalid configurations give `invalid_config` and name the file | REQ-ONE-FILE | Black-box: `list --json` in each project |
| `project_layout::only_markdown_files_in_the_two_directories_are_issues` | Which files count as issues | REQ-ONE-FILE | Black-box: `list --all` for the two valid issues and `check --json` for the two misnamed ones |
| `relations::a_draft_ancestor_holds_back_every_descendant` | A draft holds back all issues below it | REQ-READY, ADR-DRAFT-HOLDS-DESCENDANTS | Black-box: `not_ready` in `show`, and `list --ready`. Partly covered by `mcp::a_draft_ancestor_holds_back_its_descendants_on_both_surfaces` |
| `relations::an_id_with_two_files_is_ambiguous` | An ID with two files is `ambiguous_id` and never ready | REQ-DAMAGED-DATA | Black-box: `show`, `list --ready` and `update --add-blocked-by` |
| `relations::checking_an_id_without_a_previous_issue_still_detects_cycles` | A graph check without the old issue still finds cycles | REQ-RELATIONS | Unit test, only if the port's graph check takes the old issue as an option |
| `relations::closing_blockers_makes_dependents_ready` | Closing a blocker frees its dependents | REQ-READY | Black-box: `update --status done`, then `list --ready` and `not_ready` in `show` |
| `relations::cycles_and_blockers_on_ancestors_fail_with_cycle` | Each kind of cycle is refused and its path named | REQ-RELATIONS | Black-box: `update` and `create` with `--parent` and `--blocked-by`, and compare the message |
| `relations::deleting_a_referenced_issue_is_refused` | `delete` refuses an issue that others name | REQ-RELATIONS | Black-box: `delete` on the same project |
| `relations::each_issue_that_is_not_ready_reports_every_reason` | All `not_ready` reasons and their order | REQ-READY | Black-box: `not_ready` in `show` for each issue |
| `relations::existing_blockers_on_ancestors_do_not_block_unrelated_changes` | Old damage does not block other edits | REQ-RELATIONS | Black-box: the same edits with `update`, each on a fresh copy |
| `relations::existing_cycles_do_not_block_unrelated_changes` | An existing cycle blocks no other edit, and readiness ends | REQ-RELATIONS | Black-box: the same edits with `update`, each on a fresh copy, and `not_ready` in `show` |
| `relations::ready_list_is_ordered_by_priority_age_and_id` | Order of the ready list | REQ-READY | Black-box: `list --ready` on the same project |
| `relations::related_links_are_stored_once` | A related link is stored on one side only | REQ-RELATIONS, ADR-MERGE-FRIENDLY-FORMAT | Black-box: `update --add-related` and `--remove-related`, and compare both files. `remove_related::*` covers part |
| `relations::show_lists_reverse_relations` | `show` gives the relations from the other side | REQ-RELATIONS | Black-box: `show` on the same project |
| `relations::unknown_and_self_references_fail_with_invalid_reference` | References to unknown, broken or the same issue are refused | REQ-RELATIONS | Black-box: `update` and `create` with each relation option |
| `write_pause::library_writes_ignore_an_inherited_pause` | The Rust library ignores `ZBAN_TEST_PAUSE`; only the binary reads it | ADR-DEBUG-PAUSE-POINT | Unit test only if the port also offers a library. `ZBAN_BIN` has no effect: the test starts itself, not zban |

### Unit tests in `src/`

| Test | Behaviour it protects | Verifies | How a port can cover it |
| --- | --- | --- | --- |
| `config::tests::accepts_hand_written_toml` | Comments, CRLF, quotes and signs in `config.toml` | None | Unit test of the port's config parser |
| `config::tests::rejects_anything_else` | 19 malformed configurations, each with its message | None | Unit test with the same table. Black-box: `list` fails with `invalid_config` for each |
| `config::tests::renders_and_parses_the_default` | The default configuration text | None | Black-box: covered by `ids::init_without_prefix_writes_zb` |
| `guide::tests::calls_render_for_each_surface` | Template calls become a command or an MCP call | None | Unit test if the port keeps the template. Otherwise black-box: the snapshots in `prime::prime_prints_the_guide_inside_a_project` and `prime::mcp_server_sends_the_guide_inside_a_project` |
| `guide::tests::every_tag_is_filled_on_both_surfaces` | No template tag is left in either guide | None | Black-box: covered by the same two snapshots |
| `guide::tests::unknown_parameters_are_rejected` | A template that names an unknown parameter panics | None | Unit test if the port keeps the template. Otherwise not applicable |
| `handoff::tests::only_handoff_headings_outside_fences_count` | Which headings start a note | None | Unit test of the port's handoff parser with the same table |
| `handoff::tests::reads_the_first_section_up_to_the_next_heading` | Where a note ends and what its time is | None | Unit test of the handoff parser. Black-box: `show` gives `handoff` for a hand-written body |
| `handoff::tests::rejects_a_note_that_would_not_read_back` | A note that would be hidden by or change the body's fences is refused | None | Unit test. Black-box: partly covered by `handoff::a_body_with_an_unclosed_fence_refuses_the_note` |
| `handoff::tests::rejects_text_that_would_move_the_section_end` | A note may not hold a level 1 or 2 heading, nor be empty | None | Unit test. Black-box: partly covered by `handoff::rejects_headings_that_would_end_the_note` |
| `handoff::tests::removing_drops_the_section` | Removal keeps the text around the note | None | Unit test. Black-box: partly covered by `handoff::writes_replaces_and_removes_the_note` |
| `handoff::tests::several_sections_make_both_edits_fail` | Two notes make both edits fail | None | Black-box: covered by `handoff::several_handoff_sections_make_both_edits_fail` |
| `handoff::tests::writing_appends_or_replaces_in_place` | Exact text after a note is written or replaced | None | Unit test with a fixed time. Black-box: partly covered by `handoff::writes_replaces_and_removes_the_note` |
| `id::tests::bits_map_onto_the_alphabet` | Random bits map onto the 32 characters | None | Unit test of the port's ID generator |
| `id::tests::id_rule` | Valid and invalid IDs | None | Unit test of the ID parser. Black-box: `check` gives `invalid_filename` for a file with each name |
| `id::tests::input_ids_match_case_insensitively` | `ZB-N938CW` finds `zb-n938cw` | None | Black-box: `show` with the upper-case ID |
| `id::tests::prefix_rule` | Valid and invalid prefixes | None | Unit test. Black-box: `init --prefix` for each. `ids::init_rejects_an_invalid_prefix_without_creating_zban` covers most invalid ones |
| `issue::tests::vocabulary_is_fixed` | The words and the order of statuses, types and priorities | None | Black-box: `prime::guide_vocabulary_equals_the_code` compares the guide with the Rust lists. Unit test for the priority order |
| `lifecycle::tests::checklist_counts_task_items_outside_fences` | Checklist counts | None | Black-box: `show` gives `checklist` for the same body |
| `markdown::tests::atx_headings` | What counts as a heading and its level | None | Unit test of the port's Markdown scanner |
| `markdown::tests::blocks_that_end_with_their_item_agree_with_commonmark` | The scanner agrees with a CommonMark parser on 5,000 generated bodies | REQ-CLOSE-CHECKLIST | Unit test. Without a CommonMark parser in the port, let Rust write the bodies and expected lines to a fixture and read that |
| `markdown::tests::closing_fence_needs_the_same_character_and_enough_length` | Which line closes a fence | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::closing_fences_keep_the_margin_of_the_opening_one` | Indentation of closing fences | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::fenced_code_blocks_are_skipped` | Fenced lines are skipped | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::fences_follow_the_content_of_their_list_item` | Fences inside nested list items | None | Unit test with the same table |
| `markdown::tests::fences_in_list_items_and_line_endings` | Fences with CRLF line endings | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::fences_indented_by_four_columns_outside_list_items_open_nothing` | Indented code is no fence | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::fences_indented_by_up_to_three_columns_open_blocks` | Slightly indented fences count | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::joining_leaves_one_blank_line` | One blank line between a body and appended text | None | Black-box: `update --append` on the same bodies. Partly covered by `cli::append_joins_after_exactly_one_blank_line` |
| `markdown::tests::lines_carry_their_offsets` | Byte offsets of the lines outside fences | None | Unit test, only if the port's scanner returns offsets |
| `markdown::tests::short_runs_and_backticks_in_the_info_string_are_not_fences` | What does not open a fence | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::stored_text_ends_with_one_line_feed` | Stored text ends with one line feed | None | Black-box: `create --body` and read the file |
| `markdown::tests::task_items` | 17 lines that are or are not task items | None | Unit test with the same table. Black-box: `checklist` in `show` |
| `markdown::tests::task_lines_leave_out_only_what_both_readings_leave_out` | A doubtful fence never hides a task item | REQ-CLOSE-CHECKLIST | Unit test. Black-box: `update --status done` gives `unchecked_items`. Partly covered by `lifecycle_cli::a_task_after_an_unclosed_block_in_a_list_item_blocks_done` |
| `markdown::tests::unclosed_fence_runs_to_the_end` | An unclosed fence hides the rest | None | Unit test. Black-box: `checklist` in `show` |
| `markdown::tests::unclosed_fences_are_detected` | Whether a body ends inside a fence | None | Black-box: `update --handoff` gives `invalid_handoff`, as `handoff::a_body_with_an_unclosed_fence_refuses_the_note` checks for one body |
| `operations::tests::a_multiline_search_shows_where_the_match_starts` | Line of a match that spans lines | REQ-LIST-FILTERS | Black-box: `list --search` with a line break in the text |
| `operations::tests::appending_joins_after_one_blank_line` | Appended text joins after one blank line | None | Black-box: `update --append` on the same bodies. Partly covered by `cli::append_joins_after_exactly_one_blank_line` |
| `operations::tests::excerpts_center_the_match_in_the_original_line` | Excerpt length and centring, by character and with case folding | REQ-LIST-FILTERS | Black-box: `list --search` on the same lines. Unit test for the case folding of `İ` |
| `operations::tests::replacements_need_exactly_one_occurrence` | Exactly one occurrence, overlaps included | None | Black-box: `update --replace-old`. Partly covered by `cli_errors::each_error_code_is_produced`. The overlapping case needs a new check |
| `store::tests::a_batch_that_names_one_file_twice_writes_nothing` | An internal guard against one file twice in a batch | REQ-NO-LOST-UPDATES | Unit test of the port's file module. No command can ask for this |
| `store::tests::a_failed_init_removes_only_the_empty_directory_it_created` | A failed `init` keeps files of others | REQ-ONE-FILE | Unit test with a replaced link operation. Black-box for the last part: `init` in a directory with an empty `.zban/` gives `project_exists` |
| `store::tests::a_failed_rename_and_sync_report_the_replacement_once` | The message after a failed rename and a failed sync | REQ-AUTO-ARCHIVE, ADR-DIRECTORY-SYNC, ADR-WRITE-LOCK | Unit test with replaced rename and sync operations |
| `store::tests::a_stale_delete_keeps_the_changed_issue` | `delete` refuses a file changed since it was read | REQ-NO-LOST-UPDATES | Unit test of the file module. `delete` has no pause point, so the executable cannot be stopped there |
| `store::tests::a_vanished_source_is_a_conflict_only_before_writing` | Error code and advice when the source or target of a move changes | REQ-AUTO-ARCHIVE | Black-box with `ZBAN_TEST_PAUSE`: remove the source, or create the target, at the pause before the move. The two `write_pause::a_stale_move_*` tests cover a changed source only |
| `store::tests::a_write_proceeds_unlocked_only_where_locking_is_unsupported` | Which lock errors allow a write without a lock | ADR-WRITE-LOCK | Unit test of the port's error classification, with the same numbers per platform |
| `store::tests::check_reports_and_fix_deletes_what_interrupted_writes_leave` | `check` finds and `--fix` deletes temporary files | REQ-CHECK | Black-box: covered by `check_fix::interrupted::check_reports_and_fix_deletes_exactly_what_interrupted_writes_leave` |
| `store::tests::failed_writes_remove_their_temporary_file` | A refused write leaves no temporary file | None | Black-box: covered by `issue_files::update_fails_with_conflict_when_another_run_replaced_the_file` |
| `store::tests::init_and_create_fail_with_io_on_any_other_linking_error` | A real link error is not taken for a missing feature | ADR-CREATE-WITHOUT-HARD-LINKS | Unit test with a replaced link operation |
| `store::tests::init_and_create_rename_into_place_without_hard_links` | `init` and `create` work without hard links and replace nothing | ADR-CREATE-WITHOUT-HARD-LINKS | Unit test with a replaced link operation. Black-box only on a file system without hard links, such as exFAT |
| `store::tests::interrupted_write_leaves_the_original_and_no_partial_issue` | A process that dies before the rename changes no issue | REQ-PRESERVE-CONTENT | Black-box with `ZBAN_TEST_PAUSE`: kill at the pause, then compare the files. `check_fix::interrupted::*` leaves such files the same way |
| `store::tests::linking_falls_back_only_where_the_file_system_has_no_hard_links` | Which link errors allow the fallback | ADR-CREATE-WITHOUT-HARD-LINKS | Unit test of the port's error classification, with the same numbers per platform |
| `timestamp::tests::converts_back_to_unix_times` | Time to seconds, with a leap second | None | Unit test |
| `timestamp::tests::formats_unix_times` | Seconds to time, with leap years | None | Unit test |
| `timestamp::tests::now_is_canonical` | The current time has the stored form | None | Black-box: covered by `lifecycle_cli::closing_and_reopening_follow_the_rules_and_move_the_file` |
| `timestamp::tests::parses_only_the_canonical_form` | 3 valid and 17 invalid times | None | Unit test. Black-box: `check` gives `invalid_value` for a file with each `created_at` |
| `yaml::tests::core_schema_resolution` | Which words YAML reads as something else than text | None | Unit test with the same table |
| `yaml::tests::empty_header_has_no_entries` | Empty and comment-only headers | None | Unit test of the port's header parser |
| `yaml::tests::errors_give_file_line_numbers` | Line numbers in YAML errors | None | Black-box: the message of `check --json` for each header |
| `yaml::tests::keeps_block_scalars_whole` | Block scalars keep their lines at any indentation | None | Unit test. Black-box: mostly covered by `issue_files::unknown_block_scalars_survive_an_update_in_indented_headers` |
| `yaml::tests::rejects_yaml_outside_the_plain_subset` | 17 headers that are refused, with the reason | None | Black-box: `check --json` gives `unparseable` with the reason. Unit test with the same table |
| `yaml::tests::removes_the_mapping_indentation` | Indented headers are stored flush left | None | Black-box: covered by `issue_files::unknown_block_scalars_survive_an_update_in_indented_headers` |
| `yaml::tests::splits_entries_and_keeps_their_text` | The text and value of each header entry | None | Unit test of the header parser |
| `yaml::tests::writes_plain_only_when_it_reads_back_the_same` | When a value is quoted, and how | None | Unit test with the same table. Black-box for one-line values: `create TITLE` and read the `title:` line |
| `yaml::tests::written_scalars_read_back_unchanged` | Written values read back the same | None | Unit test. Black-box for one-line values: `create TITLE`, then `show` |
| `cli::human::tests::age_counts_whole_units` | "5 minutes ago" for the age of a note | REQ-HANDOFF | Black-box: `show` without `--json` on issues whose handoff heading holds a time that long ago |

## How the list was made

From the repository root:

```sh
sed -n '/^```python$/,/^```$/p' .audit/rust-only-tests.md | sed '1d;$d' | python3 -
```

A test drives the executable when it fails with an empty `ZBAN_BIN`, which `zban_bin()`
refuses. It uses the library when its function, or a helper it calls, names something
from `zban::`. The script prints the counts, then group, name, markers and library names
for (b) and (c). The descriptions above are written by hand.

```python
import re,subprocess,os,glob
def mask(s):
    # blank strings, chars and comments so that braces and names in them do not count
    pat=re.compile(r'//[^\n]*|/\*.*?\*/|b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|\'(?:\\.[^\']*|[^\'\\])\'',re.S)
    return pat.sub(lambda m:re.sub(r'[^\n]',' ',m.group()),s)
files={os.path.basename(p)[:-3]:p for p in glob.glob('tests/suite/*.rs') if not p.endswith('main.rs')}
files.update({'common':'tests/suite/common/mod.rs','common::cli':'tests/suite/common/cli.rs','common::mcp':'tests/suite/common/mcp.rs'})
units={}  # (mod,name) -> (masked text, raw lines before)
imports={}; libs={}
for mod,p in files.items():
    raw=open(p).read(); m=mask(raw)
    libs[mod]=set()
    for u in re.finditer(r'\buse zban::(.*?);',m,re.S):
        libs[mod]|=set(re.findall(r'\w+',u.group(1)))-{'self'}
    for f in re.finditer(r'^( *)(?:pub(?:\(crate\))? )?(?:fn|struct|enum|const|type|static) (\w+)',m,re.M):
        if len(f.group(1))>4: continue
        i=f.end(); depth=0; k=i
        while True:
            c=m[k]
            if c in '([{': depth+=1
            elif c in ')]}':
                depth-=1
                if depth==0 and c=='}': break
            elif c==';' and depth==0: break
            k+=1
        units.setdefault((mod,f.group(2)),'')
        units[(mod,f.group(2))]+=m[f.start():k+1]
names={}
for mod,n in units: names.setdefault(n,set()).add(mod)
def imported(mod):
    raw=mask(open(files[mod]).read()); out={}
    for u in re.finditer(r'\buse (?:crate::common|super)(.*?);',raw,re.S):
        t=u.group(1); src='common'
        q=re.match(r'::(cli|mcp)::',t)
        if q: src='common::'+q.group(1)
        for w in re.findall(r'\w+',t): out[w]=src
    return out
imps={mod:imported(mod) for mod in files}
def uses(mod,n,seen):
    if (mod,n) in seen: return set()
    seen.add((mod,n)); t=units[(mod,n)]; r=set()
    if re.search(r'\bzban::',t): r|=set(re.findall(r'\bzban::[\w:]+',t))
    w=set(re.findall(r'(?<![.\w])\w+',t))
    r|=w&libs[mod]
    # a lower-case name counts where it is called: a variable may share a helper's name
    for x in set(re.findall(r'\b(?:[A-Z]\w*|[a-z_]\w*(?=\())',t)):
        if x==n: continue
        if (mod,x) in units: r|=uses(mod,x,seen)
        elif x in imps[mod] and (imps[mod][x],x) in units: r|=uses(imps[mod][x],x,seen)
    for x in re.findall(r'crate::common::(\w+)',t):
        if ('common',x) in units: r|=uses('common',x,seen)
    return r
listed=re.findall(r'^(\S+): test$',subprocess.run(['cargo','test','--locked','--','--list'],capture_output=True,text=True).stdout,re.M)
out=subprocess.run(['cargo','test','--locked','--no-fail-fast','--','--test-threads=2'],capture_output=True,text=True,env={**os.environ,'ZBAN_BIN':''}).stdout
drives=set(re.findall(r'^test (\S+) \.\.\. FAILED',out,re.M))
def split(t):
    # a test in a module nested in a suite file, such as check_fix::interrupted
    mod,_,n=t.rpartition('::'); first=mod.split('::')[0]
    return (first,n) if (first,n) in units and not mod.endswith('::tests') else (mod,n)
g={'a':[],'b':[],'c':[]}
for t in listed:
    mod,n=split(t)
    suite=mod in files and (mod,n) in units
    lib=uses(mod,n,set()) if suite else {'src unit test'}
    k='c' if t not in drives else ('b' if lib else 'a')
    g[k].append((t,sorted(lib)))
raws={m:open(p).read() for m,p in files.items()}
def marks(t):
    mod,n=split(t)
    if (mod,n) in units: s=raws[mod]
    else:
        mod=mod.removesuffix('::tests'); s=open('src/'+mod.replace('::','/')+'.rs').read()
    i=re.search(r'\bfn '+n+r'\(',s).start()
    above=s[:i].rsplit('\n\n',1)[-1]
    return re.findall(r'@mara (?:verifies|enforces) (\S+)',above)
for k in 'abc':
    print(k,len(g[k]))
print('total',sum(map(len,g.values())),'listed',len(listed),'distinct',len(set(listed)))
for k in 'bc':
    for t,l in g[k]: print(k,t,','.join(marks(t)) or '-', ' '.join(l)[:90],sep='\t')
```
