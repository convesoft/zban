---
title: Share the integration test helpers in tests/common
status: done
type: task
priority: low
parent: zb-ybvth5
blocked_by:
  - zb-ys313f
  - zb-10p5bw
created_at: 2026-11-22T14:29:23Z
closed_at: 2026-12-01T11:18:21Z
---

Found by the architecture audit after milestone zb-v90b0k, at e1c9354. Structural debt, and the first step before the test files are split.

The test binaries repeat their scaffolding: `CONFIG` is in ten files; the JSON runners and readers (`run_json`, `ok`, `error_code`, `ids`, `listed`, `shown`) are written again in six; the hand-written issue builders (`issue` or `file_text`, `open`, `archived`, `project`) in seven; and `tests/mcp.rs` has a preamble of about 165 lines (`Surfaces`, `fixture`, `unify_times`) next to `tests/common/mcp.rs`. See `tests/common/mod.rs`, `tests/common/mcp.rs`, and the heads of `tests/cli.rs`, `tests/mcp.rs`, `tests/lifecycle_cli.rs`, `tests/handoff.rs`, `tests/check.rs`, `tests/no_git.rs`, `tests/issue_files.rs`, `tests/lifecycle.rs`, `tests/relations.rs` and `tests/prime.rs`.

## Tasks

- [x] Move the shared CLI, JSON and fixture helpers into `tests/common/mod.rs`, and the shared CLI fixture into `tests/common/cli.rs`
- [x] Move `Surfaces`, `fixture`, the fixture IDs, `unify_times`, `ids` and `error_code` from `tests/mcp.rs` into `tests/common/mcp.rs`
- [x] Use them from the existing test files, changing no test's meaning

## Done when

- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass, with the same number of tests as before
- [x] `zban check` reports no errors

## Summary of Changes

- `tests/common/mod.rs` now holds the helpers that several test binaries repeated: `CONFIG`, the project builders `project`, `empty_project` and `library_project`, the issue builders `issue` and `file_text`, the paths `open` and `archived`, `read`, `files`, `id`, `load_one`, the JSON runners `run_json`, `run_json_with`, `document`, `ok`, `error_code`, `error_of`, `keys`, and the readers `ids`, `listed`, `shown` and `check_json`. Every test file that repeated one of them uses the shared one: `check`, `check_fix`, `cli`, `handoff`, `issue_files`, `lifecycle`, `lifecycle_cli`, `mcp`, `no_git`, `prime`, `relations`, `remove_related`, `request_faults`, `self_reference` and `tags`. Helpers that differ in meaning stay in their file (for example `handoff`'s `files` and `read`, `lifecycle_cli`'s `files`, `remove_related`'s `run`, `simultaneous_changes`' `run`).
- `tests/common/cli.rs` holds the fixture of `tests/cli.rs` and its IDs, ready for the split in zb-96pxdd.
- `tests/common/mcp.rs` holds `Surfaces`, the parity `fixture` and its IDs, `unify_times` and `error_code`, moved from `tests/mcp.rs`.
- The shared waits now end: `zban`, `zban_with_input`, `racing_updates` and the MCP `Client` (each response, `finish` and its drop) wait at most `DEADLINE` (60 s). On that path the `zban` process is killed and the test fails with a message naming the command or MCP method. The drop of a `Client` kills a hung server without panicking, since it can run while a failed test unwinds.
- No existing public item of `tests/common/mod.rs` or `tests/common/mcp.rs` was renamed or removed; nothing under `src/` changed. Every `// @mara implements` marker stays on its test (141 before and after).

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass. `cargo test` reports the same counts per binary as on `main` (08b3aae): lib 57, main 0, check 8, check_fix 3, cli 24, handoff 9, ids 5, issue_files 15, lifecycle 13, lifecycle_cli 4, mcp 13, no_git 2, prime 16, project_layout 6, relations 11, remove_related 3, request_faults 2, self_reference 4, simultaneous_changes 5, tags 2, write_pause 2, doctests 0. With `DEADLINE` set to zero for a manual run, `no_git` and `tags` failed at once with the deadline messages for a CLI run and for the MCP `initialize`, and left no `zban` process behind. `zban check` reports no problems; `pnpm mara project fix`, `schema validate` and `project validate` report 0 errors.

## Decisions made

- One shared `ids`, returning `Vec<String>`, serves both the CLI and the MCP tests; `tests/mcp.rs` compares with it as before, so `common::mcp` gets no second form returning `&str`.
- `DEADLINE` is 60 seconds, the limit `tests/write_pause.rs` already uses: far above any normal run, short enough to end a hung test run.
- `zban_with_input` writes standard input on its own thread and ignores a broken pipe, so a `zban` that ends or hangs without reading its input cannot block the test before the deadline applies.
- Files that fix some arguments of a shared builder keep a one-line wrapper (`check`'s `issue`, `relations`' `issue`, `handoff`'s `project`) rather than repeating the arguments at every call.
- These are test-internal choices, so no Mara item records them.

- Review fixes: `racing_updates` gives each round one deadline from its start, and a guard kills and reaps every run of the round on a timeout or any panic. The MCP `Client` writes its messages on its own thread, and its deadline starts before the write, so a server that stops reading fails the request at the deadline. A `Client` dropped outside a panic now fails the test when the server does not exit within the deadline, and still kills it quietly while a test unwinds. Checked with stand-ins: a stopped server given a 4 MB request, and a stopped server at shutdown (each failed at a 3 s deadline with its message, and the server was gone), and eight runs left blocked on their input (all killed and reaped). `cargo fmt`, `cargo clippy`, `cargo test` (same counts per binary), `pnpm mara project validate` and `zban check` pass.
