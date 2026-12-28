---
title: check blames a name collision when the archive cannot be entered
status: done
type: bug
priority: low
created_at: 2026-12-28T08:11:29Z
closed_at: 2026-12-28T09:27:38Z
---

Found by the slop audit of 2026-12-27. New in the Blood version.

With `.zban/archive/` at mode 600, `check` and `check --fix` say for a misplaced issue that a file with this name already exists there. No such file exists. The real reason is that the directory cannot be entered.

## Done when

- [x] `check` names the real reason.
- [x] A real collision is reported as before.
- [x] A test shows both, and `dev checks` passes.

## Summary of Changes

`misplaced` in `src/check.blood` treated every error of `Project.destination` as a taken name. Now only `ambiguous_id` reads as one. Any other error keeps the finding `misplaced` and gives its own message, such as `<path>: Permission denied (os error 13)`.

`check --fix` still stops with an `io` error that names the path. Its behaviour did not change.

Checks:

- `a_misplaced_file_names_why_it_cannot_move` in `tests/check_tests.blood` covers the closed archive with `check` and `check --fix`, and a real collision. It failed on the old code and passes now. It also passes as root in a user namespace, where the part about permissions is skipped.
- The debug binary, run by hand in a project with the archive at mode 600, with a real collision, and with a free name.
- `dev checks` passed on Linux. macOS is untested.

Ruled out:

- Changing `Project.destination`: it already returns the right code and message.
- Skipping the whole test as root: the collision part does not depend on permissions.
