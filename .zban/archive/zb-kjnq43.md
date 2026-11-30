---
title: Add debug-build pause points to the write path for tests
status: done
type: task
parent: zb-ybvth5
blocked_by:
  - zb-0v9qnw
created_at: 2026-11-30T15:47:32Z
closed_at: 2026-11-30T18:15:21Z
---

Tests of interrupted writes need to stop a real `zban` process at a known point, and today they cannot. `VER-ISSUE-FILES` and `VER-CHECK` check the temporary file of an interrupted write only below the CLI, with a file that the test stages itself (`interrupted_write_leaves_the_original_and_no_partial_issue` and `check_reports_and_fix_deletes_what_interrupted_writes_leave` in `src/store.rs`); see zb-ym7w1t.

Mara solved the same problem with pause points that exist only in debug builds. Use it as the model: `ADR-DEBUG-PAUSE-POINT` and `DES-WRITE-PROCEDURE` in `docs/authoring/writes.mara.md` of https://github.com/convesoft/mara, the code in `crates/mara/src/hooks.rs` (`value`, `path`, `pause`) and its use in `crates/mara/tests/write_pauses.rs`. In short: when an environment variable names a directory, a debug build creates a file `paused` there, written whole, and goes on once that file is gone; a release build reads no such variable and holds none of the names.

The orchestrator proposed this on 2026-11-30, after the maintainer pointed to Mara's write code. It is provisional until the maintainer has read the review issue of this milestone. It puts test-only code into the binary, which weighs against `GOAL-SMALL-TOOL`, so it needs a decision item of its own.

Do this after zb-0v9qnw, which changes the same file (`src/store.rs`).

## Tasks

- [x] Record the decision as a new ADR in `docs/decisions.mara.md`, with the options it rejects (no hook, so tests that race; tests below the CLI only), and relate it to the items it justifies
- [x] Add the pause to the write path of `src/store.rs`, in debug builds only: after a temporary file is fully written and before it is renamed or linked into place. Add a second point inside the exclusive lock only if a test of this milestone needs it
- [x] Keep it to this mechanism: no general fault injection, no new dependency (`ADR-DEPENDENCIES`) and no external process (`REQ-NO-GIT`)
- [x] Show through the real binary that a write stops at the pause point and completes once `paused` is removed
- [x] Show that a release build contains none of it: with the variable set a write completes without creating `paused`, and the release binary does not hold the variable's name. Put this check where a release build already exists, and say in the summary where

## Done when

- [x] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

- `src/pause.rs` (new): the pause point. The variable `ZBAN_TEST_PAUSE` is named only in one `cfg(debug_assertions)` function; in a release build that function returns `None`, so the variable is never read and its name is not in the binary. When it names a directory, the write creates `paused` there, whole (staged under another name and renamed), holding the temporary file's path, and waits until `paused` is gone. An empty value counts as unset.
- `src/store.rs`: one call at the end of `Staged::write`, after the temporary file is written and synced and before any lock, rename or link. Init, create and update pause there; moves and deletes write no temporary file. Nothing that is read or written, or when, changed. `src/lib.rs` registers the module.
- `tests/write_pause.rs` (new, debug builds only): through the real binary, a create and an update stop with their temporary file complete and the issue file unchanged, and complete once `paused` is removed; an empty value does not pause. The test fails when the variable's name is changed or the empty-value filter is dropped.
- The release check lives in `.github/workflows/release.yml`, in the `build` job, as the step "Check that the binaries hold no test hooks", after "Smoke-test the binaries". It fails when any release binary of the job's targets holds the bytes `ZBAN_TEST_`, and runs `init` and `create` of the runner's own target with `ZBAN_TEST_PAUSE` set, failing unless each ends within 30 s without creating `paused`. Its script passed against a local release build and failed against a debug build, both at the byte search and at the pause. The Release workflow's build jobs on the pull request run it on every target.
- Mara: new `ADR-DEBUG-PAUSE-POINT` (justifies `DES-SHARED-CORE`), a paragraph in `DES-SHARED-CORE`, a sentence in `VER-ISSUE-FILES`.

## Decisions made

- One pause point, at the end of `Staged::write`, outside any lock; no test of this milestone needs a second one inside the exclusive lock.
- `paused` holds the temporary file's path, for zb-ym7w1t.
- A failure to create `paused` fails the write with `io`, so a test cannot race unnoticed.
- Every test hook's variable starts with `ZBAN_TEST_`, so the release check's byte search covers later hooks too.
- The release check is in `release.yml`, because `ci.yml` builds no release binary.
- Whether `REQ-NO-GIT` needs a clause for the `paused` file of debug builds is left open for the maintainer in zb-frbvjb; the requirement is unchanged.

## Checks run

`cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` (also with `--release`), `cargo test`, `pnpm mara project fix`, `pnpm mara schema validate` and `pnpm mara project validate` (0 errors), `zban check` (no problems) and `mise x actionlint@1.7.12 shellcheck@0.11.0 -- actionlint` all pass, after merging `origin/main` at f060bdb. CI on the pull request runs the new workflow step on all release targets.
