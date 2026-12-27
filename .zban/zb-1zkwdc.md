---
title: Use Blood's cli package for options and help
status: todo
type: task
parent: zb-kwegj8
discovered_from: zb-djbzmx
created_at: 2026-12-27T08:41:28Z
---

Use `cli` from Blood's standard library for options, help and usage errors, before 2.0.0. `src/command.blood` and `src/help.blood` have 709 lines, and no reason for a parser of our own is recorded.

A trial with `update` and `show` on Blood 0.0.24 took the same options: `--json` and `-C` before and after the command, `--body "- item"`, repeated and conflicting options. The errors use nearly the same words, and the exit status is 2.

## Contracts

- No requirement changes. REQ-JSON-OUTPUT fixes the code `usage` and the exit status 2, not the wording.
- ADR-BLOOD-DEPENDENCIES says that zban writes its argument parser. Change that sentence first.

## Tasks

- [ ] Update ADR-BLOOD-DEPENDENCIES.
- [ ] Replace the parser and the help. Keep `--json` errors as one JSON document.
- [ ] Decide on what `cli` adds: `--help-all` and `--completions`. ADR-SMALL-SCOPE limits new surface.
- [ ] An option can take the next option as its value, as in `--status --force`. Check that the value is still refused.
- [ ] `verify:cli` accepts each changed text with a reason. Compare size and speed.

## Done when

- [ ] The two files are clearly shorter, or the issue records why not and is cancelled.
