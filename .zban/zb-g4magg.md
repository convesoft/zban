---
title: Measure whether the musl build slows down the Blood version
status: todo
type: task
discovered_from: zb-de06ev
created_at: 2026-12-26T15:57:06Z
---

Linux releases are static builds with musl. For the Rust version 1.0.0, the same source built with glibc was about 1.4 times faster on every command that reads issues. Whether that holds for the Blood version is not known.

## Tasks

- [ ] Measure the Blood version: `scripts/build-release.sh` for `x86_64-unknown-linux-musl` against an optimized build with glibc and the same `BLOOD_CPU=x86-64`, with `dev benchmark cli`.
- [ ] If musl is at least 1.2 times slower with 1,000 issues, profile it and name the cause. Otherwise close this with the numbers.
- [ ] With a cause, propose a change or record why it is not worth one. Another allocator or a build that needs glibc changes ADR-BLOOD-BINARY, so ask the user first.

## Notes

- Benchmarks need the machine for themselves. `dev benchmark cli` queues for that.
- Numbers of the Rust version, 26 December 2026, AMD Ryzen 9 9950X3D, `zban check --json` with 126 issues: 1.6 ms with glibc and 2.3 ms with musl. `zban list --json` with 10,000 issues: 81 ms and 110 ms. musl's allocator and string functions were the suspects, never profiled.
