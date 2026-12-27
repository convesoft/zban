---
title: Run zban from tests in Blood
status: done
type: task
parent: zb-exzx6g
created_at: 2026-12-27T11:12:29Z
closed_at: 2026-12-27T11:40:00Z
---

Build what the tests in Blood need to run zban from outside, and prove it on one file of each kind.

## Tasks

- [x] Change ADR-PURE-CORE: the outside tests are Blood. Record the lost independence and how zb-exzx6g limits it.
- [x] Decide where the tests live. `dev verify guards` runs `blood test` for each of 47 guards in a copy of `src/` alone, so tests that start the program must not be part of that run.
- [x] Port the helpers of `tests/suite/common/`: disposable projects, starting zban with input and a deadline, the write pause, comparing files, and an MCP client. The `ZBAN_BIN` variable keeps its meaning.
- [x] Move `ids.rs` (2 tests), `write_pause.rs` (4) and `mcp_errors.rs` (6).
- [x] `scripts/test.sh`, `scripts/verify-contracts.mjs` and `dev test NAME` run the Blood and the remaining Rust tests, so that later groups only add files.
- [x] AGENTS.md says how to add and run such a test.

## Notes

- `std.sys.Process.run` waits for a program and `std.sys.spawn_io` does not. Not tried: whether tests can use them with only test capabilities, so that zban itself still cannot start a program (REQ-NO-GIT).
- If Blood cannot do one of these without a workaround, stop and tell the user before moving more tests.
- `scripts/` is a sensitive path, so the review is `thermo-nuclear-review`.

## Summary of Changes

`tests/` is now a Blood package named `suite`, beside the remaining Rust suite in `tests/suite/`. Only it declares `.Process`. `ids.rs`, `write_pause.rs` and `mcp_errors.rs` moved there with their 12 names and all markers. Shared helpers are in `run.blood` (starting zban, input, 60 s deadline, write pause, racing updates), `project.blood`, `json.blood`, `fixture.blood` and `client.blood` (MCP). A new test file needs no list. AGENTS.md says how to add one.

REQ-NO-GIT still holds: in a scratch copy, zban with `Process.run_status` in `main`, or in a function that provides `SystemProcess`, does not build: "package does not declare capability `.Process`". `src/package.blood` is unchanged.

Faults put into zban in a scratch copy. Each failed exactly the same tests in Rust and in Blood, and each of the 12 tests failed for at least one:

- `ids`: another default prefix; a prefix that starts with a digit.
- `write_pause`: a move without the comparison of bytes; a pause that ends at once; an ignored marker error; advice to retry after a write; a pause for an empty variable, which hangs until the deadline.
- `mcp_errors`: a relative directory accepted; `not_tags` named `not_tag`; no hint at another branch; another text for a value set and removed; `mcp --json` accepted; another code for a lost text.

Checks: `dev checks` (164 tests in `src/`, 12 in Blood and 105 in Rust in `tests/`, 32 contracts). `verification-changes` reports nothing lost, and `test-changes` 281 tests before and after, 12 of them moved. In a scratch copy, a zban that never ends, reads no input, never pauses or ignores the end of an MCP session fails its test at the deadline and leaves no process. CI on the pull request covers the workflows. `release.yml` has only a changed comment and did not run.

Tried and ruled out:

- Outside tests in `src/` with `test_caps`: `reference/guards.mjs` would run them for each guard.
- One store for both packages: Blood binds a store to one package directory.
- `errdefer child.abort()` before `finish`: the compiler refuses the later move, so `finish` borrows and `end` consumes.
- Reporting a broken helper with a failed `assert`: it skips every `defer` and could leave a hung zban behind. Helpers print the reason and fail instead.

Review of the first head found gaps, all fixed and shown with a fault in a scratch copy:

- `scripts/test.sh` without a name passed when one language ran no test, and took a failure whose message held `no matching tests` for an empty selection. It now reads the count of selected tests.
- The MCP client accepted invalid UTF-8, and `null` or an object where a list belongs. It now fails, as the Rust client does. `get_list` is the helper for lists.
- Removing the Rust files of one group would have failed Clippy with unused helpers in `common/`. That module allows them until the last step, and `main.rs` lists the files by group so that the three removals do not collide.
