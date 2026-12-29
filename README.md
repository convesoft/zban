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

zban runs on Linux and on macOS 14.4 or later, on x86_64 and aarch64. It is
distributed through [npm](https://www.npmjs.com/package/@convesoft/zban) and
[GitHub Releases](https://github.com/convesoft/zban/releases).

### npm

Install it with npm, pnpm or mise:

```sh
npm install -g --allow-scripts=@convesoft/zban @convesoft/zban
pnpm add -g --allow-build=@convesoft/zban @convesoft/zban
mise use -g 'npm:@convesoft/zban[allow_builds=@convesoft/zban]'
```

or run it without an installation:

```sh
npx -y --allow-scripts=@convesoft/zban @convesoft/zban --version
```

From version 2.0.0, a small install script puts the native program for your platform in the
place of the command, so zban starts without Node. The options above allow this script. If
your package manager blocks it, `zban` only prints how to allow it and exits with 127.

- **Update from an earlier version:** run the command for a new installation again. With mise,
  then also run `mise upgrade npm:@convesoft/zban`. If mise already installed 2.0.0 or later
  without the option, run `mise install -f npm:@convesoft/zban` instead.
- **npm 12:** each update with npm needs `--allow-scripts` again. If `npx` ran once without
  the option, it keeps the blocked copy. Delete it with
  `rm -rf "$(npm config get cache)/_npx"`, which only empties the cache of `npx`.
- **`ignore-scripts=true` in your npm settings:** also add `--ignore-scripts=false` to the
  commands of `npm` and `npx`.

### Prebuilt binary

Each release attaches a `SHA256SUMS` file and one archive per platform. An
archive holds the `zban` binary, this README, zban's license files and
`THIRD-PARTY-NOTICES.txt`. That file holds the licenses of the third-party code
in the binary: Blood's standard library and packages, Unicode data and, on
Linux, musl.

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

zban is written in [Blood](https://github.com/anomalyco/blood). You need version
0.0.25 exactly, with `blood` on your `PATH`. On Linux, also install musl, Clang
and LLD, such as with `sudo apt-get install musl-dev clang lld` on Ubuntu. The
build script needs Debian or Ubuntu there.

Clone the release that you want, replacing `vX.Y.Z` with its tag. Releases up to
`v1.0.0` are written in Rust and are built as their own README says. Then build
for your platform. The target is the name of your archive in the table above,
without `zban-` and `.tar.gz`:

```sh
git clone --branch vX.Y.Z https://github.com/convesoft/zban
cd zban
scripts/blood pkg fetch
scripts/build-release.sh x86_64-unknown-linux-musl dist
dist/zban --version
```

This writes `dist/zban` and its `dist/THIRD-PARTY-NOTICES.txt`. Linux builds need
a machine with the same processor. Both macOS targets need Apple silicon.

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

To read issues from a TypeScript program, import the typed functions of the npm package:

```ts
import { listIssues } from "@convesoft/zban";

const { issues } = await listIssues({ directory: ".", search: "parse", limit: 20 });
```

See [TypeScript](docs/typescript.mara.md) for all of them.

## Documentation

The [documentation](docs/index.mara.md) pairs the user guide with the product goals,
requirements, decisions, and risks.

- [What zban is](docs/product.mara.md)
- [Issues](docs/issues.mara.md)
- [Command line](docs/cli.mara.md)
- [TypeScript](docs/typescript.mara.md)
- [MCP server](docs/mcp.mara.md)
- [Using zban with agents](docs/agents.mara.md)
- [Decisions and risks](docs/decisions.mara.md)

The `@convesoft/zban` npm package carries these pages for its own version, in
`node_modules/@convesoft/zban/docs/`, so agents and developers can read them
without the repository.

## Development

zban is written in Blood. `src/` is the Blood package. The tests in `tests/` run
the program from outside. `npm/` holds the TypeScript bindings. The specification is maintained with
[Mara](https://github.com/convesoft/mara); see [`.mara/README.md`](.mara/README.md)
for setup. Contributors and coding agents start with [AGENTS.md](AGENTS.md).

[`src/package.blood`](src/package.blood) pins the exact Blood version. Run Blood
through `scripts/blood`, which gives each checkout its own store:

```sh
scripts/blood pkg fetch   # once in a new checkout
scripts/blood check   # types
scripts/blood test    # the tests in src/
scripts/test.sh       # the tests in src/, then those in tests/
pnpm install
pnpm mara --no-daemon schema validate && pnpm mara --no-daemon project validate
```

To cut a release:

1. Look at the next version, its notes and every command of the release.
   [`dev`](https://github.com/convesoft/dev) derives the version from the commits. Add
   `--pre rc` for a release candidate, or `--version 3.0.0` to choose the version yourself:

   ```sh
   dev release plan
   ```

2. Set the version, with the same option, and open a release pull request:

   ```sh
   dev release apply
   ```

   This writes the version to `src/package.blood` and `src/command.blood`. The two
   must be equal. `node scripts/version.mjs` checks that and prints the version.
3. Merge the pull request to `main`.
4. Start [`release.yml`](.github/workflows/release.yml) by hand. By default it is a
   dry run, which publishes nothing and needs no approval. It runs from `main` or a
   `release/*` branch.
5. Start it again from `main` with `dry_run` off, and approve the job that publishes. It
   uses the environment `npm`.

The workflow builds the four targets and runs the tests. It packs the npm packages once with
`dev npm pack`, as `[extension.npm]` in [`dev.toml`](dev.toml) declares, and installs these
files with npm and pnpm on Linux and macOS. A real release then runs `dev release publish`,
which reads `[release]` in the same file. It pushes the `vX.Y.Z` tag and publishes the four
platform packages and then `@convesoft/zban` to npm with OIDC Trusted Publishing. Last, it
creates the GitHub Release with its notes, the archives and `SHA256SUMS`. A prerelease gets
the npm dist-tag `next`, and a stable version gets `latest`. If that tag is already on a
higher version, the new one gets `old`. After that, `dev npm verify` installs the version from
npm and starts it.

If the job that publishes stops, choose **Re-run failed jobs** in the same run. It continues
with the same files. Do not start a new run for that version, because its files can differ
and npm refuses other content for a version that it has.

## License

zban is available under your choice of the [MIT license](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE).

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in zban by you, as defined in the Apache-2.0 license, shall be dual
licensed as above, without any additional terms or conditions.
