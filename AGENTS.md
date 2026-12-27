# Agent instructions

**IMPORTANT**: this project tracks its work with zban. If your instructions already
contain the zban workflow guide (it starts with `# zban workflow`), for example from
the zban MCP server, follow it and use the zban tools. Otherwise, before anything
else, run `zban prime` and follow its output.

Use the zban MCP server configured in `.mcp.json`, which starts `zban mcp` from
`PATH`. In a worktree, pass `directory` on every MCP call or start the session
in that worktree. Without MCP, use the `zban` command line. Both run the `zban`
on your `PATH`, installed from a GitHub release (see `README.md`) or with
`cargo install --path . --locked` from this checkout. Use
`cargo run -q -- <command>` only to try out an unreleased change to zban itself
that the task depends on, such as a new option or a changed issue format. The
installed `zban` reads and writes the same issue format as `main`. The rules
below add to the guide.

## Project and scope

zban tracks issues in Markdown files in the repository. Keep the tool small
(`GOAL-SMALL-TOOL`). Read `ADR-SMALL-SCOPE` before proposing a new capability.
V1 excludes claims, cross-worktree state, Git automation, agent execution,
UIs, query languages, templates, and custom fields. For an exception, propose
a draft requirement and decision in Mara and ask the user before implementing it.

Keep the user guide and durable goals (`GOAL`), observable requirements (`REQ`),
decisions (`ADR`), and active risks (`RISK`) in `docs/*.mara.md`. Update affected
items before changing behaviour. Keep `.zban/` issues to task steps, notes,
and results. Cite IDs such as `REQ-READY` instead of copying the contract.
Change the schema and rules in `.mara/` only when the task calls for it.

## Commands

Run these from the repository root. [t3.json](t3.json) registers them for skills.
Add or change one with `/set-up-project-commands`. Durations are from a 32-thread
machine, first with an empty build directory, then after an edit to `src/lib.rs`.

| Name | Tools and environment | Duration | Tests run | Report format and path if any |
| --- | --- | --- | --- | --- |
| `test` | `cargo test --locked`: the full suite. Needs the toolchain of `rust-toolchain.toml`. | 12 s, 4 s | 234 | None. Results go to the terminal. |
| `check` | `pnpm run check`: formatting and Clippy. Needs pnpm and the same toolchain. | 7 s, 1 s | None | None |
| `check:assumptions` | `pnpm run check:assumptions`: `zban check` and Mara's schema and project validation. Needs `zban` on `PATH`, pnpm and a host that Mara supports (see below). | 1 s | None | None |
| `benchmark:cli` | `pnpm run benchmark:cli`: release build, then the time and peak memory of each command on 100, 1,000 and 10,000 issues. Needs pnpm, the same toolchain, Node 26 and Hyperfine 2 on `PATH`. | 32 s, 18 s, or 49 s with a second executable | None | None. Markdown tables go to the terminal. |
| `verify:cli` | `pnpm run verify:cli [CANDIDATE]`: compares a zban executable with the Rust version pinned in `reference/cli.mjs`: output, exit status and files. Needs pnpm, Node 26, `tar`, the same toolchain and a user other than root. | 12 s, after a first build of 42 s on 4 threads | 462 | One JSON array of `{id, expected, actual}` on stdout. |

- Build with `cargo build --locked`, which writes `target/debug/zban`. Run one test
  file with `cargo test --locked --test suite <name>::`, such as `relations::`. The filter
  matches anywhere in a name, so add `-- --skip lifecycle_cli::` for `cli::`. Add a
  test file as a module of `tests/suite/main.rs`. A file directly under `tests/`
  becomes another binary to link.
- To run the suite against another executable, such as a port, set `ZBAN_BIN` to its
  absolute path: `ZBAN_BIN=/path/to/zban cargo test --locked`. Half of the tests exercise
  only Rust code and pass regardless. `.audit/rust-only-tests.md` lists them. Start zban
  in a test only through `tests/suite/common/`.
- Where Berth queues builds, run debug builds, tests and checks without the `berth`
  prefix. `.berth.toml` exempts them because they take seconds and the queue can take
  minutes. Release builds, `cargo mutants`, `cargo install` and benchmarks still queue.
- To compare other executables with this checkout, such as a port to another language, name
  each one: `pnpm run benchmark:cli port=../port/zban`. Pass
  optimized native binaries, not a launcher such as the npm `zban` script. The benchmark
  refuses an executable whose results differ from what the generated project requires
  (`ADR-BENCHMARK-CLI`).
- The Blood port in `port/` is on trial (`zb-kwegj8`). Run Blood there only through
  `port/blood`, such as `port/blood check` and `port/blood test` (2 s in a new worktree,
  16 s without cached results). After a change to `port/files.blood`, also run
  `node reference/guards.mjs [PATTERN]`, which breaks each guard and requires a failing
  test (about 10 s each). Compare a build with Rust by
  `node reference/cli.mjs port/out/zban --accepted reference/accepted.json` and by
  `node reference/sessions.mjs port/out/zban [SEED] [COUNT]`, which runs random sessions
  (5 per second).
- In a fresh checkout, run `rustup toolchain install` and
  `pnpm install --frozen-lockfile`. On a new machine, also run
  `pnpm mara --no-daemon code add rust` and the same with `yaml`. For the benchmark, run
  `cargo install hyperfine --version 2.0.0 --locked`.
- Mara needs Node 26.1.0 or later and Linux on x64 or
  arm64 with glibc 2.35 or later and Landlock. On another host, such as macOS, run
  `check:assumptions` in a Linux environment that meets this.

## Verification

- Every `verifies` marker in `src/` and `tests/` is on a test that `test` runs. For
  changed paths, list the linked ones with
  `pnpm mara --no-daemon query view affected-tests --input path=<path> --limit 100`.
  Repeat with `--cursor` while the output names one.
- The tests drive the real binary and MCP server. No separate driver is needed.
- CI on a pull request checks the contents of the main npm package. The checks in
  `release.yml` run only there: on `main` or `release/*`, for a version without a tag
  or npm release. For a change to that workflow, `scripts/package-npm.mjs` or `npm/`,
  report that they have not run. They run in the dry run before the next release,
  which skips publishing and the smoke test of the public registry.
- After changing a guard in `src/store.rs` against lost or partial writes, disable it
  in a scratch copy and confirm that the intended test fails. Start from
  `REQ-NO-LOST-UPDATES`, `REQ-PRESERVE-CONTENT` and `ADR-WRITE-LOCK`.

- Cap each test process when you run `cargo mutants`. Some mutants of the parsers
  allocate without end, and uncapped runs have been killed for lack of memory. With a
  cap, such a mutant fails its test. Pass `-f <file>` for the files in question.
  `prlimit` needs Linux:

  ```sh
  (
    out=$(mktemp -d "$TMPDIR/agent.XXXXXXXX")
    host=$(rustc --print host-tuple)
    name=$(printf '%s' "$host" | tr 'a-z-' 'A-Z_')
    export CARGO_BUILD_JOBS=4 CARGO_BUILD_TARGET="$host"
    export "CARGO_TARGET_${name}_RUNNER=prlimit --data=300000000 --core=0"
    cargo mutants -j 2 --timeout 40 -o "$out" -f src/markdown.rs
  )
  ```

## Working on an issue

- Read the Mara items an issue cites before writing code.
- Set an issue `done` only when its `Done when` checks actually pass, apart from
  CI on its own pull request (next rule), and name the checks you ran in
  `## Summary of Changes`.
- If the only check left is CI on the issue's own pull request, tick it, close
  the issue in that pull request and say in `## Summary of Changes` that CI on
  the pull request covers it. Pull requests are merged only once CI is green, so
  the issue reaches `main` closed only if the check passed. If CI fails, fix it
  in the same pull request.
- Create issues only with `zban create` or the `create_issue` tool, which
  generate an ID that is unused in `.zban/` and `.zban/archive/`. Never choose
  an ID yourself.
- Keep one issue per pull request. File newly discovered work separately
  with `--discovered-from`.
- Before closing an issue, record the approaches you tried and ruled out.

## Mara

Use the repository's `@convesoft/mara` through `pnpm mara`. Run `pnpm mara prime`
for the workflow. Inspect `pnpm mara schema list` and `pnpm mara schema get <name>`
before choosing a type or relation.

1. Find the items linked to one repository path. If the result is empty, try
   its parent directory and `pnpm mara search <term>`.
2. Run `grounding` for a requirement or decision. Read each relevant item with
   `pnpm mara get <ID>`. Use `pnpm mara relation list <ID>` for links in both
   directions, including links to goals.
3. Inspect `enforcement-map` for live code links. Acceptance records agreement.
   Cite actual check runs for completion.

```sh
pnpm mara --no-daemon query view file-grounding --input path=src/relations.rs
pnpm mara --no-daemon query view grounding --id REQ-READY
pnpm mara --no-daemon query view enforcement-map --limit 100
```

Put one marker per comment line above the declaration or check. Use `//`
in Rust and `#` in workflows. Register other file families in `.mara/config.toml`.

- `// @mara implements REQ-READY` identifies an implementation boundary.
- `// @mara enforces REQ-FIXED-VOCABULARY` identifies a type, visibility
  rule, lint, or static CI check.
- `// @mara verifies REQ-READY` identifies a behavioural test.

Never strip `@mara` comments.

An accepted requirement needs an accepted basis and an automated check.
`Enforcement: structural` requires `enforces`. `Enforcement: behavioral` accepts
`verifies` or `enforces`. Omit enforcement on pure scope and tradeoff decisions.
An implementation link alone supplies no check. Only waive a genuine gap
with an accepted `RISK` of `Kind: verification-gap` that threatens the item
and a separate accepted `ADR` that accepts the risk. An operational risk
cannot waive enforcement.

After editing knowledge, run all three commands and require zero errors.

```sh
pnpm mara --no-daemon project fix
pnpm mara --no-daemon schema validate
pnpm mara --no-daemon project validate
```

## Rust

- Keep issue operations in the Rust core and the CLI and MCP adapters thin
  (`ADR-CLI-AND-MCP`).
  zban starts no external processes (`REQ-NO-GIT`).
- Use the crates named in `ADR-DEPENDENCIES`. Adding another runtime dependency
  needs a recorded decision first.
- Before reporting work as done, run `test`, `check` and `check:assumptions` from
  [Commands](#commands). Report which checks ran.
- Test the observable behaviour in each cited requirement. Prefer the real
  binary or MCP protocol over mocks. Link each test to the item it checks.
- Temporary files: never hard-code `/tmp`. Use `$TMPDIR` when it is writable and
  disk-backed, otherwise `$HOME/.tmp` with mode `0700`. Create scratch directories
  with `mktemp -d "$TMPDIR/agent.XXXXXXXX"`, prefer `$XDG_RUNTIME_DIR` for Unix
  sockets and remove your own files when done.

## Commits

Use Conventional Commits without a scope (`<type>: <imperative summary>`), and add a
`Refs: zb-xxxxxx` footer naming the issue(s) involved. Mark breaking changes
with `!`.

Pull requests are squash-merged, one issue per pull request. The title follows
the commit format above and becomes the commit subject on `main`. The
description becomes the commit body. Fill in `.github/pull_request_template.md`,
tick only the checks you actually ran, link follow-up issues under known
limitations, and complete the `Refs:` footer. Write each paragraph of the
description on a single line. GitHub wraps the squash commit body itself, and
manual line breaks leave it ragged.

Default hand-in: a pull request to `main` that merges by squash auto-merge.

- You may push your issue branch and open its pull request without asking.
- Enable squash auto-merge, also without asking, only when the review has cleared
  the current head. GitHub then merges it once the required checks pass.
- Disable auto-merge before you push another commit. The new head needs its own
  review.

Review: every pushed head gets an independent review. Exempt: changes to `.zban/`
only. Sensitive paths, where any change gets `thermo-nuclear-review`:
`.github/workflows/`, `scripts/`, `npm/` and `src/store.rs`.

## Delegation

Defaults for the children that this project's threads start, under the names
`orchestrator_capabilities` lists. A model or reasoning level named in the
request overrides them. Keep three different models in the reviewer, second
opinion and fallback rows, and different vendors in the first two.

| Child | Provider and model | Reasoning level |
| --- | --- | --- |
| Worker | Claude `claude-opus-5-6` | `medium` |
| Reviewer | Codex `gpt-6.3-astra` | `high` |
| Explorer (read-only) | Claude `claude-sonnet-5-6` | `low` |
| Second opinion or judge | Antigravity `gemini-4-neon` | `high` |
| Fallback | Claude `claude-fable-5-2` | `medium` |
