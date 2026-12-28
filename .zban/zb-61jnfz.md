---
title: A linked issue with an unreadable target disappears without a warning
status: todo
type: bug
priority: low
created_at: 2026-12-28T08:11:29Z
---

Found by the slop audit of 2026-12-27. Also in 1.0.0.

When `.zban/zb-eeeeee.md` is a symlink and its target cannot be reached for lack of permission, `list` leaves the issue out without a warning, `check` finds no problem and `show` says `not_found`. `is_issue_kind` in `src/files.blood` treats "cannot look" like "is not a file". `REQ-DAMAGED-DATA` asks for a warning and for `unreadable`.

## Done when

- [ ] `list` warns about the skipped file, `check` reports it and `show` says `unreadable`.
- [ ] A dangling link and a link to a directory behave as before.
- [ ] A test shows both, and `dev checks` and `dev verify guards` pass.
