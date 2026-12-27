---
title: Lint the workflows in CI
status: done
type: task
priority: low
discovered_from: zb-yfsv2w
created_at: 2026-12-25T16:28:53Z
closed_at: 2026-12-27T11:24:47Z
---

CI does not check its own workflow files. The release fixes #37 and #62 were in code that pull requests do not exercise. The dry run of a release caught the fault behind #62, and actionlint passes that broken workflow, so linting complements the dry run and does not replace it.

## Done when

- [x] CI runs a pinned actionlint on `.github/workflows/` for pull requests, inside a job that `main` already requires.
- [x] The check is shown to fail on a deliberate fault.

## Notes

- `.github/workflows/` is a sensitive path, so the review is `thermo-nuclear-review`.
- The last child of zb-exzx6g also edits `ci.yml`. Merge this one first, or rebase.
- Dropped on 2026-12-27: a scan of the dependencies for known vulnerabilities. `Cargo.lock` belongs to the tests only and goes with zb-exzx6g. zban itself uses only packages of the pinned Blood release (ADR-BLOOD-DEPENDENCIES).

## Summary of Changes

- `scripts/lint-workflows.sh` downloads actionlint 1.7.12 and shellcheck 0.12.0, verifies both against SHA-256 checksums in the script and lints `.github/workflows/`. The required job "Format and clippy" runs it as its first step after the checkout, without Blood or Rust.
- `.github/actionlint.yaml` accepts the one finding in the existing workflows: the constant condition that keeps the job `test-macos` off on purpose. No other step or job changed.
- Deliberate fault, local only: in `release.yml`, `needs: prepared` instead of `needs: prepare` and an unquoted `cd $sha`. The script exits 1 and reports `job "build" needs job "prepared" which does not exist` and SC2086. It exits 0 on the real workflows, and 1 before running anything if a checksum is wrong.
- Checks on x86_64 Linux: `scripts/lint-workflows.sh` and `dev checks` pass. The run in CI is covered by CI on the pull request. The script's arm64 and macOS branches have not run; the checksums of their shellcheck archives were compared with the downloads and those of actionlint with its published checksum file.

Ruled out:

- The shellcheck that the runner image has: its version changes with the image, so an unrelated pull request could start to fail. Without shellcheck, the `run` scripts would go unchecked.
- Removing `if: false`, as actionlint suggests: it would turn the macOS job on without a runner.
- A cache of the tools: a run with both downloads takes about 1 s.

Review of the first head found two silent passes, both fixed:

- The exemption covered every constant `false` in `ci.yml`, so `if: false` on the Linux tests passed. The condition of `test-macos` is now `false && 'no macOS runner'`, and only that text is exempt.
- actionlint skips the `run` scripts when it cannot start shellcheck. The script now starts shellcheck itself first, and exits 127 without it.
