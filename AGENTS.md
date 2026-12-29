# Agent instructions

**IMPORTANT**: this project tracks its work with zban. If your instructions already
contain the zban workflow guide (it starts with `# zban workflow`), for example from
the zban MCP server, follow it and use the zban tools. Otherwise, before anything
else, run `zban prime` and follow its output.

Use the zban MCP server configured in `.mcp.json`, which starts `zban mcp` from
`PATH`. In a worktree, pass `directory` on every MCP call or start the session
in that worktree. Without MCP, use the `zban` command line. Both run the `zban`
on your `PATH`, installed as `README.md` describes. Use a build of
this checkout (see [Commands](#commands)) only to try out an unreleased change to
zban itself that the task depends on, such as a new option or a changed issue
format. The installed `zban` reads and writes the same issue format as `main`. The
rules below add to the guide.

## Project and scope

zban tracks issues in Markdown files in the repository. The program is the Blood
package in `src/`. The tests that drive it from outside are in `tests/`, a second Blood package.
`npm/` holds the TypeScript bindings of the npm package and their tests (`ADR-TYPESCRIPT-BINDINGS`).
Keep the tool small (`GOAL-SMALL-TOOL`). Read `ADR-SMALL-SCOPE` before proposing a new
capability.
V1 excludes claims, cross-worktree state, Git automation, agent execution,
UIs, query languages, templates, and custom fields. For an exception, propose
a draft requirement and decision in Mara and ask the user before implementing it.

Keep the user guide and durable goals (`GOAL`), observable requirements (`REQ`),
decisions (`ADR`), and active risks (`RISK`) in `docs/*.mara.md`. Update affected
items before changing behaviour. Keep `.zban/` issues to task steps, notes,
and results. Cite IDs such as `REQ-READY` instead of copying the contract.
Change the schema and rules in `.mara/` only when the task calls for it.

## Commands

[dev.toml](dev.toml) declares these commands, and [`dev`](https://github.com/convesoft/dev)
0.5.0 or later runs them. CI uses the `dev` that `package.json` pins. Add or change one with `/set-up-project-commands`. Durations are
from a laptop with 4 threads, first in a new worktree, then again after an edit.

| Command | Tools and environment | Duration | Tests run | Report format and path if any |
| --- | --- | --- | --- | --- |
| `dev test [NAME]` | `scripts/test.sh`: the tests in `src/`, then those in `tests/`, against a debug build. Needs Blood. | 28 s, then 29 s | Yes | None. Results go to the terminal. |
| `dev test --variant bindings` | `scripts/test-bindings.sh`: the tests in `npm/` with Vitest, against a debug build or `ZBAN_BIN`. Needs pnpm, Blood and Node. | 2 s | Yes | None |
| `dev check` | `pnpm run check`: `blood check` for both packages and `tsc` for `npm/`. Needs pnpm, Blood and Node. | 3 s, then 1 s | No | None |
| `dev check --variant assumptions` | `pnpm run check:assumptions`: `zban check` and Mara's schema and project validation. Needs pnpm and a host that Mara supports (see below). It uses the zban that `package.json` pins, so raise that pin when the issue format changes. | 2 s | No | None |
| `dev verify contracts` | `pnpm run verify:contracts`: every test, then Mara's gate `tests-passed` for each contract with linked tests. Runs `dev check` first. For a failed test it prints only the place, name and state, so run `dev test NAME` for the rest. Needs all of the above. | Like `dev checks` | Yes | The rows of each Mara query as JSON in `target/contracts/`. |
| `dev verify guards [PATTERN]` or `[PART/PARTS]` | `pnpm run verify:guards`: breaks each guard against lost or partial writes in a scratch copy and requires a failing test. Needs pnpm and Blood. | 21 min, or 8 min as three calls at once: `1/3`, `2/3` and `3/3` | Yes | None |
| `dev benchmark cli [NAME=PATH...]` | `pnpm run benchmark:cli`: release build, then the time and peak memory of each command on 100, 1,000 and 10,000 issues. Needs pnpm, Blood, musl, Node 26 and Hyperfine 2 on `PATH`. | 3 min with one other executable | No | None. Markdown tables go to the terminal. |
| `dev checks` | `dev check`, then `dev verify contracts`, which runs every test. `dev check --variant assumptions` runs beside them. | 39 s, then 31 s | Yes | See above |
| `dev build` | `scripts/blood build`: a debug build in `src/zban`. Needs Blood. | 1 s | No | None |
| `dev setup` | Prepares a fresh checkout: the packages of pnpm and Blood. Needs pnpm and Blood. | 1 s with warm caches | No | None |

- Run Blood only through `scripts/blood`, such as `scripts/blood check`. It keeps one store
  per checkout, so worktrees do not wait for each other. `scripts/blood build` writes
  `src/zban`. A debug build with the test pause is
  `scripts/blood build zban.debug.main -o out/zban-debug`, which writes `src/out/zban-debug`.
- `scripts/blood --tests` does the same for the package in `tests/`, such as
  `scripts/blood --tests check`. Its tests need `ZBAN_BIN`, so run them with `dev test NAME`.
- Blood answers a test from its cache until code that the test uses changes. Those in `tests/`
  always run.
  `BLOOD_NO_VERDICT_CACHE=1` runs them all.
- Run part of the tests in `tests/` with `dev test NAME::`, such as `ids::`. The filter
  matches anywhere in a name.
- To add an outside test, write `tests/<name>_tests.blood` with `namespace suite.<name>`. No list
  names the files. The namespace keeps its helpers apart from those of other files. Start zban
  only through `tests/run.blood` or `tests/client.blood` (MCP), and see `tests/ids_tests.blood`
  for the form. Follow each `start`, `connect` or temporary directory with the `defer` that its
  comment names. A failed `assert` ends the test without running any `defer`, a failed `?` runs
  them. So check with `suite.require` while a zban runs.
- A change to the JSON output of `list` or `show` also changes the schema in `npm/index.mts`. The tests
  there fail for a field that the schema lacks.
- To run these tests against another executable, set `ZBAN_BIN` to its absolute path:
  `ZBAN_BIN=/path/to/zban scripts/test.sh`. It must be a debug build, because the tests of
  interrupted writes need the pause. Give a new one of those `@tag("pause")`. For a release build, run
  `ZBAN_BIN=/path/to/zban scripts/blood --tests test --skip-tag pause`, as `targets.yml` and
  `release.yml` do.
- After a change to `src/files.blood`, run `dev verify guards`.
- `dev` runs the steps of one call side by side, and only `needs` in `dev.toml` keeps two apart. A task
  that runs Blood on this checkout or writes `src/out/zban-debug` must need, or be needed by, each
  other such task of the same call. Do not start two such calls at once in one checkout either:
  Blood stops a check when a test starts on its store.
- `dev` queues `verify guards` and `benchmark cli` itself. The other commands take seconds and the
  queue can take minutes, so they do not wait.
- `dev` runs each command from the repository root, wherever you call it. Give paths from there or
  absolute ones, such as the `PATH` of `benchmark cli`.
- To compare other executables with this checkout, name each one:
  `dev benchmark cli old=/path/to/zban`. Pass optimized native binaries, not a launcher such
  as the npm `zban` script. The benchmark refuses an executable whose results differ from what
  the generated project requires (`ADR-BENCHMARK-CLI`).
- In a fresh checkout, install the Blood release that `src/package.blood` pins, then run
  `dev setup`. `dev doctor` names missing programs that `dev setup`, `dev build`, `dev checks` and the
  MCP servers need. The table lists the tools of every command. On a new machine, also run
  `pnpm mara --no-daemon code add blood` and the same with `yaml` and `typescript`. Every build
  needs `clang`. Release builds on Linux also need `musl-dev` and `lld`. For the benchmark, put the
  program of the [Hyperfine 2.0.0 release](https://github.com/sharkdp/hyperfine/releases/tag/v2.0.0) on `PATH`,
  because Ubuntu's package is version 1.
- Mara needs Node 26.1.0 or later and Linux on x64 or
  arm64 with glibc 2.35 or later and Landlock. On another host, such as macOS, run
  `dev check --variant assumptions` in a Linux environment that meets this.

## Verification

- Ask Mara which tests and guards belong to the changed paths, then run
  `dev verify contracts`, which judges every contract by its linked tests. `$paths` is a file
  with a JSON list of paths.

  ```sh
  pnpm mara --no-daemon query view affected-tests --input "path=@$paths" --limit 100
  pnpm mara --no-daemon query view affected-enforcement --input "path=@$paths" --limit 100
  pnpm mara --no-daemon query view verification-gaps --input "path=@$paths" --limit 100
  ```

  Repeat with `--cursor` while the output names one.
- When a change moves or removes tests or `@mara` markers, compare it with its base by
  `verification-changes` and `test-changes` (`/govern-verification`). A green run does not
  show a test that is gone.
- The tests in `tests/` drive the real binary and MCP server. No separate driver is needed.
  They cannot see a missing directory sync or a missing comparison before a delete. The tests in
  `src/` and `dev verify guards` do.
- After a change to `.github/workflows/`, run `scripts/lint-workflows.sh`, as CI does. It
  downloads pinned actionlint and shellcheck. It does not show that a workflow works.
- CI on a pull request only checks that npm has the packages that `dev.toml` declares. The checks
  in `release.yml` run only there: a dry run on `main` or `release/*`, a real release only on
  `main`. For a change to that workflow, `[release]` or `[extension.npm]` in `dev.toml`,
  `.github/actions/install-tools`, `scripts/prepare-release.sh`, `scripts/build-release.sh` or
  `scripts/version.mjs`, report that they have not run.
  They run in the dry run before the next release, which needs no approval and skips
  publishing and `dev npm verify`. The dry run needs a version that npm
  does not have, because `dev-npm` refuses other content for one that it has. Only on `main`
  does it also check the release with `dev release publish --dry-run`.
- `targets.yml` builds and tests the static Linux programs after a merge to `main`, not on a
  pull request. Before the merge of another Blood release or of a change to
  `scripts/build-release.sh`, run it by hand on the branch and wait for it to pass, because
  the tests of the pull request do not cover these:
  `gh workflow run targets.yml --ref <branch>`.
- `guards.yml` runs `dev verify guards` after a merge to `main` that changes `src/` or what runs the
  check, such as `dev.toml`, not on a pull request. Run it yourself after a change to
  `src/files.blood`. The workflow splits it into four jobs, `1/4` to `4/4`. Part `2/4` is every fourth
  guard from the second, so a new guard needs no change there. To repeat one job, run
  `dev verify guards 2/4`. To repeat one guard, pass a pattern that matches its description, such as
  `dev verify guards '^move: the lock'`.
- No CI job runs on macOS for now. Report macOS as untested unless you ran the checks on a Mac.
- After changing a guard in `src/files.blood` against lost or partial writes, add its broken
  form to `scripts/verify-guards.mjs`. Start from `REQ-NO-LOST-UPDATES`, `REQ-PRESERVE-CONTENT`
  and `ADR-WRITE-LOCK`.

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

Use the Mara MCP server configured in `.mcp.json`, which starts `mara mcp` from `PATH`. In a
worktree, pass `project` on every MCP call or start the session in that worktree. The commands
below are the form without MCP. `pnpm mara` runs the version that `package.json` pins, as the
checks and CI do, so keep the one on `PATH` at that version. Run `pnpm mara prime` for the
workflow. Inspect `pnpm mara schema list` and `pnpm mara schema get <name>` before choosing a type or relation.

1. Find the items linked to one repository path. If the result is empty, try
   its parent directory and `pnpm mara search <term>`.
2. Run `grounding` for a requirement or decision. Read each relevant item with
   `pnpm mara get <ID>`. Use `pnpm mara relation list <ID>` for links in both
   directions, including links to goals.
3. Inspect `enforcement-map` for live code links. Acceptance records agreement.
   Cite actual check runs for completion.

```sh
pnpm mara --no-daemon query view file-grounding --input path=src/relations.blood
pnpm mara --no-daemon query view grounding --id REQ-READY
pnpm mara --no-daemon query view enforcement-map --limit 100
```

Put one marker per comment line above the declaration or check. Use `//`
in Blood and TypeScript, and `#` in workflows. In Blood, put it below the `///` lines and above
any `@derive`. Register other file families in `.mara/config.toml`.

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

## Code

- Keep issue operations pure where possible, and the CLI and MCP adapters thin
  (`ADR-PURE-CORE`). Test a rule on the pure function. Use the in-memory file system only for
  tests of files, because Blood never caches those.
- zban starts no external processes (`REQ-NO-GIT`).
- Use only the packages named in `ADR-BLOOD-DEPENDENCIES`. Another one needs a recorded
  decision first. The tests in `tests/` never use zban's own code.
- Before reporting work as done, run `dev checks`. Report which checks ran.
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
  Do not wait for `targets.yml` or `guards.yml`, neither before the merge nor after it.
  Only another Blood release or a change to `scripts/build-release.sh` needs a passed run
  before auto-merge (see [Verification](#verification)). A failure on `main` stops no other
  work and needs no revert. Fix it in a pull request of its own.
- Disable auto-merge before you push another commit. The new head needs its own
  review.

Review: every pushed head gets an independent review. Exempt: changes to `.zban/`
only. Sensitive paths, where any change gets `thermo-nuclear-review`:
`.github/`, `scripts/`, `[extension.npm]` in `dev.toml`, `src/files.blood`, `src/header.blood` and
`src/package.blood`.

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
