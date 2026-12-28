---
title: check --fix breaks an issue that is a relative link
status: done
type: bug
created_at: 2026-12-28T08:11:29Z
closed_at: 2026-12-28T08:57:44Z
---

Goal: no issue disappears when `zban check --fix` repairs a project (`REQ-CHECK`).

An issue file may be a symbolic link. When it is a relative link in the wrong directory, `check --fix` renames the link between `.zban/` and `.zban/archive/` without changing its target. The link then leads nowhere, `list` and `show` no longer find the issue, and `check` prints `No problems found.`

A move that would break a relative link should not happen: the link stays where it is and works, and `check --fix` reports it with the reason and exits 1. Absolute links and regular files move as before.

## Done when

- [x] `check --fix` leaves a misplaced relative link in place, in both directions, reports `misplaced` with the reason and exits 1
- [x] It still moves an absolute link
- [x] Closing and reopening a linked issue through `update --status` keeps the issue readable, for relative and absolute links
- [x] The guard is in `scripts/verify-guards.mjs` and a test catches its broken form
- [x] `dev checks` and `dev verify guards` pass

## Summary of Changes

- `move_file` in `src/files.blood` leaves a relative link where it is, checked under the write lock. `check` then reports `misplaced` with the reason and what to do, and exits 1.
- `update` needed no change: it replaces a link with a regular file before the move. A test now covers closing and reopening, for relative and absolute links.
- Updated `REQ-CHECK` and the user guide. Added the guard `move: a relative link stays`.

Ruled out: retargeting the link. It would need a new link under a temporary name, a rename over the target and the removal of the old link, so an interruption between them needs its own guards. Refusing is one check before the rename.

A link to another issue file still breaks when that file moves, which is filed as zb-hvazpz.

Checks run: `dev checks`, and `dev verify guards` in disjoint parts, because a restart stopped the first run (48 of 48 guards caught).

After the first review: when the file cannot be inspected, `move_file` fails with `io` and moves nothing. A link whose target cannot be read as UTF-8, even an absolute one, also stays, because Blood gives no text for it. The message now says that the link may lead elsewhere, which is true for both. `dev checks` passed again (297 results, 33 contracts).
