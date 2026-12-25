---
title: Drop the Docs validation workaround from the hand-in rule
status: done
type: task
created_at: 2026-12-25T15:04:09Z
closed_at: 2026-12-25T15:04:10Z
---

The branch rules of `main` now require the `Docs validation` job, so auto-merge waits for it and agents need not check it by hand.

## Done when

- [x] The ruleset of `main` requires `Docs validation`.
- [x] AGENTS.md asks only for a cleared review before auto-merge.

## Summary of Changes

Added `Docs validation` to the required checks in the "Protect main" ruleset and removed the workaround from AGENTS.md. A comparison of the ruleset before and after shows only that addition.

Ruled out: keeping the manual check, which failed in practice because a check result of an earlier head is easily mistaken for the current one.

cargo fmt, Clippy, cargo test, zban check and Mara validation passed.
