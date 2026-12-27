---
title: Move the tests of writes, relations and files to Blood
status: done
type: task
parent: zb-exzx6g
blocked_by:
  - zb-pyqad2
created_at: 2026-12-27T11:12:29Z
closed_at: 2026-12-27T12:27:53Z
---

Move these files of `tests/suite/` to Blood with the helpers of zb-pyqad2: `lifecycle_cli.rs`, `issue_files.rs`, `remove_related.rs`, `relation_errors.rs`, `self_reference.rs`, `simultaneous_changes.rs`, `two_file_update.rs`, `project_layout.rs` and `no_git.rs`. That is 31 tests.

Follow the rules in zb-exzx6g. The other two groups can run at the same time. Add a helper that only this group needs next to its tests, and change shared helpers only if you must.

## Done when

- [x] Each test has a Blood counterpart with the same assertions and markers, or a recorded reason to drop it.
- [x] Deliberate faults fail the Rust test and its counterpart, at least one for each file. They are listed here.
- [x] The moved Rust files are gone, and `dev checks` passes.

## Summary of Changes

The nine files are now `tests/<name>_tests.blood`, with the same 31 names and `@mara verifies` markers. No test was dropped. The Rust files and their block in `tests/suite/main.rs` are gone. `dev checks` ran 164 tests in `src/`, 43 in Blood and 74 in Rust in `tests/` (before: 164, 12 and 105).

`tests/writes.blood` holds what only this group shares: `is_file`, `read_path`, `assert_no_temporary_files`, and `names` and `snapshot`, which fail for a name that is not UTF-8. `suite.names` leaves such a name out, which Rust did not. One shared file changed: `tests/package.blood` declares `.Scheduler`, which threads need.

How the harder tests kept their strength:

- `simultaneous_changes`: 8 workers and 8 readers, each a thread of the operating system, with the same counts of updates and reads as in Rust. The test itself changes the issue until the last reader has ended. In two runs each it replaced the issue 1,801 and 1,909 times (Rust: 1,163 and 972) and moved it through 6,525 and 6,191 cycles (Rust: 3,803 and 4,043). The locks are `flock` on `.zban/`, held by the test.
- `two_file_update`: the same two pauses, and the read-only archive through `chmod`, which Blood does not offer.
- `no_git`: the same commands and comparison. Like the Rust test, it does not observe started processes.
- JSON documents are compared with their key order, which Rust ignored.

### Faults

Each was built into zban in a scratch copy with the normal toolchain and run against all 31 tests in both languages. Except for one, each failed exactly the same tests in Rust and in Blood. Each of the 31 tests failed for at least one fault.

- replace without comparing the bytes: `issue_files.update_fails_with_conflict_when_another_run_replaced_the_file`, `simultaneous_changes.parallel_updates_of_one_issue_lose_none`, `two_file_update.a_second_file_changed_before_the_save_leaves_the_first_unwritten`.
- compare only the first file: `two_file_update.a_second_file_changed_before_the_save_leaves_the_first_unwritten`.
- reads take no lock: `simultaneous_changes.reads_see_an_issue_that_another_process_closes_and_reopens`, `simultaneous_changes.reads_wait_for_a_write_but_not_for_another_read`.
- reads take the exclusive lock: `simultaneous_changes.reads_wait_for_a_write_but_not_for_another_read`.
- replacing takes no lock: `simultaneous_changes.parallel_updates_of_one_issue_lose_none`, `simultaneous_changes.replacing_moving_and_deleting_wait_for_the_lock`.
- moving takes no lock: `simultaneous_changes.replacing_moving_and_deleting_wait_for_the_lock`.
- deleting takes no lock: `simultaneous_changes.replacing_moving_and_deleting_wait_for_the_lock`.
- temporary files count as issues: `simultaneous_changes.reads_see_an_issue_that_another_process_closes_and_reopens`, `simultaneous_changes.reads_see_an_issue_that_another_process_replaces`.
- write in place: 9 tests, in `issue_files` (2), `lifecycle_cli` (1), `no_git` (1), `remove_related` (1), `simultaneous_changes` (1), `two_file_update` (3).
- replace each file before staging the next: 23 tests, in `issue_files` (3), `lifecycle_cli` (5), `no_git` (1), `remove_related` (3), `self_reference` (3), `simultaneous_changes` (3), `two_file_update` (5).
- a failed init leaves .zban: `issue_files.init_that_cannot_write_its_configuration_leaves_no_zban`.
- a half made replacement reports only the failed file: `two_file_update.a_rename_that_fails_after_the_first_names_what_was_replaced`.
- a failed move hides the written files: `two_file_update.a_move_that_fails_after_both_files_were_written_says_so`.
- an own parent counts as child: `self_reference.a_self_parented_issue_is_not_its_own_child`, `self_reference.mutations_of_a_self_parented_issue_return_the_written_state`.
- the result shows the state before the write: 11 tests, in `lifecycle_cli` (3), `remove_related` (3), `self_reference` (3), `two_file_update` (2).
- a self link is stored on the other issue: `remove_related.mcp_removes_a_self_link_with_or_without_an_append`, `two_file_update.removing_a_self_link_writes_the_issue_once_with_the_other_edits`.
- links on damaged issues are ignored: `remove_related.a_failed_removal_writes_none_of_the_other_changes`, `remove_related.removing_a_link_that_a_damaged_issue_may_store_fails_on_both_surfaces`.
- a damaged issue always refuses the removal: `remove_related.a_link_stored_on_the_readable_side_is_removed_and_an_unknown_one_is_ignored`.
- closing does not archive: 9 tests, in `issue_files` (1), `lifecycle_cli` (4), `no_git` (1), `simultaneous_changes` (1), `two_file_update` (2).
- --all leaves out closed issues: `lifecycle_cli.archived_issues_appear_everywhere_but_the_default_listing`, `lifecycle_cli.listings_report_checklist_progress`, `no_git.every_command_works_outside_git_and_writes_only_inside_zban`, `simultaneous_changes.reads_see_an_issue_that_another_process_closes_and_reopens`.
- a new issue may be done with open tasks: `lifecycle_cli.creating_done_with_an_unchecked_item_fails_and_cannot_be_forced`.
- tasks are found line by line: `lifecycle_cli.a_task_after_an_unclosed_block_in_a_list_item_blocks_done`.
- the listing shows no progress: `lifecycle_cli.listings_report_checklist_progress`.
- the last child is named first: `relation_errors.updates_name_the_same_cycle_and_descendant_on_every_run`.
- init accepts an existing project: `project_layout.init_creates_the_project_once`.
- init ignores the directory: `project_layout.init_uses_the_directory_option`.
- a write leaves a log beside .zban: `no_git.every_command_works_outside_git_and_writes_only_inside_zban`, `remove_related.a_link_stored_on_the_readable_side_is_removed_and_an_unknown_one_is_ignored`.
- a write leaves a file beside .zban whose name is not UTF-8: `no_git.every_command_works_outside_git_and_writes_only_inside_zban`, `remove_related.a_link_stored_on_the_readable_side_is_removed_and_an_unknown_one_is_ignored`. Only in Blood: `remove_related.a_failed_removal_writes_none_of_the_other_changes`.
- unknown entries are lost: `issue_files.unknown_block_scalars_survive_an_update_and_indented_headers_are_refused`.

### Tried and ruled out

- `suite.zban` or `assert` in a thread: the compiler refuses `std.sys.Env` and `std.test.Asserts` there. The main thread prepares the command, and a thread returns what went wrong.
- A narrower bundle than `suite.World` in the shared helpers, for the same reason.
- `std.sys.Fs.write` for the changes during the reads: it syncs each file, which leaves fewer changes for the reads to meet.

Compared with its base, `verification-changes` reports nothing lost, and `test-changes` 281 tests before and after, 31 of them moved. CI on the pull request covers the workflows.

The review of the first head found two gaps, both fixed:

1. The tests of the lock started zban with an open pipe as its standard input. A zban that waited for input looked like one that waited for the lock, so a `delete` with only a shared lock passed. `suite.start` gives zban no input now, as the Rust tests did.
2. A failed `assert` skips each `defer`, so a zban that still ran was left behind. Checks made while a zban runs use `suite.require` now, which ends the test with a failure that runs them, also in the tests of the pause point.

Every group now shares `names` and `snapshot`, which fail for a name that is not UTF-8, and one `is_file`. No Rust test is left after this change, so `scripts/test.sh` and `scripts/verify-contracts.mjs` run only Blood, and `.config/nextest.toml` is gone. `scripts/test.sh` takes a NAME and no option of `cargo test`. The rest of the Rust goes with zb-ry54d2.
