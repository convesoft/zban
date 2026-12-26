---
title: Benchmark the command line so implementations in other languages can be compared
status: done
type: task
created_at: 2026-12-26T15:53:30Z
closed_at: 2026-12-26T15:57:49Z
---

## Goal

Measure how fast `zban` is for its users, with a benchmark that can time any executable implementing the same command line. The first planned comparison is a port to Blood (https://github.com/anomalyco/blood). No port exists yet.

## Context

- zban has no benchmark. Criterion and Divan run inside a Rust process, so they cannot time another language.
- Mara already times its release CLI with Hyperfine 2.0.0, without a shell, and checks every response.

## Tasks

- [x] Time whole processes on generated projects of fixed content, for one or more named executables
- [x] Refuse to report times for an executable that gives wrong output
- [x] Alternate the executables so drift favours neither
- [x] Register the command, queue it as exclusive in Berth and document it

## Done when

- [x] The benchmark runs on the release build, and on two executables side by side
- [x] An executable with wrong output fails before any time is reported
- [x] `test`, `check` and `check:assumptions` pass

## Summary of Changes

- `pnpm run benchmark:cli` builds the release binary and times seven commands with Hyperfine 2 on generated projects of 100, 1,000 and 10,000 issues. `NAME=PATH` arguments add other executables. Decision: ADR-BENCHMARK-CLI.
- Each executable must give the results that the generated project requires before any is timed. The rounds form whole rotations, so each executable runs equally often in each position. A row has 50 runs or more, and 20 or more at 10,000 issues.
- Ran it on this checkout alone (18 s) and beside the published 1.0.0 binary (49 s). It refused wrapper scripts with reversed lists, lists of bare IDs, an update that wrote nothing, an update that deleted other issues and a wrong exit status before it timed anything.
- `cargo test --locked` (234 passed), `pnpm run check` and `pnpm run check:assumptions` passed.

Tried and ruled out:

- Criterion and Divan. They time functions inside a Rust process and cannot run a port.
- Groups of 25 issues. At 100 issues, the boundary between closed and open fell inside a group, so no issue was ready.
- A time limit in CI. Times depend on the machine.

Not covered: the MCP server, `create`, macOS, and a Blood port, which does not exist yet. The slower musl release binaries are in zb-g4magg.

Changed after the first review:

- The expected JSON and its order come from the generator. The checkout had served as its own reference.
- Each verified command must leave every other file unchanged.
- Cargo reports which executable it built, so another `CARGO_TARGET_DIR` cannot leave an old one in use.
- The generated projects are in `target/` of the checkout, because the system's temporary directory and Cargo's target directory may be in memory.
- `--version` must print the complete version line.
