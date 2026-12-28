---
title: Moving an issue breaks a link that another issue file has to it
status: done
type: bug
discovered_from: zb-fhc88p
created_at: 2026-12-28T08:22:05Z
closed_at: 2026-12-28T09:49:16Z
---

Goal: no issue disappears when the file that it links to moves.

An issue file can be a symbolic link to another issue file, such as `.zban/zb-aaaaaa.md` -> `zb-bvctjr.md`. Closing the second one with `update --status done`, or `check --fix`, moves the file, and the link then leads nowhere. `list` leaves the first issue out, and `check` prints `No problems found.`. An absolute link breaks the same way. zb-fhc88p only covers the move of the link itself.

## Done when

- [x] It is decided whether to refuse the move, to report a link that leads nowhere in `check`, or to accept this
- [x] A test covers the decision

## Summary of Changes

Decision: report the link (`ADR-REPORT-BROKEN-LINKS`, `REQ-CHECK`).

- `check` reports a link that leads nowhere as `unparseable`, only when its name is an issue ID. Lock files of Emacs, such as `.#zb-aaaaaa.md`, stay silent.
- `check --fix` runs a new check after its repairs and reports what is on disk, because its own moves can break links. A file that changed or vanished since the first read no longer ends the run with `conflict` (`REQ-NO-LOST-UPDATES`). The new check reports its state, by the configuration that is there then.
- `list`, `show` and `update` behave as before. The user guide and the error table say so.

Ruled out:

- Refusing the move: it covers only the moves of zban, while `git mv`, a deletion or a merge breaks a link as well.
- Accepting it: `No problems found.` would hide a lost issue.
- Rewriting the link: an interruption between the move and the new link would need guards of its own.
- A warning in `list`: `check` is the place for the integrity of the project.
- A new code word, command or option: `unparseable` already means that an issue file cannot be read.

Checks run: `dev checks` passed (302 test results, 34 contracts). The three new tests of links and vanished files and the changed outcomes in `a_linked_issue_is_read_and_a_directory_is_not` and `a_stale_move_by_check_leaves_a_reopened_issue_in_place` failed on the old code. The latter expected the `conflict` that this change removes, and still checks that no update is lost. `dev verify guards` caught all 48 guards in three parts. macOS is untested.
