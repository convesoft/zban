---
title: Read tasks and headings with Blood's md package
status: done
type: feature
parent: zb-kwegj8
discovered_from: zb-djbzmx
created_at: 2026-12-27T08:41:28Z
closed_at: 2026-12-27T09:40:14Z
---

Blood ships an `md` package that reads GitHub Flavored Markdown. With it, zban counts as a task what GitHub shows as one, and no longer needs its own scanner for fences and list items. The user accepted the change of both contracts.

## Contracts that change

- REQ-CLOSE-CHECKLIST: "a task in doubt counts" becomes "a task is what Markdown shows as one". `- [ ]text` without a space, an empty `- [ ]`, and tasks in HTML or indented code no longer stop an issue from closing. Numbered and quoted tasks do.
- REQ-HANDOFF: a line of `---` right below text makes that text a level 2 heading. An existing note ends there, and such a new note is refused.

## Tasks

- [x] The user decides.
- [x] Update both requirements, ADR-BLOOD-DEPENDENCIES and the guide, then the reader.
- [x] Compare with an independent parser and with the real issues.
- [x] `verify:contracts`, `check`, `check:assumptions` and `verify:cli` pass, with recorded differences.

## Summary of Changes

`md` finds the tasks and headings of a body. `src/markdown.blood` has 121 lines instead of 268, now 156 with the fixes below.

- Of 1,259 issues in seven projects one differs: nine lines that start with `- [x]- [ ]` are no tasks.
- 40,000 random bodies were compared with `mdast-util-from-markdown` and its GitHub extension. 98 % agree on tasks and handoff notes. The rest are layouts that the two parsers read differently. In most of them `md` finds a numbered task that the other one misses.
- `md` 0.0.24 misses a task nested in a list item that holds nothing but a link definition (`- [a]: b`). No issue has one.
- The program grows from 1.78 to 2.20 MB. `list --all` on 618 issues takes 24 instead of 20 ms. Fifteen kinds of hard bodies with up to 300,000 characters cause no delay.

- A review found that a note starting with a byte order mark could hide the tasks after it. A note is now checked below its heading, as it stands in the body, must read back exactly as given and be the only one. About 1,000 accepted notes in random bodies kept all other text and tasks, also after a later append and a second note.
- `--append` trims only spaces, tabs and line endings before the new text. It used to drop all Unicode white space, which can turn text such as `<pre` and a no-break space into an open block that hides the appended tasks.
- 390 random sessions match the Rust version. Three bodies in `reference/sessions.mjs` were reworded, because they held a numbered task, a task after a bare carriage return and one in indented code, which count differently on purpose. `src/markdown_tests.blood` pins these.

- A note may not leave a block open in a list item either. 5,000 accepted random notes were compared with the independent parser: a task appended at any indentation never fell into an open block.

Ruled out: keeping the test that compared the scanner with a CommonMark parser on 5,000 bodies. It checked the scanner, which is gone.
