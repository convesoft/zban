---
title: Read issue headers with Blood's yaml package
status: draft
type: task
parent: zb-kwegj8
discovered_from: zb-djbzmx
created_at: 2026-12-27T08:41:28Z
---

Read issue headers with Blood's `yaml` package instead of our strict parser. A draft until the user accepts the contract change.

## Trial on Blood 0.0.24

`yaml` read the values, and about 15 lines of our own split the header into entries at the lines that start a key. The two must find the same number of keys.

- All 1,257 issues of the seven projects on the user's machine read the same.
- Of about 39,000 generated headers none read as another issue. 169 are read although the Rust version refused them: 157 with a byte order mark, 6 with an empty anchor and 6 with an empty tag.
- Headers that 2.0.0-rc.1 refuses and 1.0.0 read, such as `title: >-`, are read again.
- `src/header.blood` shrinks from 376 to 248 lines. The writer stays ours. The program grows from 1.31 to 1.38 MB. `list --all` on 618 issues took 18.6 instead of 23.2 ms.
- 157 of 162 Blood tests pass. The other five fix the strict format and its messages.

## Contracts

- REQ-ONE-FILE and REQ-PRESERVE-CONTENT stay. Unknown keys kept their exact text in the cases tried.
- ADR-BLOOD-DEPENDENCIES: replace the strict subset by YAML as `yaml` reads it, and the reason for rejecting the package.
- "Editing the header" in the user guide: drop most of the limits.
- Lost: hints such as "put the value in double quotes". The messages of `yaml` name the line and the problem.
- Lost: below an unknown key, a list whose `]` is in the first column makes the file unreadable. YAML forbids it, and zban reads it today.

## Tasks

- [ ] The user accepts the change.
- [ ] Update the decision and the guide, then the reader.
- [ ] Refuse byte order marks, anchors and tags in known keys, or record why not.
- [ ] Compare key names, not only their number, between `yaml` and the split.
- [ ] `reference/headers.mjs`, `verify:cli` and `verify:guards` pass with recorded differences.
