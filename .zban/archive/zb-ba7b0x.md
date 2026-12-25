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

zb-ec346b chose this as a simplification. The maintainer has approved changing it. A task in doubt now counts: a line is left out only if it lies in a code block both when blocks end with their list item, as in CommonMark, and when they run on to a closing fence.

- [x] `REQ-CLOSE-CHECKLIST` states the rule
- [x] A test through the binary refuses to close the issue above, and accepts it once the task is checked
- [x] The reading that ends blocks with their item agrees with `pulldown-cmark` on generated bodies, and the old one does not
- [x] No body that blocked `done` before stops blocking it, and handoff notes read as before

## Summary of Changes

- `task_lines` in `src/markdown.rs` runs the scanner twice, once for each reading, and leaves out only lines that both put in a block. `Checklist::of` uses it. Because the old reading still takes part, no task that counted before is hidden.
- Handoff detection keeps the old reading, so existing notes read as before. A heading after an unclosed block in a list item is still not found, and writing a note there is refused.
- `ADR-DEPENDENCIES` names `pulldown-cmark` as test-only.
- New tests: the reproduction through the binary, a table of bodies on which the readings differ, and 5,000 generated bodies compared with `pulldown-cmark`.
- Measured on 200,000 random bodies without lazy continuation lines, with 116,498 real tasks according to `pulldown-cmark`: the old rule hid 17,525, ending blocks with their item 35, and both together 10. The rest need thematic breaks like `- - -`.
- Ruled out: only ending blocks with their item, as in CommonMark. Where the scanner takes a line for a list item that is none, such as `- - -`, a closing fence then opens a new block and hides tasks that counted before. It also made existing handoff notes swallow the next section or disappear. The review of the first version found this.
- Ruled out: a lenient rule in which a dedented closing fence still closes its block. It hides more tasks than the rule above and can still hide ones that counted before.
- Not followed: an example task in a block can count as a real one when the two readings disagree, for example after a dedented closing fence. Close the block inside its item, or force the change.
- Checks run: `cargo test --locked` (234 tests), `pnpm run check` and `pnpm run check:assumptions`, all passing.
