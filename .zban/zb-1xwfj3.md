---
title: Decide whether zban follows a linked .zban/ or archive directory
status: draft
type: task
discovered_from: zb-kwegj8
created_at: 2026-12-26T23:55:13Z
---

## Context

If `.zban/archive` is a symbolic link to a directory of another project, `zban delete` and `zban check --fix` change files in that other project. The Rust version and the Blood port behave the same. No requirement covers it. A link can be deliberate, for example to share one backlog between checkouts, but it can also come with a repository that someone cloned.

The review of the Blood port found this on 2026-12-27.

## Tasks

- [ ] The user decides: follow links as today, or refuse a linked directory before any write.
- [ ] Record the decision, and add a test with two projects for the chosen behaviour.
