---
title: Document the benchmark setup without mise
status: done
type: task
discovered_from: zb-de06ev
created_at: 2026-12-26T16:26:46Z
closed_at: 2026-12-26T16:26:47Z
---

The benchmark example in `AGENTS.md` runs Hyperfine through mise, which suggests that the project needs mise. The script only needs Hyperfine 2 on `PATH`.

## Done when

- [x] `AGENTS.md` gives a way to install Hyperfine that needs only the Rust toolchain, and the benchmark runs with it
- [x] `test`, `check` and `check:assumptions` pass

## Summary of Changes

- The example calls `pnpm run benchmark:cli` directly. The setup steps install Hyperfine with `cargo install hyperfine --version 2.0.0 --locked`.
- Ran that install into an empty directory, then the benchmark with it on `PATH`. It finished for all three project sizes.
- `cargo test --locked` (234 passed), `pnpm run check` and `pnpm run check:assumptions` passed.

Ruled out: a `mise.toml` in the repository. It would add a tool that nothing else here needs.
