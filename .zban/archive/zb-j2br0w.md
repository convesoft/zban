---
title: Keep required checks and npm publishing working on the Blacksmith migration
status: done
type: task
created_at: 2026-12-15T19:22:39Z
closed_at: 2026-12-15T19:23:27Z
---

The release for 1.0.0 stalled waiting for a GitHub-hosted macOS runner. PR #103 moves builds to Blacksmith. Preserve the checks required by main and the trusted publishing setup.

## Done when

- [x] Keep the required test names while running the Linux and macOS matrix on Blacksmith.
- [x] Restore the GitHub-hosted Ubuntu publish job for ADR-NPM-DISTRIBUTION.
- [x] Validate the workflows, run project checks, and cover the platform builds in PR CI.

## Summary of Changes

Separated matrix runner labels from the check names required on main. Kept the npm publish job on GitHub-hosted Ubuntu with actions/checkout for ADR-NPM-DISTRIBUTION. Builds use Blacksmith.

Actionlint with the four Blacksmith labels and ShellCheck passed. A YAML comparison matched the generated check names to the four rules on main and the publish job to the previous job. The pull request CI covers the actual runner assignments, builds and package smoke tests.

`pnpm mara --no-daemon project fix` found nothing to fix. Schema and project validation passed with no errors or warnings. `zban check`, `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings` passed. `cargo test` passed all 228 tests.
