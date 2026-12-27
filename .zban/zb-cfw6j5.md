---
title: Decide whether Blood's md package reads tasks and handoffs
status: draft
type: task
parent: zb-kwegj8
discovered_from: zb-djbzmx
created_at: 2026-12-27T08:41:28Z
---

Should zban read tasks and handoff headings with Blood's `md` package? The recommendation is no. A draft until the user decides.

## Trial on Blood 0.0.24

- `src/markdown.blood` shrinks from 268 to 118 lines. The program grows from 1.31 to 1.65 MB. The speed is the same.
- 1 of 1,257 issues differs: nine lines that start with `- [x]- [ ]` are no tasks for `md`.
- 155 of 162 Blood tests pass.

## Contracts that would change

- REQ-CLOSE-CHECKLIST: "a task in doubt counts" would become "what Markdown shows as a task counts". `- [ ]text` without a space, an empty `- [ ]`, and tasks in HTML or indented code would no longer stop an issue from closing. `1. [ ]` and quoted tasks would.
- REQ-HANDOFF: a line of `---` right below text makes that text a level 2 heading. An existing note with one would be cut off there, and such a new note would be refused.

The rule for tasks in doubt exists so that zban does not close unfinished work. Saving 150 lines is not worth weakening it.

## Tasks

- [ ] The user decides. If no, cancel this issue and record the reason in ADR-BLOOD-DEPENDENCIES.
