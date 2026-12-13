---
title: Ask the Rust project to list all standard library crates in COPYRIGHT-library.html
status: cancelled
type: task
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: zb-e7vs4j
created_at: 2026-11-30T17:17:55Z
closed_at: 2026-12-13T17:01:31Z
---

Found while shipping the standard library's notices (zb-e7vs4j, `ADR-RUST-BINARY`). The release archives copy `share/doc/rust/COPYRIGHT-library.html` from the pinned toolchain. At Rust 1.100.0 that file leaves out `addr2line` 0.27.1, `adler2` 2.0.1, `miniz_oxide` 0.9.1 and `object` 0.39.1, which `library/Cargo.lock` lists and which a zban release binary contains (their source paths are in the `x86_64-unknown-linux-musl` binary), and it lists `memchr` 2.8.0 where the library uses 2.8.3. `ADR-RUST-BINARY` records why the Apache-2.0 text already shipped meets these crates' terms, so nothing in zban is wrong today.

- [ ] Check whether a newer Rust release still leaves them out, and if so report it to rust-lang/rust (the generator is `src/tools/generate-copyright`)
- [ ] When a fixed toolchain is pinned, drop the paragraph about the gap from `ADR-RUST-BINARY`

## Reasons for Cancelling

Upstream reporting depends on the notices decision in zb-w9383v. That review now covers the toolchain check and follow-up.
