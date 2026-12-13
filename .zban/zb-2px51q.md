---
title: Write the npm publish-or-verify step and the platform package list once in the Release workflow
status: draft
type: task
priority: deferred
tags:
  - deferred
  - backlog
created_at: 2026-12-01T12:03:37Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. Structural debt in `.github/workflows/release.yml` (about lines 481–585). Wave: behavior.

The `publish` job has the publish-or-verify logic twice, as a shell function for the platform packages and inline for `@convesoft/zban`, and repeats the four platform package names in four loops. Relevant items: `ADR-NPM-DISTRIBUTION`. The workflow is a release input: the change needs `actionlint` and a dry run of the packaging script, and cannot be tried without a release, so it is for the maintainer to schedule.

## Tasks

- [ ] Keep the package list in one place and the publish-or-verify logic once

## Done when

- [ ] `mise x actionlint@1.7.12 shellcheck@0.11.0 -- actionlint` passes
- [ ] `zban check` reports no errors
