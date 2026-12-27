---
title: Delete the comparison with the Rust version and the Rust toolchain
status: done
type: task
parent: zb-exzx6g
blocked_by:
  - zb-fdk4ta
  - zb-je29s5
  - zb-hskh3m
  - zb-jpa0gf
  - zb-cgmsa1
created_at: 2026-12-27T11:12:29Z
closed_at: 2026-12-27T13:54:07Z
---

With all outside tests in Blood, delete the comparison with the Rust version, as ADR-REFERENCE-CHECK says, and what is left of Rust.

## Tasks

- [x] Run `dev verify cli`, `reference/sessions.mjs` and `reference/headers.mjs` one last time on the candidate and note the results here.
- [x] Give each `@mara` marker and each case of `reference/cases.mjs` that no test covers a test in Blood, or record why not.
- [x] Delete `reference/` except `guards.mjs`, `tests/` as far as it is Rust, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.config/nextest.toml` and `src/testdata/issue_cases.rs` if nothing reads it. Keep `issue_cases_tests.blood`.
- [x] Remove Rust from `ci.yml`, `targets.yml`, `release.yml`, `dev.toml`, `.berth.toml`, `package.json`, `.mara/config.toml`, AGENTS.md and the README. `main` requires the CI check "Format and clippy" by name, so ask the user before renaming it.
- [x] Retire ADR-REFERENCE-CHECK or reduce it to `guards.mjs`.
- [x] `dev checks` passes without `cargo` on `PATH`.
- [x] A dry run of `release.yml` passes after the merge.

## Notes

- `.github/` and `scripts/` are sensitive paths, so the review is `thermo-nuclear-review`.
- Hyperfine for the benchmark is installed with cargo today. Name another way or keep that one line.

## The last comparison (2026-12-27)

At commit f855511, against the last Rust version (commit 9a6cbc7):

- `dev verify cli`: 363 of 462 cases match, 99 differ as `accepted.json` listed, none otherwise.
- `node reference/sessions.mjs src/zban 20261227 300`: 300 sessions (seeds 20261227 to 20261526) with 9,043 operations, none failed.
- `node reference/headers.mjs src/zban`: 14,779 headers read as the same issue, 23,867 refused by both, 674 refused only by zban, 6 that only zban reads, no faults.

## Coverage

The cases, accepted differences and generators by behaviour, with the Blood tests that notice a change:

| Behaviour | Tests |
| --- | --- |
| Headers, scalars, IDs, timestamps, bodies and file texts | `src/`: `issue_tests`, `header_tests`, `id_tests`, `timestamp_tests`, `markdown_tests` with the recorded Rust results in `testdata/issue_cases_tests` |
| Usage errors, error codes and the order of faults | `src/command_tests`, `src/update_tests`, `src/vocabulary_tests`, `tests/cli_errors_tests`, `tests/request_faults_tests`, `tests/mcp_errors_tests` |
| Relations, closing, archiving, body edits, handoff notes | `src/relations_tests`, `src/lifecycle_tests`, `src/update_tests`, `src/handoff_tests`, `tests/lifecycle_cli_tests`, `tests/cli_tests` |
| Lists, search, `show`, `check` and its repairs | `src/list_tests`, `src/check_tests`, `src/project_tests`, `tests/cli_list_tests`, `tests/check_tests`, `tests/check_fix_tests` |
| Text output for people | new: `tests/human_output_tests` |
| Input from standard input: line endings, UTF-8, length | new: a test in `src/command_tests`; the last part of `tests/mcp_session_tests` |
| Permissions of new files, linked issues, linked `.zban/`, unreadable files | new: four tests in `tests/issue_files_tests` |
| MCP protocol answers, message length, read-only hint, changes by others between two calls | new: `tests/mcp_session_tests`; more in `tests/mcp_tests` |
| The type set by an update | extended: `src/lifecycle_tests` |
| Histories of many changes (`sessions.mjs`) | A command keeps no state between processes, so the tests of each operation cover these. The MCP server is the exception, and `tests/mcp_session_tests` covers it. |

41 deliberate faults in a scratch copy, one at a time: 39 are caught, at least 15 of them only by a new or extended test. The first two gaps below are the other two.

Left uncovered:

- The descriptions in the tool schemas, apart from being there. They advise the model, and no requirement fixes their words.
- An argument that is not UTF-8 (`usage`) and a project path that is not. The test helpers start zban with text only.
- The words of `--help` and of usage errors from Blood's `cli`. ADR-BLOOD-DEPENDENCIES accepts the package's form.
- `"_meta": null` and a response that a client sends unasked. Nothing promises an answer.

`@mara` markers: no contract has fewer links than at b8ab1ad, and 14 `verifies` links are new. 281 tests became 292, none is gone.

## What was deleted

- `reference/`, the Rust helpers in `tests/suite/`, the Cargo files, `rust-toolchain.toml` and `src/testdata/issue_cases.rs`, which nothing read any more. The recorded results stay. `.config/nextest.toml` was already gone.
- `reference/guards.mjs` became `scripts/verify-guards.mjs`, next to `verify-contracts.mjs`. ADR-GUARD-CHECK replaces ADR-REFERENCE-CHECK, which is retired.
- Rust in the workflows, `dev.toml`, `.berth.toml`, `package.json`, `.mara/`, AGENTS.md and the README. `targets.yml` no longer compares the release program with 1.0.0. It inspects that program and tests a debug build for the target.
- The CI check "Format and clippy" is now "Check". The user agreed. The required name in the settings of `main` changes right before the merge.
- For the benchmark, AGENTS.md names the release download of Hyperfine 2.0.0, because Ubuntu's package is version 1.19.

Rust is still named where it is history: the README on versions up to v1.0.0, retired and explaining decisions, comments that explain a rule or an expected value by the Rust version, archived issues and `.audit/`.

## Tried and ruled out

- Keeping `reference/` for `guards.mjs` alone: a folder with one file, under a name that no longer fits.
- Keeping `[code.languages.rust]` so that `verification-changes` stays comparable. The comparison instead ran on a copy of this commit with the old `.mara/config.toml`, which changes only what is scanned.
- Reading the fault runs by their exit status alone. In copies without `.zban/`, two tests always fail, so the names of the failing tests decided.

## Checks

- With a `PATH` without `cargo`, `rustc`, `rustup` and `rustfmt`: `dev setup`, `dev build`, `dev doctor`, `dev checks` (165 tests in `src/`, 127 in `tests/`, 32 contracts) and `dev verify guards '^sync'` pass.
- `scripts/lint-workflows.sh` passes.
- `verification-changes` and `test-changes` against b8ab1ad: complete, no loss. The `review` rows are the three decisions edited here.
- Not run: `release.yml` and `targets.yml`, and macOS. The dry run of `release.yml` follows the merge, so its box is open.

## Review of the first head

Two gaps, both fixed:

1. A search in titles that ignores the case of letters outside ASCII had no test. `list_prints_a_row_for_each_issue` searches for `üNÏCODE` now, and fails for a build that folds only ASCII in titles.
2. Nothing tested a failing command on the optimized program any more, because the comparison did that. `targets.yml` and `release.yml` now run the outside tests against the release program too, 118 of 127. The other 9 need the pause of a debug build and have the tag `pause`. A release build that always exits with 0 fails 52 of them.

## Summary of Changes

Rust is gone from the repository (#157). `reference/`, the Rust helpers, the Cargo files and the Rust steps in CI are deleted, `scripts/verify-guards.mjs` stays, and 11 new tests cover what only the comparison checked.

- The last comparison found no unexpected difference. `dev checks` passed without `cargo` on `PATH`.
- `targets.yml` passed on the branch before the merge: https://github.com/convesoft/zban/actions/runs/52116405930
- The dry run of `release.yml` after the merge passed on all four systems, macOS included: https://github.com/convesoft/zban/actions/runs/52116917497

This replaces "Not run" under Checks above. The approaches ruled out are listed above.
