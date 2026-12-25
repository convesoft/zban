---
title: Cap the memory of mutation-test runs
status: done
type: task
created_at: 2026-12-25T17:53:07Z
closed_at: 2026-12-25T17:53:46Z
---

On 2026-12-25 `cargo mutants -j 4` ran into mutants that allocate without end. systemd-oomd killed 551 processes and the run was lost. A second run in a 4 GB scope also ended out of memory. A third, with `prlimit` on each test process, finished.

## Done when

- [x] The project's instructions give a capped command.
- [x] A capped run ends the mutant `list_marker -> Some((0, ""))` as caught, without an out-of-memory kill.
- [x] Berth queues `cargo mutants` and `cargo install`.

## Summary of Changes

- `AGENTS.md` gives a `cargo mutants` command that caps the data segment of each test process at 300 MB.
- `.berth.toml` queues `cargo mutants` and `cargo install` with the other builds. `berth explain` shows both as shared.
- With the cap and `-j 1`, the runaway mutant `list_marker -> Some((0, ""))` ended with a failed allocation and counted as caught. The run took 21 s.
- Ruled out: a memory limit on the whole run. In the 4 GB scope, the kernel killed test processes and the run did not finish.
- Ruled out: a `runner` in `.cargo/config.toml`. It would cap every test run, also outside mutation testing.
- Checks run: `cargo test --locked` (234 tests), `pnpm run check` and `pnpm run check:assumptions`, all passing.

- After review: the command finds the host target itself, so the cap also applies on ARM64 Linux, and it creates its output directory. The skip rule of `.berth.toml` no longer names `--version` and `-V`, which let `cargo install <crate> --version <x>` and `cargo mutants -V` bypass the queue. The new command, limited to the runaway mutant, passed in 25 s.

- After a second review: the command also sets `CARGO_BUILD_TARGET` to the host, so a different default target cannot bypass the cap. It caught the runaway mutant with `CARGO_BUILD_TARGET` preset to the musl target.

- After a third review: the command exports its variables first, so Berth recognizes and queues `cargo mutants`, and it uses only POSIX shell syntax.
