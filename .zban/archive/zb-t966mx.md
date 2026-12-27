---
title: Read issue headers with Blood's yaml package
status: done
type: task
parent: zb-kwegj8
discovered_from: zb-djbzmx
created_at: 2026-12-27T08:41:28Z
closed_at: 2026-12-27T09:04:55Z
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

- [x] The user accepts the change.
- [x] Update the decision and the guide, then the reader.
- [x] Refuse byte order marks, anchors and tags in known keys, or record why not.
- [x] Compare key names, not only their number, between `yaml` and the split.
- [x] `reference/headers.mjs` and `verify:cli` pass with recorded differences. `verify:guards` is not needed: it breaks guards in `src/files.blood`, which did not change.

## Summary of Changes

`yaml` reads the header values and says whether a value can be written without quotes. zban splits the header at the lines that start a top-level key, and refuses it when the keys differ from those that `yaml` finds.

- All 1,259 issues of seven projects give the same `list`, `show` and `check` as with 2.0.0-rc.1, and `update` writes the same files.
- Only blank lines and comments may come before the first key. A review found that a header in braces could otherwise lose text of an unknown key on `update`. 9,000 random headers, updated and compared with the npm package `yaml`, showed no loss, while the build before the fix failed.
- A carriage return within a line is refused, and hexadecimal and octal integers of any size are quoted.
- Of about 39,000 generated headers, 14,779 read as the same issue as in the Rust version, 674 are refused only here, 6 below an unknown key are read only here, and none reads as another issue.
- Anchors, aliases, tags and byte order marks are refused in the whole header, as in 1.0.0. 2.0.0-rc.1 kept them below unknown keys.
- The program grows from 1.61 to 1.77 MB. `list --all` on 618 issues takes 19.3 instead of 23.3 ms.

Checks: `verify:contracts`, `check`, `check:assumptions`, `verify:cli` (366 match, 96 accepted), `reference/headers.mjs` and 200 random sessions.

Ruled out: writing headers with `yaml`. It escapes some characters in another way than 1.0.0, which would change lines that nobody edited.
