---
title: Trial a Blood port of zban against the pinned Rust reference
status: done
type: task
created_at: 2026-12-26T19:03:39Z
closed_at: 2026-12-26T22:34:27Z
---

## Goal

Decide whether zban can move from Rust to Blood. zban is the pilot for moving the other projects. The port must match the command line, MCP server and file behaviour of Rust commit `9a6cbc79bd7e46907422b4ebdbb728657a1f0664`. The trial stops before the full port.

## Context

- Blood is pinned to release 0.0.23, which is pre-alpha.
- Everything runs on disposable projects. The installed Rust `zban` stays in use until the port passes the same checks.
- The decision log is `.audit/blood-port.tsv`.

## Tasks

- [x] Run the test suite against any executable, and list the tests that only exercise Rust code
- [x] Compare two executables on output, exit codes and `.zban/` files, with `verify:cli`
- [x] Trial in Blood: locked, crash-safe updates, YAML parsing, one MCP tool and all four release targets
- [x] Compare time, CPU, memory and tests rerun for the same edits in Rust and Blood
- [x] Interrogate the design, and draft the Mara decisions that the port changes
- [x] Report the plan and results, and stop

## Done when

- [x] The reference check passes for Rust against itself, and fails for a known defect
- [x] Each trial result names the command that produced it
- [x] The user has the plan and decides whether to continue

## Summary of Changes

The trial succeeded, and the user decided on 2026-12-26 to continue with zb-kwegj8. `docs/blood-port.mara.md` holds the draft decisions and `.audit/blood-port.tsv` the log. Checks: `cargo test`, `check`, `check:assumptions`, the port's own tests, and `verify:cli` for `update` on Linux and macOS.
