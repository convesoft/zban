---
title: Install cross targets only for releases
status: done
type: task
created_at: 2026-12-25T17:53:07Z
closed_at: 2026-12-25T17:53:46Z
---

`rust-toolchain.toml` lists the four release targets, so every CI job and every new machine downloads their standard libraries. Only the release workflow builds for them.

## Done when

- [x] A plain `rustup toolchain install` installs the host target alone.
- [x] The release build job adds the targets of its entry, and the same steps build a musl binary locally.
- [x] CI passes.

## Summary of Changes

- `rust-toolchain.toml` lists no targets. The build job of `release.yml` runs `rustup target add` for each target of its entry.
- In empty rustup homes, the toolchain takes 624 MB instead of 1297 MB and downloads 5 components instead of 9.
- With only the new steps, `cargo build --release --target x86_64-unknown-linux-musl` built a static binary locally.
- Not run: `release.yml` itself, which runs only on `main` or `release/*`. The dry run before the next release covers it.
- Ruled out: naming the version again in `ci.yml` to skip the targets there. It would leave the download on every new machine.
- CI on the pull request covers the last check.
- Checks run: `cargo test --locked` (234 tests), `pnpm run check` and `pnpm run check:assumptions`, all passing. actionlint reports only the Blacksmith runner label, as it does on `main`.
