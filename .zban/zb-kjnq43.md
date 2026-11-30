---
title: Add debug-build pause points to the write path for tests
status: in-progress
type: task
parent: zb-ybvth5
blocked_by:
  - zb-0v9qnw
created_at: 2026-11-30T15:47:32Z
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
- [ ] Show that a release build contains none of it: with the variable set a write completes without creating `paused`, and the release binary does not hold the variable's name. Put this check where a release build already exists, and say in the summary where

## Done when

- [x] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Notes

The release check (last task) belongs in `.github/workflows/release.yml`: `ci.yml` builds no release binary, and the `build` job of `release.yml` builds every release target. That file is being changed by #69 (zb-e7vs4j), which had not merged when this branch was pushed, so the step was not added. Add it, after #69 merges, between "Smoke-test the binaries" and "Write the third-party licenses" in the `build` job. It passed `actionlint` 1.7.12 with `shellcheck` 0.11.0 in a copy of the workflow, and its script passed against a local release binary and failed, both at the `grep` and at the pause, against a debug binary:

```yaml
      # A release build holds none of the pause point of a debug build
      # (ADR-DEBUG-PAUSE-POINT): no binary holds the bytes `ZBAN_TEST_`, the
      # start of every test hook's variable, and on the runner's own target a
      # write with ZBAN_TEST_PAUSE set ends without creating `paused`.
      - name: Check that the binaries hold no test hooks
        shell: bash
        env:
          NATIVE_TARGET: ${{ matrix.targets[0] }}
        run: |
          set -euo pipefail
          for target in $TARGETS; do
            if LC_ALL=C grep -aq ZBAN_TEST_ "target/$target/release/zban"; then
              echo "::error::The $target binary holds ZBAN_TEST_"
              exit 1
            fi
          done
          zban="$GITHUB_WORKSPACE/target/$NATIVE_TARGET/release/zban"
          pauses="$RUNNER_TEMP/pauses"
          mkdir "$pauses" "$RUNNER_TEMP/pause-check"
          cd "$RUNNER_TEMP/pause-check"
          # Runs zban with ZBAN_TEST_PAUSE set and fails unless it ends
          # within 30 s, having created no `paused`.
          ends() {
            ZBAN_TEST_PAUSE="$pauses" "$zban" "$@" &
            pid=$!
            for _ in $(seq 1 300); do
              kill -0 "$pid" 2> /dev/null || break
              sleep 0.1
            done
            if kill -0 "$pid" 2> /dev/null || [ -e "$pauses/paused" ]; then
              kill "$pid" 2> /dev/null || true
              echo "::error::zban $1 paused with ZBAN_TEST_PAUSE set"
              exit 1
            fi
            wait "$pid"
          }
          ends init
          ends create "Pause check"
          "$zban" list | grep -F "Pause check"
```
