---
title: Download a pinned cargo-about binary in the release workflow
status: done
type: task
created_at: 2026-12-25T19:00:58Z
closed_at: 2026-12-25T19:01:37Z
---

Goal: whoever waits for a release does not wait for `cargo-about` to compile.

Each build job of `release.yml` compiles `cargo-about` 0.9.3 with `cargo install`. In release run 49627892571 the step "Write the third-party licenses" took 124 s of the slowest build job's 258 s. The project publishes binaries of the same version for all three runners.

zb-ve67q7 chose `cargo install` and noted that v0.1.0 avoided third-party release actions. A download checked against a SHA-256 in this repository uses no action, but it does trust a binary built by the cargo-about project. The maintainer decides by merging or closing the pull request.

## Done when

- [x] Each build job downloads the archive for its runner and checks it against a pinned SHA-256 before running it.
- [x] The downloaded version writes the same notices as those shipped in v1.0.0 for all four targets.
- [x] A wrong checksum fails the step.
- [x] actionlint reports nothing new.

## Summary of Changes

- The step "Write the third-party licenses" of `release.yml` downloads `cargo-about` 0.9.3 for its runner, checks the archive against a pinned SHA-256 and unpacks it into the runner's temporary directory. An unknown runner fails the step.
- The x86_64 Linux binary generated the notices of tag v1.0.0 for all four targets. Each file matched the `THIRD-PARTY-LICENSES` in the published archive byte for byte. On Linux targets, the published file continues with the text that the step appends from `about-musl.txt`.
- The step ran locally for `x86_64-unknown-linux-musl` in 1.4 s, download included. With a wrong checksum it exited 1 before unpacking.
- `actionlint` 1.7.12 with shellcheck reports only the unknown Blacksmith label, as before. `pnpm run check:assumptions` passes.
- Not run: the binaries for ARM64 Linux and macOS, and the workflow itself. The dry run before the next release covers both.
- Left alone: the wait for npm to show new packages, 556 s of release run 49627892571. It keeps users from installing a release whose platform packages are not visible yet, and only a real publication can test a change to it.
- Touched Mara IDs: none. ADR-RUST-BINARY does not name the installation method.
