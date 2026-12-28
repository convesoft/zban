---
title: A linked issue with an unreadable target disappears without a warning
status: done
type: bug
priority: low
created_at: 2026-12-28T08:11:29Z
closed_at: 2026-12-28T09:46:37Z
---

Found by the slop audit of 2026-12-27. Also in 1.0.0.

When `.zban/zb-eeeeee.md` is a symlink and its target cannot be reached for lack of permission, `list` leaves the issue out without a warning, `check` finds no problem and `show` says `not_found`. `is_issue_kind` in `src/files.blood` treats "cannot look" like "is not a file". `REQ-DAMAGED-DATA` asks for a warning and for `unreadable`.

## Done when

- [x] `list` warns about the skipped file, `check` reports it and `show` says `unreadable`.
- [x] A dangling link and a link to a directory behave as before.
- [x] A test shows both, and `dev checks` and `dev verify guards` pass.

## Summary of Changes

An entry `*.md` that cannot be examined, for any reason other than that nothing is there, now counts as an issue file. Reading it then gives the reason, so `list` warns, `check` reports `unparseable` and `show` fails with `unreadable`, as for other unreadable files. A dangling link and a link to a directory behave as before.

Ruled out: a code word of its own, because for the reader this is one more file that cannot be read. Also ruled out: stopping with `io`, as for an unreadable nested `.zban/`, because `REQ-DAMAGED-DATA` asks to keep working with the other issues.

Checks run: the new test `a_link_whose_target_cannot_be_examined_is_reported` failed on the old code and passes now. It also uses a link to itself, which root cannot follow either. `dev checks` passed (297 test results, 33 contracts). `dev verify guards` caught all 48 guards in three parts. All on Linux; macOS is untested.
