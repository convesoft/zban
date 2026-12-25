---
title: Run debug builds and checks outside the Berth queue
status: done
type: task
created_at: 2026-12-25T19:00:54Z
closed_at: 2026-12-25T19:10:47Z
---

Goal: agents working on zban get test and check results without waiting for other projects' builds.

`.berth.toml` sends every Cargo command and `pnpm check` through the machine-wide Berth queue. A shared command waits up to 300 s for a slot, also behind another project's benchmark. On 25 December, the 13 agent calls that waited longest took 2,104 s. The matched builds and checks in them ran for 147 s.

## Done when

- [x] `berth explain` leaves debug builds, tests, Clippy and `pnpm run check` alone.
- [x] Release builds, `cargo doc`, `cargo mutants`, `cargo install` and Nx tasks still queue, and benchmarks still run alone.
- [x] CPU time and memory of an unqueued cold and warm test run are recorded here.

## Summary of Changes

- `.berth.toml` no longer queues debug builds, tests, Clippy, `cargo run` or `pnpm check`. Builds with `--release`, `-r` or a release profile, `cargo doc`, `cargo mutants`, `cargo install` and Nx tasks still queue. Benchmarks still run alone. `berth explain` gave the right decision for 41 commands. Review found that the first version let `cargo build -qr` skip the queue and still queued `--profile dev`, so the rules name the release profiles. A list of combined flags still missed `-rj8`, so a pattern now matches every group of short flags that contains `r`.
- `AGENTS.md` tells agents to leave out the `berth` prefix for these commands. They had typed it themselves in 84 of 174 recorded build calls, which queues a command whatever the rules say.
- Cost of a `cargo test --locked` run, median of 5 with 32 jobs: 1.9 s and 17 s of CPU time after an edit to `src/lib.rs`, 9.7 s and 53 s of CPU time with an empty build directory. With Berth's limit of 8 jobs: 1.9 s and 17 s, 10.3 s and 51 s. All 30 runs of the benchmark passed 234 tests. Its memory peaked at 1.6 GB. Other work ran on the machine during the first runs, so the slowest runs took up to 31.8 s.
- Accepted cost: an exempt command can overlap another project's exclusive benchmark. Berth also lets any shared command do this once it has waited 300 s.
- Ruled out: a shorter wait for zban alone. Berth has only a machine-wide `wait_shared_secs`, and `.berth.toml` cannot set it. Ruled out: a job limit in `.cargo/config.toml`, because 32 jobs used no more CPU time than 8 beyond the variation between runs.
- `pnpm run check:assumptions` passes. No Rust code changed. CI on the pull request runs the Cargo checks.
- Touched Mara IDs: none.
