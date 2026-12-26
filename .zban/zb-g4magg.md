---
title: Published Linux binaries are about 1.4 times slower than a glibc build
status: draft
type: task
discovered_from: zb-de06ev
created_at: 2026-12-26T15:57:06Z
---

The releases target `x86_64-unknown-linux-musl`. The same source built for `x86_64-unknown-linux-gnu` is faster on every command that reads issues.

Measured on 26 December 2026 on an AMD Ryzen 9 9950X3D with `zban check --json` in this repository (126 issues, 200 runs each, Hyperfine 2.0.0):

| Build | Mean wall time | Instructions in user space |
| --- | --- | --- |
| glibc | 1.6 ms | 13.0 M |
| musl | 2.3 ms | 15.6 M |
| Published 1.0.0 | 2.2 ms | 15.6 M |

With 10,000 generated issues, `zban list --json` takes a median of 81 ms with glibc and 110 ms with the published binary (`pnpm run benchmark:cli`). Only `--version` is faster with musl, 0.28 ms against 0.44 ms.

musl's memory allocator and its string functions are likely causes. Neither has been profiled.

## Done when

- [ ] Profile the musl build and name the cause
- [ ] Decide whether the gain is worth a change, such as another allocator, which needs a decision under `ADR-DEPENDENCIES`
