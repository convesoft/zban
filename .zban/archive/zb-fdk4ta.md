---
title: Move the tests of commands, lists and handoff notes to Blood
status: done
type: task
parent: zb-exzx6g
blocked_by:
  - zb-pyqad2
created_at: 2026-12-27T11:12:29Z
closed_at: 2026-12-27T12:20:56Z
---

Move these files of `tests/suite/` to Blood with the helpers of zb-pyqad2: `cli.rs`, `cli_errors.rs`, `cli_list.rs`, `tags.rs` and `handoff.rs`. That is 38 tests.

Follow the rules in zb-exzx6g. The other two groups can run at the same time. Add a helper that only this group needs next to its tests, and change shared helpers only if you must.

## Done when

- [x] Each test has a Blood counterpart with the same assertions and markers, or a recorded reason to drop it.
- [x] Deliberate faults fail the Rust test and its counterpart, at least one for each file. They are listed here.
- [x] The moved Rust files are gone, and `dev checks` passes.

## Summary of Changes

The 38 tests are in `tests/cli_tests.blood` (12), `tests/cli_errors_tests.blood` (6), `tests/cli_list_tests.blood` (7), `tests/tags_tests.blood` (2) and `tests/handoff_tests.blood` (11), with their names and markers. No test is dropped, no shared helper changed, and the five Rust files are gone.

51 faults put into zban, one at a time, in a scratch copy, with both versions run on each build. Every one of the 38 tests failed for at least one fault in both languages. 50 faults gave the same result in both, one of them that no test failed.

- `cli`: another version; `create` ignores `-C`; `init` names no enclosing project, or the outermost one; a replacement takes the first of several matches; an append keeps blank lines; closing with unchecked items; `--body -` stored as text; removed blockers kept; unchanged issues rewritten; no archiving; two blank lines between issues.
- `cli_errors`: no arguments exit with 0; no hint for an unknown ID; usage errors exit with 1, or print to standard output; `conflict` reported as `io`; no project gives `not_found`; no warning for a duplicate ID; no warnings for humans.
- `cli_list`: excerpt lines counted from 0; several `--tag` must all match; `--not-tag` ignored; `-t` renamed; an unknown parent lists nothing; no child counts; closing over an ambiguous child.
- `tags`: a hyphen at the end accepted; invalid tags to remove accepted only over MCP, or only on the command line.
- `handoff`: a new note appended beside the old one; a level 1 heading starts a note, or does not end one; headings in code blocks count; no check that the note reads back; a note written without any check; an indented fence opens a block; several notes accepted; no time in `list`; no age; closing removes the note; `prime` or the MCP instructions hold the issue.
- Shape of the output, for all files: `null` for no warnings; `null` or an object for no issues; `false` for no time of a note; a second document; an extra key; invalid UTF-8.

The two that need a word:

- Allowing a level 2 heading in a note, with the read-back check left in place, fails no test in either language: that check refuses it too. Without both checks, `rejects_headings_that_would_end_the_note` fails in both.
- Invalid UTF-8 at the end of the output fails 29 tests in Rust and the same 29 and two more in Blood (`each_error_code_is_produced` and the MCP test of `tags`), because the Blood helpers check every output.

The Blood tests are stricter in one more point: comparing JSON values also compares the text of numbers.

Checks: `dev checks` (164 tests in `src/`, 50 in Blood and 67 in Rust in `tests/`, 32 contracts). `verification-changes` reports nothing lost, and `test-changes` 281 tests before and after, 38 of them moved. The counts in AGENTS.md stay as they were until the last step of zb-exzx6g.

Tried and ruled out: passing the command line and the MCP client to the shared `tags` steps without naming the failure of the callback. Blood cannot infer it, so the calls name `suite.Broken`.

The review of the first head found four gaps, all fixed:

1. A list of issues that became an object with the keys `0`, `1` passed three tests. `suite.get` finds a position only in a list now (zb-hskh3m).
2. The Rust tests sent the arguments of MCP tools with sorted keys, so `tags` came before `title`. The Blood test sent them the other way round, and a server that drops tags before the title passed. `suite.parse` sorts the keys of each object now, also in the arguments that the client sends.
3. A zban that a signal ended after it printed its error passed one test. `finish` fails for it now (zb-hskh3m).
4. Another order of keys in an answer failed a test, although no requirement promises one. The sorting of 2 fixes this too.
