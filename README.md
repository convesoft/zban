# zban

**zban is a file-based issue tracker for you and your coding agents.** Issues are
Markdown files in your repository, managed through a CLI and an MCP server.

> **Status:** the v1 specification is agreed and implemented. Releases are
> published on [npm](https://www.npmjs.com/package/@convesoft/zban) and
> [GitHub Releases](https://github.com/convesoft/zban/releases), and progress is
> tracked in [`.zban/`](.zban/).

## Why

Coding agents lose track of work between sessions, after context compaction and
when they hand work to each other. zban gives agents and humans one shared backlog
that lives next to the code and is versioned with it:

- **Plain files.** One Markdown file per issue in `.zban/`, readable and editable
  without zban.
- **Branches and merges like code.** No server, no database. zban never runs Git,
  so issue changes travel with your commits.
- **Built for agents.** The CLI and MCP tools share JSON results for issue
  operations. Use `zban list --ready` to find work and `zban prime` to load the guide.
- **Small on purpose.** Fixed types, statuses and priorities, and a short command
  set. See what zban [deliberately does not do](docs/product.mara.md#what-zban-deliberately-does-not-do).

## What an issue looks like

`.zban/zb-n938cw.md`:

```markdown
---
title: Parse issue files
status: in-progress
type: feature
priority: high
parent: zb-9jra34
blocked_by:
  - zb-naex76
created_at: 2026-11-11T20:00:00Z
---

- [x] Read frontmatter
- [ ] Preserve unknown keys
```

## Installation

zban runs on Linux and macOS, on x86_64 and aarch64. It is distributed through
[npm](https://www.npmjs.com/package/@convesoft/zban) and
[GitHub Releases](https://github.com/convesoft/zban/releases), not through
crates.io.

### npm

Install globally with npm (or pnpm), or run directly with `npx`:

```sh
npm install -g @convesoft/zban
zban --version
```

or without a global install:

```sh
npx @convesoft/zban --version
```

`@convesoft/zban` installs only the native binary package for your platform via
`optionalDependencies`, with no postinstall script.

### Prebuilt binary

Each release attaches a `SHA256SUMS` file and one archive per platform. An
archive holds the `zban` binary, this README, zban's license files and the
notices of the third-party code built into the binary: `THIRD-PARTY-LICENSES`
for the Rust crates and, on Linux, musl and libunwind, and
`THIRD-PARTY-LICENSES-RUST-STD.html` for the Rust standard library:

| Platform | Archive |
| --- | --- |
| Linux, x86_64 | `zban-x86_64-unknown-linux-musl.tar.gz` |
| Linux, aarch64 | `zban-aarch64-unknown-linux-musl.tar.gz` |
| macOS, Apple silicon | `zban-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `zban-x86_64-apple-darwin.tar.gz` |

The Linux binaries are statically linked and run on any distribution. To install
the latest release into `~/.local/bin`, set `target` to your platform's archive
name:

```sh
target=x86_64-unknown-linux-musl
curl -fsSLO "https://github.com/convesoft/zban/releases/latest/download/zban-$target.tar.gz"
curl -fsSLO https://github.com/convesoft/zban/releases/latest/download/SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS   # macOS: shasum -a 256 -c --ignore-missing SHA256SUMS
mkdir -p ~/.local/bin
tar -xzf "zban-$target.tar.gz" -C ~/.local/bin zban
zban --version
```

Make sure `~/.local/bin` is on your `PATH`. The macOS binaries are not notarized
by Apple. If you downloaded the archive with a browser instead of `curl`, macOS
blocks the binary until you run `xattr -d com.apple.quarantine ~/.local/bin/zban`.

### From source

With Rust 1.89 or later, build a release tag, replacing `vX.Y.Z` with the
release you want, such as `v0.1.0`:

```sh
cargo install --locked --git https://github.com/convesoft/zban --tag vX.Y.Z
```

## Usage

```sh
zban init
zban create "Parse issue files" -t feature -p high
zban list --ready
zban update zb-n938cw -s in-progress
zban show zb-n938cw --json
zban mcp            # MCP server over stdio
zban prime          # agent guide for CLI-only agents and hooks
```

## Documentation

The [documentation](docs/index.mara.md) pairs the user guide with the product goals,
requirements, decisions, and risks.

- [What zban is](docs/product.mara.md)
- [Issues](docs/issues.mara.md)
- [Command line](docs/cli.mara.md)
- [MCP server](docs/mcp.mara.md)
- [Using zban with agents](docs/agents.mara.md)
- [Decisions and risks](docs/decisions.mara.md)

The `@convesoft/zban` npm package carries these pages for its own version, in
`node_modules/@convesoft/zban/docs/`, so agents and developers can read them
without the repository.

## Development

zban is written in Rust. The specification is maintained with
[Mara](https://github.com/convesoft/mara); see [`.mara/README.md`](.mara/README.md)
for setup. Contributors and coding agents start with [AGENTS.md](AGENTS.md).

[`rust-toolchain.toml`](rust-toolchain.toml) pins the exact Rust version that
CI and the release builds use, and `rustup toolchain install` in the checkout
installs it. The pin moves only in a pull request of its own. The checks
include a test run with the oldest supported Rust, the `rust-version` in
`Cargo.toml`, which CI runs too, and Mara documentation validation (after
`pnpm install`, `pnpm mara code add rust` and `pnpm mara code add yaml`):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo +1.89 test --locked   # the rust-version in Cargo.toml
pnpm mara --no-daemon schema validate && pnpm mara --no-daemon project validate
```

To cut a release, bump `Cargo.toml` and `Cargo.lock` with Nx release in a
release pull request and merge it to `main`, then dispatch
[`release.yml`](.github/workflows/release.yml) (defaulting to `dry_run: true`):

```sh
pnpm install
pnpm nx release version
```

The workflow runs the tests, builds the four targets, packs the release archives
and npm packages, runs local smoke tests, publishes `@convesoft/zban` and its
four platform packages to npm via OIDC Trusted Publishing, creates the `vX.Y.Z`
tag and GitHub Release from Conventional Commits via `pnpm nx release changelog`,
and attaches the release archives and `SHA256SUMS`.

## License

zban is available under your choice of the [MIT license](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE).

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in zban by you, as defined in the Apache-2.0 license, shall be dual
licensed as above, without any additional terms or conditions.
