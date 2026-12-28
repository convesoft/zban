---
title: Strengthen 13 tests that miss a break and correct stale texts
status: done
type: task
created_at: 2026-12-28T08:13:29Z
closed_at: 2026-12-28T08:28:31Z
---

An audit on 2026-12-27 broke the program on purpose and found 13 places where the tests meant for a rule stayed green. It also found comments and documents that no longer match the code.

## Goal

Each of these tests fails when its rule breaks, and the texts are right again. The program behaves as before.

Out of scope: the texts at the top of `src/files.blood` and `scripts/verify-guards.mjs`, which other work covers.

## Done when

- [x] Each of the 13 tests fails with its break in the program and passes without it. The list is in the summary.
- [x] The stale texts are corrected, and `AGENTS.md` states no test counts.
- [x] `mara project fix`, `schema validate` and `project validate` report no errors.
- [x] `dev checks` passes.

## Summary of Changes

Each break below was made in a scratch copy of the program. The named test failed at the new check and passed again once the break was undone.

| Test | Break |
| --- | --- |
| `src/header_tests.blood`, a header that YAML or zban cannot place | The check that the header is a mapping is gone |
| `src/header_tests.blood`, lines below an unknown key | `-` with a tab no longer counts as a list item |
| The same | A lone `-` no longer counts as a list item |
| The same | A tab no longer starts a blank line or comment |
| `src/create_tests.blood`, invalid requests in a fixed order | The status is parsed before the title is checked |
| `src/create_tests.blood`, one new file where its status belongs | Every new issue goes to the archive |
| `src/pause_tests.blood`, publishes the path and waits | `Pause.Dir` does nothing |
| `src/command_tests.blood`, each tool | Unknown arguments pass for `show_issues`, `create_issue`, `delete_issue` or `check_issues` (four breaks) |
| `src/files_tests.blood`, a rename that fails midway | No directory is synced after a failed rename |
| `tests/tags_tests.blood`, both tests | Removing one tag clears all |
| `tests/handoff_tests.blood`, show and list report the note | The age counts from `created_at`, in `show` or in `list` (two breaks) |
| `tests/issue_files_tests.blood`, new files have the permissions | Files ask for `0644` or directories for `0755` (two breaks) |
| `tests/remove_related_tests.blood`, a failed removal | An append beside a link removal is dropped |

Corrected texts: ADR-BLOOD-DEPENDENCIES, RISK-PRE-ALPHA-LANGUAGE, and comments in `.mara/rules/grounding.dl`, `bench/cli.mjs`, `src/relations.blood`, `tests/mcp_errors_tests.blood` and `tests/handoff_tests.blood`. A body with a task below a list item that holds only a link definition now counts one task, so the exception in ADR-BLOOD-DEPENDENCIES is gone.

Checks: `mara project fix`, `schema validate` and `project validate` without errors, and `dev checks`.

Ruled out: one exact age in the handoff test, because a day may end while it runs. It accepts the age before and after the calls.

The test counts in `AGENTS.md` were removed on `main` by #179 or #180, so this change no longer touches that file. The test of file modes runs with umask 000 and 022, because a zban that adds permissions back shows only under the second.
