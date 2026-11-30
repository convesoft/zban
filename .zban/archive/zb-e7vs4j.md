---
title: Decide whether release archives ship notices for the Rust standard library and musl
status: done
type: task
parent: zb-ybvth5
discovered_from: zb-ve67q7
created_at: 2026-11-12T15:51:48Z
closed_at: 2026-11-30T17:18:12Z
---

Found while adding third-party license notices to the release archives (zb-ve67q7, `ADR-RUST-BINARY`). `THIRD-PARTY-LICENSES` covers the crates in `Cargo.lock`, which is all `cargo-about` can see. The binaries also contain code that `Cargo.lock` does not list:

- Rust's standard library, `MIT OR Apache-2.0`, and the crates it is built from, under their own licenses, on every target.
- On the two `*-unknown-linux-musl` targets, the musl C library (MIT) and LLVM's libunwind (`Apache-2.0 WITH LLVM-exception`), linked statically from the toolchain's `lib/rustlib/<target>/lib/self-contained/`. A local `x86_64-unknown-linux-musl` release build holds musl's `__libc_start_main` and libunwind's `__unw_getcontext`.

The macOS binaries link the system C library dynamically. The Rust toolchain documents the standard library's licenses in `share/doc/rust/COPYRIGHT-library.html` and `share/doc/rust/licenses/`.

This needs a maintainer decision: whether the archives should carry these notices too, and if so how, for example fixed texts appended through `about.hbs` or files copied from the toolchain.

- [x] Decide whether the archives need notices for the standard library, musl and libunwind, and record the answer in `ADR-RUST-BINARY`
- [x] Ship them as decided

## Maintainer's decision (2026-11-30)

Ship the notices. The maintainer agreed to this recommendation of the orchestrator: "I recommend shipping them: both are MIT-style licences that ask for the notice in binary copies, and the cost is a fixed text added to the archives. libunwind's LLVM exception likely waives this for compiled code, so it probably needs none."

So add notices for the Rust standard library on every target and for musl on the two musl targets. Read the LLVM exception's wording for libunwind, and ship its notice too unless the exception clearly waives it. Cover every place that ships the binaries with `THIRD-PARTY-LICENSES`. How the texts get there (fixed texts through `about.hbs`, or files copied from the toolchain) is open: choose, and record the choice with the decision in `ADR-RUST-BINARY`.

## Summary of Changes

- `ADR-RUST-BINARY` records the maintainer's decision and the mechanism. `ADR-NPM-DISTRIBUTION` and the README list the new file.
- `release.yml`, step "Write the third-party licenses": copies `share/doc/rust/COPYRIGHT-library.html` of the pinned toolchain beside each target's `THIRD-PARTY-LICENSES` as `THIRD-PARTY-LICENSES-RUST-STD.html`. On the musl targets it also checks that the musl version in the toolchain's `libc.a` matches the `musl <version>` heading in the new `about-musl.txt`, then appends that file. The packaging step puts both notice files into each archive and each platform npm package, and checks that both tarballs list them. `about-musl.txt` is a release input in the workflow's `pull_request` paths.
- `about-musl.txt`: musl 1.2.5's `COPYRIGHT` (from git.musl-libc.org, tag v1.2.5) and libunwind's `LICENSE.TXT` (from the toolchain's `rust-src`), verbatim, each under a heading in the format of `about.hbs`.
- `about.hbs` points from `THIRD-PARTY-LICENSES` to the standard library's file.
- `scripts/package-npm.mjs platform` now takes the directory that holds the notices and copies both files.
- Checks: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` (188 passed). `pnpm mara project fix`, `pnpm mara schema validate` and `pnpm mara project validate` reported 0 errors. `mise x actionlint@1.7.12 shellcheck@0.11.0 -- actionlint` passed. Locally, for `x86_64-unknown-linux-musl`: `cargo build --release --locked`, then the bodies of the two workflow steps with cargo-about 0.9.3. Both `zban-x86_64-unknown-linux-musl.tar.gz` and the packed `convesoft-zban-linux-x64-1.0.0-rc.1.tgz` list `THIRD-PARTY-LICENSES` and `THIRD-PARTY-LICENSES-RUST-STD.html`. The HTML is identical to the toolchain's, and `THIRD-PARTY-LICENSES` ends with the musl 1.2.5 and libunwind sections. The version guard passes for both musl targets with `musl 1.2.5`, and fails when the heading says `musl 1.2.4`. `node scripts/package-npm.mjs main` followed by `npm pack` still produces the main package, which ships no binary and so no notices. The aarch64 and macOS builds run only in the Release workflow on this pull request, so CI on the pull request covers them.

## Decisions made

- Standard library: ship the toolchain's own `COPYRIGHT-library.html` as `THIRD-PARTY-LICENSES-RUST-STD.html`, unchanged and in HTML. It follows a toolchain bump on its own.
- musl and libunwind: the toolchain ships no license text for musl, so `about-musl.txt` holds fixed, verbatim copies. A version guard keeps the musl text in step with the toolchain. They are appended to `THIRD-PARTY-LICENSES` only on the musl targets.
- The musl version guard reads the member `version.lo` of the toolchain's `libc.a`, an internal layout, because the toolchain has no public way to ask for its musl version. If that member is missing or yields no single version, the release fails with its own message to check the version by hand and update the guard. Dropping the guard and refreshing `about-musl.txt` by hand at each toolchain bump was rejected, because a stale notice would then ship without any signal. After packing, the workflow also checks that the `THIRD-PARTY-LICENSES` in each musl target's archive and npm package holds a fixed sentence from the body of musl's `COPYRIGHT` and of libunwind's `LICENSE.TXT`.
- libunwind's notice ships. The LLVM exception lifts Apache-2.0's notice conditions for compiled code, but libunwind's `LICENSE.TXT` also covers legacy code under NCSA and MIT, whose conditions it does not lift.
- The toolchain's file leaves out `addr2line`, `adler2`, `miniz_oxide` and `object`, and lists another `memchr` version. This is accepted, because each of these crates can be used under Apache-2.0 without a NOTICE file, or under 0BSD, Zlib or the Unlicense. The gap is filed as zb-my6phr.
- Rejected: running `cargo-about` over `rust-src`'s standard library, which needs `RUSTC_BOOTSTRAP` because that workspace uses the nightly Cargo feature `profile-rustflags`. Fixed texts for the standard library, which nothing would keep in step. Converting the HTML to text, which needs another tool.
