---
title: Read issue files and temporary files under one lock in zban check
status: done
type: bug
priority: low
tags:
  - audit
parent: zb-ybvth5
created_at: 2026-11-22T14:28:49Z
closed_at: 2026-11-30T17:09:07Z
---

Found by the architecture audit after milestone zb-v90b0k, at e1c9354, by reading the code. The behaviour is the same in 0.1.0.

`Project::check` calls `project.load()` and then `project.temporary_files()` (`src/check.rs`, about lines 61–62; `src/store.rs`, about lines 198–231). Each takes the shared directory lock and walks `.zban/` and `.zban/archive/` on its own, and the lock is released in between. A write by another zban process can land between the two, so `check` can judge issue files from before the write together with temporary files from after it, and every `check` walks the directories twice.

Relevant items: `ADR-WRITE-LOCK`, `DES-CHECK`.

Suggested fix from the audit: one function in `src/store.rs` that takes the shared lock once, walks the entries once and returns the issue files and the temporary files together; `Project::load` uses it and drops the temporary paths, and `temporary_files` goes away.

## Tasks

- [x] Read the issue files and the temporary files in one pass under one shared lock
- [x] Keep `VER-CHECK` and the simultaneous-changes tests passing, and add a test only if one can show the single pass without timing tricks

## Done when

- [x] `mara schema validate` and `mara project validate` report `valid: true` with complete evaluation
- [x] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [x] `zban check` reports no errors

## Summary of Changes

- `src/store.rs`: the new `Project::load_all` takes the shared lock on `.zban/` once, lists `.zban/` and `.zban/archive/` once, reads the issue files and collects the temporary files from that one listing, and parses after releasing the lock. `Project::load` calls it and drops the temporary files. `Project::temporary_files` is gone.
- `src/check.rs`: `Project::check` uses `load_all`, so it judges issue files and temporary files from one moment and walks the directories once.
- `docs/cli.mara.md` (`DES-SHARED-CORE`): says that `check` takes the temporary files from the same listing under the same lock.
- No new test: nothing outside the process can show one pass rather than two without timing tricks or debug pause points, and after the fix there is no gap between two reads to pause in. The existing `VER-CHECK` tests (`tests/check.rs`, which report and delete temporary files next to issue findings) and the simultaneous-changes tests cover the combined read and pass unchanged.

Checks run: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass; `pnpm mara project fix`, `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors, 0 warnings; `zban check` reports no problems.

## Decisions made

- The combined read is `Project::load_all`, returning the issue files and the temporary files as a pair; `load` stays public and unchanged in behaviour.
- `DES-SHARED-CORE` now states that `check` takes the temporary files from the same listing under the same lock, so that they and the issue files belong to one moment.
