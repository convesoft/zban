---
title: End a fenced code block with the list item that holds it
status: done
type: bug
priority: high
discovered_from: zb-ec346b
created_at: 2026-12-25T16:16:41Z
closed_at: 2026-12-25T16:32:53Z
---

`zban update ID -s done` succeeds although the body still has an unchecked task. A code block opened in a list item stays open until a closing fence or the end of the body, so it hides every later task item (`REQ-CLOSE-CHECKLIST`) and heading (`REQ-HANDOFF`):

````markdown
- Run this:
  ```sh
  make

- [ ] Test the result
````

zb-ec346b chose this as a simplification. The maintainer has now approved following CommonMark: the first nonblank line indented less than the block's margin ends the list item and the block, and is then read as an ordinary line. That includes a dedented closing fence, which opens a new block.

- [x] `REQ-CLOSE-CHECKLIST` states the rule, and `REQ-HANDOFF` if its wording needs it
- [x] A test through the binary refuses to close the issue above, and accepts it once the task is checked
- [x] The scanner agrees with `pulldown-cmark` on generated bodies, and the old scanner does not
- [x] Handoff detection finds a heading after such a block

## Summary of Changes

- `REQ-CLOSE-CHECKLIST` says that fenced code blocks follow CommonMark and names the simplification that stays: a paragraph line indented less than its list item ends the item. `REQ-HANDOFF` already says "outside fences" and did not need a change. `ADR-DEPENDENCIES` names `pulldown-cmark` as test-only.
- `Fences::fenced` in `src/markdown.rs` ends a block at the first nonblank line indented less than its margin and reads that line as an ordinary one. Handoff detection uses the same scanner and needed no change of its own.
- Two unit cases that encoded the old rule changed on purpose: "Inside a block, lines start and end no list items" and "A closing fence may be indented less than the opening one".
- New tests: the reproduction and a handoff heading after such a block, both through the binary, and 5,000 generated bodies compared with `pulldown-cmark`. All three fail on the old scanner.
- Ruled out: a lenient rule that lets a dedented closing fence still close its block. The exact rule is closer to CommonMark and simpler.
- Not followed, and left out of the generated bodies: a blank line right after an empty list item ends that item in CommonMark but not here. In that rare case a fenced task can count as a real one.
- Checks run: `cargo test --locked`, `pnpm run check` and `pnpm run check:assumptions`, all passing.
