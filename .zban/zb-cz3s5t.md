---
title: Trial a Blood port of zban against the pinned Rust reference
status: in-progress
type: task
created_at: 2026-12-26T19:03:39Z
---

## Goal

Decide whether zban can move from Rust to Blood. zban is the pilot for moving the other projects. The port must match the command line, MCP server and file behaviour of Rust commit `9a6cbc79bd7e46907422b4ebdbb728657a1f0664`. The trial stops before the full port.

## Context

- Blood is pinned to release 0.0.23, which is pre-alpha.
- Everything runs on disposable projects. The installed Rust `zban` stays in use until the port passes the same checks.
- The decision log is `.audit/blood-port.tsv`.

## Tasks

- [ ] Run the test suite against any executable, and list the tests that only exercise Rust code
- [ ] Compare two executables on output, exit codes and `.zban/` files, with `verify:cli`
- [ ] Trial in Blood: locked, crash-safe updates, YAML parsing, one MCP tool and all four release targets
- [ ] Compare time, CPU, memory and tests rerun for the same edits in Rust and Blood
- [ ] Interrogate the design, and draft the Mara decisions that the port changes
- [ ] Report the plan and results, and stop

## Done when

- [ ] The reference check passes for Rust against itself, and fails for a known defect
- [ ] Each trial result names the command that produced it
- [ ] The user has the plan and decides whether to continue
