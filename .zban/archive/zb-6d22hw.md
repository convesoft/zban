---
title: Queue the short form of the benchmark command
status: done
type: task
discovered_from: zb-de06ev
created_at: 2026-12-26T16:34:12Z
closed_at: 2026-12-26T16:34:14Z
---

Berth runs `pnpm run benchmark:cli` alone but does not recognise `pnpm benchmark:cli`. The short form can run beside other builds, which distorts its times.

## Done when

- [x] `berth explain` reports `exclusive` for both forms, with and without arguments
- [x] `test`, `check` and `check:assumptions` pass

## Summary of Changes

- Added `pnpm benchmark:*` to the exclusive rules in `.berth.toml`.
- `berth explain` reports `exclusive` for both forms and still leaves `pnpm run check` and `cargo test --locked` unqueued.
- `cargo test --locked`, `pnpm run check` and `pnpm run check:assumptions` passed.

- Added `pnpm mara` to the skip rules. Berth finds the words of a pattern anywhere in a command, so the new rule also queued `pnpm mara search benchmark:cli`.

Ruled out: the exclusive rule alone, for that reason.
