---
title: Moving an issue breaks a link that another issue file has to it
status: todo
type: bug
discovered_from: zb-fhc88p
created_at: 2026-12-28T08:22:05Z
---

Goal: no issue disappears when the file that it links to moves.

An issue file can be a symbolic link to another issue file, such as `.zban/zb-aaaaaa.md` -> `zb-bvctjr.md`. Closing the second one with `update --status done`, or `check --fix`, moves the file, and the link then leads nowhere. `list` leaves the first issue out, and `check` prints `No problems found.`. An absolute link breaks the same way. zb-fhc88p only covers the move of the link itself.

## Done when

- [ ] It is decided whether to refuse the move, to report a link that leads nowhere in `check`, or to accept this
- [ ] A test covers the decision
