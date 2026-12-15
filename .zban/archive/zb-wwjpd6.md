---
title: Keep release builds manual and use Blacksmith only on macOS
status: done
type: task
created_at: 2026-12-15T19:55:03Z
closed_at: 2026-12-15T19:56:58Z
---

Avoid rebuilding every release asset on a pull request. Protect the dispatcher and bundled docs in CI, and keep the release safeguards in ADR-NPM-DISTRIBUTION, ADR-RUST-BINARY and ADR-DEBUG-PAUSE-POINT.

## Done when

- [x] Keep package contents validation in CI and reserve the four native release builds for manual dispatch.
- [x] Restore GitHub-hosted Linux jobs and keep Blacksmith only for macOS without changing required check names.
- [x] Verify the workflow configuration, packed files and repository checks.

## Summary of Changes

CI now checks the packed dispatcher in the existing docs job. Only a manual dispatch builds the four release targets. Linux runs on GitHub and macOS runs on Blacksmith. ADR-NPM-DISTRIBUTION records the split. ADR-RUST-BINARY and ADR-DEBUG-PAUSE-POINT still apply to the release builds.

Actionlint, ShellCheck and git diff --check passed. I compared the parsed workflows with the previous runner assignments, check names, release steps and publish job. The branch and dist-tag checks rejected invalid inputs. Release preparation rejected the published 1.0.0 version as expected.

The shared script packed the real npm archive. Its docs and launcher matched the checkout, and the check rejected an omitted page in a temporary copy. CI on this pull request covers the hosted runner assignments for tests and the package check. No release was dispatched.

pnpm mara --no-daemon project fix found nothing to fix. Schema and project validation reported zero errors and warnings. zban check, cargo fmt --all -- --check, cargo clippy --all-targets -- -D warnings and cargo test passed (228 tests).
