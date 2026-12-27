---
title: Move the tests of MCP, the guide and check to Blood
status: done
type: task
parent: zb-exzx6g
blocked_by:
  - zb-pyqad2
created_at: 2026-12-27T11:12:29Z
closed_at: 2026-12-27T12:16:39Z
---

Move these files of `tests/suite/` to Blood with the helpers of zb-pyqad2: `mcp.rs`, `request_faults.rs`, `prime.rs`, `check.rs` and `check_fix.rs`, with the snapshots in `tests/snapshots/`. That is 36 tests.

Follow the rules in zb-exzx6g. The other two groups can run at the same time. Add a helper that only this group needs next to its tests, and change shared helpers only if you must.

## Done when

- [x] Each test has a Blood counterpart with the same assertions and markers, or a recorded reason to drop it.
- [x] Deliberate faults fail the Rust test and its counterpart, at least one for each file. They are listed here.
- [x] The moved Rust files are gone, and `dev checks` passes.

## Summary of Changes

The 36 tests of `mcp.rs` (8), `request_faults.rs` (2), `prime.rs` (16), `check.rs` (7) and `check_fix.rs` (3) are now `tests/*_tests.blood`, with the same names and markers. None was dropped. The snapshots keep their bytes, and `ZBAN_UPDATE_SNAPSHOTS=1` still rewrites them. No shared helper changed. New helpers for this group are `tests/repository.blood` (the root of the checkout and a copy of its `.zban/`) and `tests/entries.blood` (`is_file`, `moved`).

One test runs on other data: `this_repository_loads_the_guide` runs `zban prime` on a copy of this repository's `.zban/`, where the Rust test used the real one.

## Faults

Each fault was put into the source of zban in a scratch copy, built with `scripts/blood build` and run against both suites. All 44 failed exactly the same tests of this group in Rust and in Blood, and each of the 36 tests failed for at least one.

- `mcp`: a renamed tool; `directory` required; an excerpt one character shorter; over MCP, `search` ignored, `show_issues` in reverse order, `no_handoff` ignored or a check with errors returned as a failure; no `ancestor_draft`; `not_tags` ignored beside `tags`; no hint at `directory`; `directory` ignored.
- `request_faults`: the project loaded before the values are checked; `remove_tag` unchecked.
- `prime`: another word in the CLI guide or in the MCP guide; `""` instead of `null` outside a project; a failure for an invalid configuration; success for a missing directory; no guide for a project with an archive; in the guides, an unknown type, option, value, command, tool parameter or parameter type, a missing option or positional argument, another section, heading or advice on `draft`, and 400 more characters; a longer note; a tool parameter without an option.
- `check`: `unknown_key` as an error; a double `related` link reported on the other issue; another text for a clean project; `zban-*.tmp` taken for a temporary file; another text or a failure for a taken target; a file name instead of the path; archived issues reported as duplicates; `io` instead of `project_not_found`.
- `check_fix`: temporary files kept; a moved file reported at its old path.

A missing or changed snapshot also fails its test.

Checks: `dev checks` (164 tests in `src/`, 48 in Blood and 69 in Rust in `tests/`, 32 contracts). `verification-changes` and `test-changes` against `main` report no loss: 281 tests before and after, 34 of them moved. They call the two interrupted-write tests of `check_fix` unclear, because those left the inner Rust module `interrupted`. Read by hand, both keep their names, assertions and markers.

Tried and ruled out: JSON texts of tool calls built with `std.json`, because raw texts with the IDs in them read more like the calls and stay as short as the Rust `json!`.

Review of the first head found five gaps, all fixed. Faults 1 to 4 passed the first version of the Blood tests, or could, and fail now:

1. A position in a path of `get`, such as `issues.0`, also found the key `0` of an object. It now needs a list.
2. A zban that a signal ended after it printed a valid document could pass where a test ignores the status. `finish` now fails for it. `interrupt` waits by itself.
3. A handoff heading without its closing parenthesis passed the comparison of both surfaces.
4. An option or value of the guide that starts with a letter outside ASCII was not checked.
5. A quote in the temporary directory broke the JSON texts that name it. `suite.escaped` writes a path into one.

1, 2 and 3 are in the shared helpers, so they hold for the other groups too.
