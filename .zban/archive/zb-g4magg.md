---
title: Measure whether the musl build slows down the Blood version
status: done
type: task
discovered_from: zb-de06ev
created_at: 2026-12-26T15:57:06Z
closed_at: 2026-12-27T13:03:17Z
---

Linux releases are static builds with musl. For the Rust version 1.0.0, the same source built with glibc was about 1.4 times faster on every command that reads issues. Whether that holds for the Blood version is not known.

## Tasks

- [x] Measure the Blood version: `scripts/build-release.sh` for `x86_64-unknown-linux-musl` against an optimized build with glibc and the same `BLOOD_CPU=x86-64`, with `dev benchmark cli`.
- [x] If musl is at least 1.2 times slower with 1,000 issues, profile it and name the cause. Otherwise close this with the numbers.
- [x] With a cause, propose a change or record why it is not worth one. Another allocator or a build that needs glibc changes ADR-BLOOD-BINARY, so ask the user first.

## Notes

- Benchmarks need the machine for themselves. `dev benchmark cli` queues for that.
- Numbers of the Rust version, 26 December 2026, AMD Ryzen 9 9950X3D, `zban check --json` with 126 issues: 1.6 ms with glibc and 2.3 ms with musl. `zban list --json` with 10,000 issues: 81 ms and 110 ms. musl's allocator and string functions were the suspects, never profiled.

## Summary of Changes

No change to the build. The static build with musl is a little slower, the cause is musl's allocator, and it is not worth another allocator or a build that needs glibc.

Measured on 27 December 2026 at f855511 with `dev benchmark cli`, on an Intel Core i5-7300HQ with nothing else running. Both builds are optimized with `BLOOD_CPU=x86-64`. Median times in ms, 60 runs per row, 24 with 10,000 issues:

| Command | 100, musl | 100, glibc | 1,000, musl | 1,000, glibc | 10,000, musl | 10,000, glibc | musl against glibc with 1,000 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `--version` | 0.59 | 0.88 | 0.61 | 0.89 | 0.61 | 0.89 | 0.69 |
| `list --json` | 3.31 | 2.86 | 22.08 | 18.57 | 210.11 | 177.16 | 1.19 |
| `list --ready --json` | 3.24 | 2.83 | 21.92 | 18.15 | 204.97 | 173.25 | 1.21 |
| `list --all --search needle --json` | 4.70 | 4.27 | 36.29 | 33.17 | 351.50 | 324.95 | 1.09 |
| `show ID --json` | 3.12 | 2.75 | 20.12 | 17.02 | 190.72 | 164.29 | 1.18 |
| `check --json` | 3.25 | 2.79 | 21.44 | 17.76 | 200.19 | 171.77 | 1.21 |
| `update ID --append TEXT --json` | 5.03 | 4.63 | 21.68 | 18.47 | 182.29 | 156.08 | 1.17 |

Two commands reach the limit of 1.2, so both builds were profiled with `perf` and `strace` on `check --json` with 5,000 issues, where musl took 1.13 times the cycles:

- About two thirds of the extra cycles are in the kernel. With musl the program calls `mmap` 616 times and `munmap` 612 times, with glibc `mmap` 12 times and `munmap` hardly ever. It also has 3,807 page faults against 3,266. The calls that read the files are the same. So the likely cause is musl's allocator, which returns memory to the system and asks for it again.
- The rest is in the program, with `memcpy`, `malloc` and `free` of musl at the top of what differs.

Why it stays as it is: the difference is about 0.4 ms with 100 issues and 3 to 4 ms with 1,000, which nobody notices, and the static program starts 0.3 ms faster. For the Rust version glibc was 1.4 times faster. A static build runs on every Linux (ADR-BLOOD-BINARY), and another allocator would be a new dependency for a small tool. No other allocator was tried.

Checks: `dev benchmark cli glibc=PATH`, `zban check`. Not measured: ARM.
