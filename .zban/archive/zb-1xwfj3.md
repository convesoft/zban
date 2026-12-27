---
title: Refuse a linked archive directory in the Blood port
status: done
type: task
discovered_from: zb-kwegj8
created_at: 2026-12-26T23:55:13Z
closed_at: 2026-12-27T00:18:52Z
---

## Context

If `.zban/archive` is a symbolic link to a directory of another project, `zban delete` and `zban check --fix` change files in that other project. The Rust version and the Blood port behave the same. No requirement covers it. A link can be deliberate, for example to share one backlog between checkouts, but it can also come with a repository that someone cloned.

The review of the Blood port found this on 2026-12-27.

## Tasks

- [x] The user decides: follow links as today, or refuse a linked directory before any write.
- [x] Record the decision, and add a test with two projects for the chosen behaviour.

## Summary of Changes

The user chose to refuse a linked archive on 2026-12-27. The port checks it before it reads any issue, so every such command fails with `io` and changes nothing (`ADR-REFUSE-LINKED-ARCHIVE`). Only the port changes, as for all bugs of the Rust version. A linked `.zban/` stays allowed, because it leads to one complete project.

`blood-trial.yml` now runs for pull requests, because its old branch is merged.

Checks: `port/blood test`, `reference/guards.mjs` for the new guard, `verify:cli` with four new cases, the Rust suite on the port, `test`, `check` and `check:assumptions`. CI on the pull request covers ARM and macOS.

Ruled out: refusing only writes, because `list` would show the issues of another project as this one's.

Ruled out as well: finding the link with `read_link`. Blood reports an error for a target that is not UTF-8, and Linux still follows such a link. The port asks for the kind of the entry instead and refuses an archive that it cannot examine.
