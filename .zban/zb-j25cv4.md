---
title: check blames a name collision when the archive cannot be entered
status: todo
type: bug
priority: low
created_at: 2026-12-28T08:11:29Z
---

Found by the slop audit of 2026-12-27. New in the Blood version.

With `.zban/archive/` at mode 600, `check` and `check --fix` say for a misplaced issue that a file with this name already exists there. No such file exists. The real reason is that the directory cannot be entered.

## Done when

- [ ] `check` names the real reason.
- [ ] A real collision is reported as before.
- [ ] A test shows both, and `dev checks` passes.
