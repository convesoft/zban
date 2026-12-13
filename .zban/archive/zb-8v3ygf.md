---
title: Configure Berth to queue Cargo and Nx checks and isolate benchmarks
status: done
type: task
created_at: 2026-12-13T14:55:54Z
closed_at: 2026-12-13T15:00:17Z
---

Share command rules across agent hooks and keep machine settings local.

- [x] Add repository rules and verify shared, exclusive and pass-through commands with Berth.

## Summary of Changes

Added shared Cargo and Nx rules and reserved benchmark runs for exclusive execution. Verified 32 commands in `berth explain` and all three hook adapters. Formatting, Clippy, `cargo test` and `zban check` passed.
