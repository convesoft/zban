---
title: Stop at an unreadable nested .zban/ instead of using the parent project
status: done
type: bug
created_at: 2026-12-28T08:11:22Z
closed_at: 2026-12-28T08:49:38Z
---

When a nested project's `.zban/` exists but cannot be read (for example mode 000), `nearest_root` in `src/files.blood` treats it as absent and walks up. `create` then writes the issue into the parent project and exits 0, and `list` and `check` silently use the parent. This contradicts `REQ-ONE-FILE`: use the nearest `.zban/`.

Goal: any failure to look at `.zban/config.toml` other than "it is not there" stops with an `io` error that names the path, exit 1, and nothing is written. A missing `.zban/` and one without a configuration behave as before.

Out of scope: an issue file that links to an unreadable target (`is_issue_kind`).

## Done when

- [x] A test with the real binary shows that `create`, `list`, `check` and a nested `init` fail with `io` at an unreadable `.zban/` and write nothing
- [x] Below directories without any project, commands still fail with `project_not_found`
- [x] `dev checks` passes
- [x] `dev verify guards` passes

## Summary of Changes

The search for the nearest project passes over a `.zban/config.toml` only when it is not there (`NotFound`, `NotDir`) or is no regular file. Any other failure stops with `io` and names the path. `init` looks for the enclosing project before it creates anything, because that search can now fail. `REQ-ONE-FILE` says so.

Ruled out: looking for the enclosing project after `init` has created the new one, as before, because `init` would then report an error after writing. Also ruled out: ignoring the failure in `init`, because it would report that there is no enclosing project.

Checks: the new test `an_unreadable_nested_project_stops_commands_before_they_write` failed on the old binary (`list` exited 0) and passes now. `dev checks` passed with 171 and 128 tests. `dev verify guards` caught all 47 guards, in several calls because a restart of the host interrupted two of them.
