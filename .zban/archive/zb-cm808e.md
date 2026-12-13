---
title: Accept or change the notices gap for standard-library crates in the release archives
status: cancelled
type: task
tags:
  - maintainer
  - question
discovered_from: zb-e7vs4j
created_at: 2026-11-30T17:20:04Z
closed_at: 2026-12-13T17:01:31Z
---

A question for the maintainer, raised by the worker of zb-e7vs4j (pull request #69). It is recorded in `ADR-RUST-BINARY`. The orchestrator went ahead with its recommendation, provisionally.

The release archives and the npm platform packages now ship the pinned toolchain's own notices file for the Rust standard library, `share/doc/rust/COPYRIGHT-library.html`, as `THIRD-PARTY-LICENSES-RUST-STD.html`. At Rust 1.100.0 that file leaves out four crates that are in the binary (`addr2line`, `adler2`, `miniz_oxide`, `object`) and lists a different `memchr` version. So the MIT notices of those crates are not in the archives.

The worker's reading: each of these crates can be used under Apache-2.0 with no NOTICE file, or under 0BSD, Zlib or the Unlicense, so the Apache-2.0 text that the archives already ship meets their terms.

## Options

1. Recommended, and what pull request #69 does: accept the gap as recorded in `ADR-RUST-BINARY`. zb-my6phr (backlog) follows it up with the Rust project.
2. Add fixed copies of those crates' MIT notices to the repository. They have to be kept in step with the toolchain by hand.
3. Run cargo-about over the standard library's source with `RUSTC_BOOTSTRAP=1`. This is a workaround for a nightly-only Cargo feature.

A second point, decided by the orchestrator and listed in zb-w9383v: the HTML file adds about 1.5 MB uncompressed (about 41 kB compressed) to each archive and platform package.

## Tasks

- [ ] The maintainer has chosen an option, and the answer is recorded here and, if it changes anything, in `ADR-RUST-BINARY`

## Reasons for Cancelling

The maintainer will review the notices options in zb-w9383v. The choice remains open.
