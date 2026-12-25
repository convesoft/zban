---
title: End a fenced code block with the list item that holds it
status: in-progress
type: bug
priority: high
discovered_from: zb-ec346b
created_at: 2026-12-25T16:16:41Z
---

`zban update ID -s done` succeeds although the body still has an unchecked task. A code block opened in a list item stays open until a closing fence or the end of the body, so it hides every later task item (`REQ-CLOSE-CHECKLIST`) and heading (`REQ-HANDOFF`):

````markdown
- Run this:
  ```sh
  make

- [ ] Test the result
````

zb-ec346b chose this as a simplification. The maintainer has now approved following CommonMark: the first nonblank line indented less than the block's margin ends the list item and the block, and is then read as an ordinary line. That includes a dedented closing fence, which opens a new block.

- [ ] `REQ-CLOSE-CHECKLIST` states the rule, and `REQ-HANDOFF` if its wording needs it
- [ ] A test through the binary refuses to close the issue above, and accepts it once the task is checked
- [ ] The scanner agrees with `pulldown-cmark` on generated bodies, and the old scanner does not
- [ ] Handoff detection finds a heading after such a block
