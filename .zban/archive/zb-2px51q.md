---
title: Write the npm publish-or-verify step and the platform package list once in the Release workflow
status: done
type: task
priority: deferred
tags:
  - deferred
  - backlog
created_at: 2026-12-01T12:03:37Z
closed_at: 2026-12-13T18:40:01Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Structural debt in `.github/workflows/release.yml` (about lines 481–585). Wave: behavior.

The `publish` job has the publish-or-verify logic twice, as a shell function for the platform packages and inline for `@convesoft/zban`, and repeats the four platform package names in four loops. Relevant items: `ADR-NPM-DISTRIBUTION`. The workflow is a release input: the change needs `actionlint` and a dry run of the packaging script, and cannot be tried without a release, so it is for the maintainer to schedule.

## Tasks

- [x] Keep the package list in one place and the publish-or-verify logic once

## Done when

- [x] `mise x actionlint@1.7.12 shellcheck@0.11.0 -- actionlint` passes
- [x] `zban check` reports no errors

## Summary of Changes

The publish job shares one ordered list of platform package names across inventory, dry runs, publishing and visibility checks. One OIDC step calls `publish_or_verify` for the platforms, waits for all four and calls it for the dispatcher. This keeps the function local to one shell and the dry run separate. ADR-NPM-DISTRIBUTION still applies without a contract change.

The old and new workflow scripts produced the same npm calls, waits, output, checksums and exit codes in ten stubbed cases. These covered dry runs, fresh and partial publishes, matching and mismatched hashes, delayed visibility, timeout and publish failures. Inventory rejected each missing package. `node scripts/package-npm.mjs`, `npm pack` and offline `npm publish --dry-run` passed for all five packages with a local debug binary and sample notices. PR CI covers the target builds, packaging and local smoke tests. It skips the publish job. No live release ran.

Passed `mise x actionlint@1.7.12 shellcheck@0.11.0 -- actionlint`, `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate`, `zban check`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (220 tests).
