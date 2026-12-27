---
title: Use Blood's cli package for options and help
status: done
type: task
parent: zb-kwegj8
discovered_from: zb-djbzmx
created_at: 2026-12-27T08:41:28Z
closed_at: 2026-12-27T08:53:54Z
---

Use `cli` from Blood's standard library for options, help and usage errors, before 2.0.0. `src/command.blood` and `src/help.blood` have 709 lines, and no reason for a parser of our own is recorded.

A trial with `update` and `show` on Blood 0.0.24 took the same options: `--json` and `-C` before and after the command, `--body "- item"`, repeated and conflicting options. The errors use nearly the same words, and the exit status is 2.

## Contracts

- No requirement changes. REQ-JSON-OUTPUT fixes the code `usage` and the exit status 2, not the wording.
- ADR-BLOOD-DEPENDENCIES says that zban writes its argument parser. Change that sentence first.

## Tasks

- [x] Update ADR-BLOOD-DEPENDENCIES.
- [x] Replace the parser and the help. Keep `--json` errors as one JSON document.
- [x] Decide on what `cli` adds: `--help-all` and `--completions`. ADR-SMALL-SCOPE limits new surface.
- [x] An option can take the next option as its value, as in `--status --force`. Check that the value is still refused.
- [x] `verify:cli` accepts each changed text with a reason. Compare size and speed.

## Done when

- [x] The two files are clearly shorter, or the issue records why not and is cancelled.

## Summary of Changes

`cli` reads the arguments, writes the help and words the usage errors. The options are declared on `CreateRequest`, `ListRequest` and `UpdateRequest`, which the MCP tools also read. `src/help.blood` is gone and `src/command.blood` has 307 lines instead of 515.

- `--help-all` and `--completions SHELL` come with `cli`. ADR-BLOOD-DEPENDENCIES records that zban does not promise them.
- `cli` lets an option take the next one as its value. zban refuses that, except for free text, because `--status --json` would lose the `--json`. The review found this.
- `--directory` may be given once and `-C=DIR` is refused. With `cli` alone, both could write to another project. The review found this too.
- Flags such as `--json` and `--force` may be given twice, and `--version` also works after a command. A short option takes its value as `-t bug` or `-tbug`, no longer as `-t=bug`.
- Compared with 2.0.0-rc.1, the program grows from 1.31 to 1.61 MB and a `list` of an empty project takes 1.0 instead of 0.6 ms.

Checks: `verify:contracts` (166 Blood and 117 Rust tests, 32 contracts, 0 problems), `check`, `check:assumptions`, `verify:cli` (358 match, 104 accepted) 200 random sessions, and 10,000 random command lines whose exit status and output kind match the Rust version except where a free text takes the next word or a flag is repeated. CI on the pull request covers macOS no more than before: not at all.

Ruled out: rewriting `-t=bug` before `cli` reads it, because no document ever named that form.
