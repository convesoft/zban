# Decisions and risks

## Decisions

---

<a id="01M764FJ3Z76SNWB69FYE8BQRG"></a>

### Store issues as plain files in the repository

| Type | Decision |
| --- | --- |
| ID | ADR-FILES-IN-REPO |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-ONE-FILE](issues.mara.md#01M764FJ3ZF9DQZ05TX19YZKPY) |

Store each issue beside the code so a checkout works offline. A database would
require a separate merge protocol. Keep no shared index or server.

---

<a id="01M764FJ3ZAAC9D0V2C1WQY9CB"></a>

### Limit v1 to issue tracking

| Type | Decision |
| --- | --- |
| ID | ADR-SMALL-SCOPE |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Justifies | [REQ-NO-GIT](issues.mara.md#01M764FJ3ZMN288AGT0HD4V1DW) |

Limit v1 to issue files, relations, readiness, lifecycle, handoffs, integrity checks,
CLI, MCP, and the agent guide. Leave coordination and presentation to callers.
Claims, locks on work, shared worktree state, Git automation, agent execution,
worktree management, and terminal or web UIs are out of scope. So are query
languages, templates, custom fields, configurable vocabulary, manual ordering,
assignees, and time tracking. A configurable tracker would force agents to learn each
project's rules.

---

<a id="01M764FJ3ZDTFAZ4GG9A8BJ03S"></a>

### Rely on the in-progress status instead of claims

| Type | Decision |
| --- | --- |
| ID | ADR-NO-CLAIMS |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Justifies | [REQ-READY](issues.mara.md#01M764FJ3ZGP807YGG3R6CBPNN) |
| Accepts | [RISK-DUPLICATE-WORK](#01M764FJ3ZM69JRX3088WM98RP) |

Use `in-progress` to signal work in a checkout. It grants no ownership. Exclusive
claims would need shared state across worktrees and recovery after an agent stops.

---

<a id="01M764FJ3ZYNNKFADFY3G06GRD"></a>

### Hardcode statuses, types and priorities

| Type | Decision |
| --- | --- |
| ID | ADR-FIXED-VOCABULARY |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Justifies | [REQ-FIXED-VOCABULARY](issues.mara.md#01M764FJ3ZJGRCCPD3K9XH12B0) |
| Enforcement | structural |

Use one vocabulary for every project so an agent can rely on the same guide
everywhere. Reject project-defined states because they would change readiness and
closing rules.

---

<a id="01M764FJ3ZADMY1PJZ654H5PHK"></a>

### Use short random IDs with a project prefix

| Type | Decision |
| --- | --- |
| ID | ADR-RANDOM-IDS |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-MERGE-SAFE-IDS](issues.mara.md#01M764FJ3ZQ5N4A9NJC8NNK6SA) |
| Enforcement | behavioral |

Use a project prefix and 30 random bits in the filename. A shared counter would
collide on branches. UUIDs are long to type, and title slugs would force renames.
Only local uniqueness is guaranteed.

---

<a id="01M764FJ3ZWDY1N7FRADERZ3XJ"></a>

### Archive when closing rather than on command

| Type | Decision |
| --- | --- |
| ID | ADR-AUTO-ARCHIVE |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-AUTO-ARCHIVE](issues.mara.md#01M764FJ3ZKD4N35SRK3JR3Y3B) |
| Enforcement | behavioral |

Let status determine the directory so a checkout separates current work from history.
A manual archive command would leave closed work in the active directory until
someone ran it. Keep archived issues addressable.

---

<a id="01M764FJ3Z8SW2MT7EAP58RF8R"></a>

### Shape the file format for Git merges

| Type | Decision |
| --- | --- |
| ID | ADR-MERGE-FRIENDLY-FORMAT |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-PRESERVE-CONTENT](issues.mara.md#01M764FJ3Z0CDR7D6WGHMJYWXK) |
| Justifies | [REQ-RELATIONS](issues.mara.md#01M764FJ3ZZZJS6M31EWC6TJMG) |
| Enforcement | behavioral |

Write keys in a fixed order, one list entry per line, and store each link once. Two
copies of a link can disagree. Omit `updated_at` because it would conflict on every
parallel edit. Git keeps the history.

---

<a id="01M777QQGMRG4N17FAT4EGF628"></a>

### Keep handoffs as notes on issues, written and read on request

| Type | Decision |
| --- | --- |
| ID | ADR-HANDOFF-ON-ISSUE |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Justifies | [REQ-HANDOFF](agents.mara.md#01M777QQGMEKBF23H6FN17YY39) |
| Enforcement | behavioral |

Keep one note in the issue so it travels with the branch. Agents write and resume it
on request. Automatic session hooks cannot reliably choose an issue, and sending all
notes would expose unrelated work.

---

<a id="01M81JCJFBWY36PNAJD0Y3B125"></a>

### Ship platform binaries and versioned docs on npm

| Type | Decision |
| --- | --- |
| ID | ADR-NPM-DISTRIBUTION |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Enforcement | structural |

Ship a main package with the command, versioned docs and the
[TypeScript bindings](typescript.mara.md), and exact optional dependencies on four platform
packages, which hold the program and its notices. `[extension.npm]` in
`dev.toml` declares them, and `dev npm` packs, publishes and checks them, so zban has no npm
scripts of its own. It uses npm for all of this. The npm of the runner is enough, except to
publish, because Trusted Publishing needs npm 11.5.1 or later. Publishing with pnpm would need no
Node, but waits for a fix: `dev npm` 0.4.1 cannot read the dist-tags from pnpm on GitHub, where
pnpm prints more lines with them. The Linux programs are static, so their platforms name no C
library.

The launcher is `direct`: an install script of the main package puts the program in the place
of the command. So no Node process stands around it, and it is the process that the caller
started, which matters for a command that agents call often and for an MCP server that a client
stops. With npm, nothing runs before it. pnpm puts a shell script of its own before every
command, which then becomes the program.

The price is that users must allow the script. If it is blocked, the command prints how to
allow it and exits with 127, and does not start the program in another way, because then
nobody would notice. The script only copies the program of the installed platform
package and downloads nothing. The operator decided this on 2026-12-27, for 2.0.0.

Rejected: the launcher `node`, as up to 2.0.0-rc.4, which starts a Node process for each call
and has to pass signals on. Rejected: the launcher `shell`, which needs no permission, but runs
a script before each call and needs macOS 12.3 or later.

Keep `src/package.blood` authoritative for the version, and fail a release when
`src/command.blood` names another version, so a tagged checkout reports its own. Publish
platform packages first with trusted publishing. Do not store a registry token.

`dev` computes the version and the notes from the commits and releases as `[release]` in
`dev.toml` declares. It pushes the tag first, then publishes to npm through
`@convesoft/dev-npm`, and creates the GitHub release last. So a commit that comes later
cannot continue a stopped release, and a GitHub release means that everything is
published. A stopped release continues with the files that it built, because npm refuses
other content for the same version. The job that publishes installs the pinned `dev`
without a cache, so that nothing that another run stored reaches it. Nx is rejected. It
needed a version plugin of our own, and the npm part was a script in the workflow.

Pack only in the manually dispatched release workflow, because `dev npm pack` needs the
programs of all four platforms. It refuses a program for another platform or version, and a
package that lacks a declared file. One job packs once. Every later job uses these files: one
installs them with npm and with pnpm and runs zban on Linux and macOS, one previews them, and
one publishes them, only after the installation worked. After that, `dev npm verify` installs the
version from npm. On pull requests and pushes to `main`, `dev npm check` reads the
declaration and checks that npm has each package. So a mistake in the content of a package shows
only in the dry run. A dry run checks the release commit before publication. It is a job
of its own with a read-only token and no approval, because it publishes nothing.

Publish only from `main`, through the environment `npm`, which trusted publishing
names. A dry run may also run from `release/*`, where it leaves out the check of `dev`,
which refuses commits that are not on `main`. The version decides the dist-tag: `next` for
a prerelease and `latest` for a stable version, or `old` if that tag is on a higher
version. So no input can give a release candidate to every user.

---

<a id="01MASH37GN2NPKGHE7BA6YX0XD"></a>

### Benchmark the command line as whole processes

| Type | Decision |
| --- | --- |
| ID | ADR-BENCHMARK-CLI |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |

Time each command from launch to exit with Hyperfine, on generated projects of fixed
content. Any executable with the same command line can take part, so a port to another
language runs the same benchmark. Check the output of every executable before timing it,
because a wrong answer can be fast. Benchmark libraries time
functions inside one process and cannot run a port. Report times without a limit,
because they depend on the machine. The benchmark does not cover the MCP server.

---

<a id="01M76XFGSJ81ZR60CGYEMESP5K"></a>

### Keep child outcomes independent

| Type | Decision |
| --- | --- |
| ID | ADR-NO-CASCADE |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Justifies | [REQ-CLOSE-CHECKLIST](issues.mara.md#01M764FJ3Z4DX6RS09TWKY84QC) |
| Enforcement | behavioral |

Require an explicit close for each child so each keeps its own outcome. Cascading a
parent's status could hide unfinished work and leave a partial update. Force bypasses
the guard only on the named issue.

---

<a id="01M81NANBTX4F8FH8A3NVBPCTA"></a>

### Let a draft ancestor hold back its descendants

| Type | Decision |
| --- | --- |
| ID | ADR-DRAFT-HOLDS-DESCENDANTS |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Justifies | [REQ-READY](issues.mara.md#01M764FJ3ZGP807YGG3R6CBPNN) |
| Enforcement | behavioral |

Park a subtree by marking its root `draft`. Leave child statuses intact so promotion
restores the ready list. A tag convention would depend on every agent remembering a
filter. An `in-progress` ancestor alone never blocks work.

---

<a id="01M77YZD0BXR4H9NYMR7CFMW6R"></a>

### Coordinate readers and writers in one checkout

| Type | Decision |
| --- | --- |
| ID | ADR-WRITE-LOCK |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-NO-LOST-UPDATES](issues.mara.md#01M76XFGSJMTW8EQ1TN4W3KV1F) |
| Justifies | [REQ-BODY-EDITS](cli.mara.md#01M764FJ3ZZC411PJMKE9WERPY) |
| Enforcement | behavioral |

Share a directory lock across a read and take it exclusively for comparisons and
replacements, moves, or deletions. Compare the entire batch before its first rename.
Compare the source bytes under the same lock as the move. Another writer can
reopen an issue between the replacement and the move.
Comparing outside the lock loses concurrent writes. A lock file could survive a
crash. This lock covers neither other checkouts nor editors, and it cannot roll back
a partial batch. Reserve `conflict` for changes detected before the update
writes any file. Even a single saved append would run twice on retry.

---

<a id="01MAWCX9K9J0X7HM7JQWTHF7YH"></a>

### Ask for the next files after slow reads

| Type | Decision |
| --- | --- |
| ID | ADR-READ-AHEAD |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Enforcement | behavioral |

Time the directory entries that a load goes through in groups of eight. When a group takes
longer than 240 µs, open the issue files among the next 64 entries one at a time, advise the
system to read each, and close it at once. The first command after a restart then waits for
many files together instead of one after the other.

The limit is 30 µs an entry. On the laptop where this was measured, the median file took 6 µs
from memory and 62 µs from its NVMe disk. A disk that answers faster than the limit gains
nothing. A long delay while reading from memory costs one batch of needless advice. Loads from
memory were 0.1 to 1.5% slower at the median, which the faster first command outweighs. Do nothing on macOS, where Blood ignores the
advice and the extra opens would be wasted.

Advice is only a hint. It runs under the shared lock of ADR-WRITE-LOCK, a failure
is ignored, and every file is then read as before, so that errors stay the same. Check just
before the open that the entry is still a regular file, because opening a pipe would take its
writer away from the read. Accept that a pipe can still appear between the check and the
open. The read then waits for a second writer with the lock held, as it already does for a
swapped pipe without a writer. No test sees the advice itself, only the opens around it.

Rejected: advising every file, because a load from memory would open each file twice.
Rejected: timing each file, which made loads from memory more than 1% slower. Rejected: judging only the first files, because the rest may differ. Rejected: threads,
because one thread with advice needs no second way to read files.

---

<a id="01M785TJ0TQG6K5K6WJS3G8GBE"></a>

### Create issue files by renaming where hard links are unsupported

| Type | Decision |
| --- | --- |
| ID | ADR-CREATE-WITHOUT-HARD-LINKS |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-NO-LOST-UPDATES](issues.mara.md#01M76XFGSJMTW8EQ1TN4W3KV1F) |
| Justifies | [REQ-PRESERVE-CONTENT](issues.mara.md#01M764FJ3Z0CDR7D6WGHMJYWXK) |
| Enforcement | behavioral |

Publish complete files by hard link so a taken name fails. Where linking is
unsupported, check the target under the directory lock and rename. Exclusive creation
followed by writing could expose a partial file. The fallback cannot exclude a
competing writer that ignores the lock.

---

<a id="01M8PR3HAN9WVR08MJDQ4G7E7C"></a>

### Restrict the write pause to debug builds

| Type | Decision |
| --- | --- |
| ID | ADR-DEBUG-PAUSE-POINT |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Justifies | [REQ-NO-GIT](issues.mara.md#01M764FJ3ZMN288AGT0HD4V1DW) |
| Enforcement | structural |

Only the program of `src/debug.blood` reads `ZBAN_TEST_PAUSE`. When it names a
directory, a write publishes a `paused` marker there and waits. The release program
in `src/main.blood` provides a `Pause` that does nothing, and `scripts/build-release.sh`
refuses a build that contains the name of the variable.

Pause after staging so tests can interrupt a real write.
Pause before locking for a move so a second writer can change the source.
Random timing makes those tests unreliable.

---

<a id="01M8PW1XJDJE7ZF7EF3VFN56R7"></a>

### Sync the directory after each rename, link or removal

| Type | Decision |
| --- | --- |
| ID | ADR-DIRECTORY-SYNC |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-PRESERVE-CONTENT](issues.mara.md#01M764FJ3Z0CDR7D6WGHMJYWXK) |

Sync changed directories after releasing the lock, destination first on a move.
Syncing only file contents can lose a rename on power failure. Holding the lock
through disk I/O would stall readers. Skip unsupported syncs and report other
failures as `io` with the applied change. A failed sync does not undo the write.
If a later rename and the sync both fail, report both failures together.
List the completed replacements and warn against repeating the command once.
Mark pending moves in that list. Use the destinations checked before writing
and exclude each move as soon as its rename succeeds. A directory sync can
fail before the first move or between moves. Reading the directories again
could fail for the same reason.

---

<a id="01MASY1QMJ2ZQ72ASB76VHNNKQ"></a>

### Ship Blood binaries for Linux and macOS

| Type | Decision |
| --- | --- |
| ID | ADR-BLOOD-BINARY |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Supersedes | [ADR-RUST-BINARY](#01M764FJ3ZRYT7TB8RKNHPFM8K) |
| Enforcement | structural |

Ship one MIT or Apache-2.0 Blood binary per target for Linux and macOS on x86_64 and aarch64. Defer Windows until file replacement and path handling have tests there. Pin the compiler to one exact release in `package.blood`, because Blood is pre-alpha and each release can break the code. Linux stays static with musl. Set `BLOOD_CPU` to `x86-64` and `generic` for the Linux builds, and to `x86-64` for Intel Macs: by default Blood compiles for newer processors, and the binary crashes on older ones, such as the Raspberry Pi 4.

macOS needs version 14.4 or later, although zban has not run on a Mac that old, because Blood's runtime waits with `os_sync_wait_on_address`. Use Blood 0.0.24 or later: 0.0.23 cannot compile for Intel Macs.

Ship the notices of Blood's standard library and, on Linux, of musl.

Rejected: waiting for Blood 1.0, which has no date. Rejected: dropping Intel Macs, which 0.0.24 compiles for.

---

<a id="01MASY1QMJQZTWH1RM1D3E9H48"></a>

### Use only packages that come with Blood

| Type | Decision |
| --- | --- |
| ID | ADR-BLOOD-DEPENDENCIES |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Supersedes | [ADR-DEPENDENCIES](#01M779N7PPXZEFMF6M942DMS6H) |

Use `mcp` and `mcp.stdio` from the pinned Blood release for the protocol, `yaml` for issue headers, `md` for tasks and headings in bodies, and the standard library for JSON and random bytes. Write the issue graph and the configuration reader in zban. Record a decision before adding another package.

Accept the protocol behaviour of `mcp`, which differs from the Rust version: it answers the versions 2024-11-05 and 2025-03-26 with 2025-11-25, has no empty lists of resources and prompts, refuses `null` arguments and duplicate keys, answers malformed and over-long lines, and exits with 0 when a client never initializes. [mcp_session_tests.blood](../tests/mcp_session_tests.blood) pins these answers.

Read arguments and write help with `cli` from the standard library, declared on the requests that the MCP tools also use, so the two surfaces share one list of fields. It also answers `--help-all` and `--completions SHELL`. zban neither documents nor promises them (ADR-SMALL-SCOPE). `cli` lets an option take the next one as its value and reads `-C=DIR` as the directory `=DIR`. zban refuses both, because the first can lose a `--json` and the second can name another project. A directory whose name starts with `=` must be written as `./=DIR`. `cli` answers `--help` before zban checks the values, so help wins over a wrong value. Only free text may start with a hyphen. An option for free text therefore takes the next word whatever it is, and a usage error is text after `--body --json`, also under a command without `--body`. `--directory` may be given once.

Own the lower case for searches (REQ-LIST-FILTERS): `İ` becomes `i` with a dot above, which `std.text.lower` maps differently, and a final `ς` equals `σ`. Telling the two sigmas apart would miss a Greek word written in capitals.

Refuse a project whose path is not valid UTF-8 with a clear error, because Blood resolves only text paths.

Read the values of issue headers with `yaml`. zban itself only splits the header at the lines that start a top-level key, because it keeps the lines of unknown keys as written (REQ-PRESERVE-CONTENT) and `yaml` gives no positions. The keys that `yaml` finds must be the keys at these lines, in the same order, and nothing but blank lines and comments may come before the first one, so that no text of an unknown key can hide another key or be lost. A header with quoted or indented keys or in braces is therefore refused, and so is a carriage return within a line, which YAML takes for the end of the line. Anchors, aliases and tags are refused because unknown keys move to the end on a rewrite, and a byte order mark because `yaml` lets it pass. Before the Rust version left the repository, about 40,000 generated headers were compared with it: whatever zban read was the same issue. zban writes headers itself, in the form of the Rust version, and asks `yaml` whether a value may stay without quotes, except that it quotes every decimal, hexadecimal and octal integer, because `yaml` takes integers beyond 64 bits for text.

Read the tasks (REQ-CLOSE-CHECKLIST) and headings (REQ-HANDOFF) of a body with `md`, so that zban counts what GitHub shows. The body itself stays opaque text: `md` only gives positions, and zban never writes Markdown from its result.

Rejected: a scanner of our own for fences and list items, which 2.0.0-rc.1 had. It read lines instead of Markdown, so it had to count tasks in doubt, and it was about 110 lines longer.

Declare no C function. From 0.0.24 the standard library tells `EPERM` from `EACCES` for a refused hard link, which ADR-CREATE-WITHOUT-HARD-LINKS needs. Two removals go through `std.os` instead of `std.sys`: `Fs.remove` deletes files and empty directories alike, so it could take what another program has just put in the place of a file. `package.blood` therefore permits C calls, with an empty list of own symbols, and only `main` provides them.

Rejected: a strict parser of our own for a part of YAML, which 2.0.0-rc.1 had. It refused multi-line values that 1.0.0 read and was about 140 lines longer. Rejected: the port of `saphyr-parser` from the trial, about 2,000 lines for cases that no issue file contains. Rejected: calling the Rust parser through FFI, which keeps two toolchains.

---

<a id="01MASY1QMJJM6RMMV1SRWCRPVN"></a>

### Decide changes in a pure core

| Type | Decision |
| --- | --- |
| ID | ADR-PURE-CORE |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Justifies | [REQ-SURFACE-PARITY](cli.mara.md#01M764FJ3ZGF33SBBZTSCZ1FTM) |
| Justifies | [REQ-AGENT-GUIDE](agents.mara.md#01M764FJ3Z4GXPTR8FHAF3XX7E) |
| Justifies | [REQ-MCP-STDIO](mcp.mara.md#01M764FJ3ZY1HWBNVEGEVYMDFR) |
| Supersedes | [ADR-CLI-AND-MCP](#01M764FJ3Z27M3C4E700KAKEE6) |
| Enforcement | behavioral |

Each operation loads the files, calls a pure function with the files, the request and the current time, and writes the changes that it returns. The command line and MCP adapters stay thin over the same operations. Independent implementations would drift on validation and errors.

Blood caches a test's result until code that it uses changes, but never for a test that reaches an atomic operation. That excludes the in-memory file system and every layer that owns text. So test rules on pure functions, pass time as an argument, and use the in-memory file system only to test files. The tests in `tests/` drive the real binary.

Write these outside tests in Blood too, so that the repository needs one toolchain. `tests/` is a package of its own: only it declares `.Process`, so the compiler still refuses zban every way to start a program that needs this capability (REQ-NO-GIT), and it cannot use zban's code. Its tests are never cached.

This gives up a judge that shares nothing with the program. A fault in Blood's compiler or standard library, such as in JSON, can now hide in both. To limit that, each test moved from Rust must catch the faults that its original catches, shown by breaking the program. The comparison with the last Rust version (ADR-REFERENCE-CHECK) stayed until all tests had moved.

The cached results belong to one directory. `scripts/blood` starts a new worktree from a copy of a warm store, so only tests whose code differs run again. A CI runner runs every test.

Rejected: testing every operation on the in-memory file system, because each run would repeat all of it. Rejected: outside tests in `src/` with `test_caps`, because `scripts/verify-guards.mjs` runs the tests of `src/` once for each guard, without a program to start.

---

<a id="01MAVT26XSKB106EVMQTNX9ENX"></a>

### Break each guard against lost writes to show that a test notices

| Type | Decision |
| --- | --- |
| ID | ADR-GUARD-CHECK |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-PRESERVE-CONTENT](issues.mara.md#01M764FJ3Z0CDR7D6WGHMJYWXK) |
| Justifies | [REQ-NO-LOST-UPDATES](issues.mara.md#01M76XFGSJMTW8EQ1TN4W3KV1F) |
| Supersedes | [ADR-REFERENCE-CHECK](#01MASY1QMJ7CJWFX9205C40HDX) |

`scripts/verify-guards.mjs` breaks each guard against lost or partial writes, one at a time in a scratch copy, and requires that a test in `src/` then fails. Run it after a change to `src/files.blood`, and add the broken form of a new guard. `guards.yml` also runs it after each merge that can change its result, because a change to a test can lose a guard too. It takes minutes, so no pull request waits for it.

The tests in `tests/` are not enough: a build that skips the check before a delete, ignores refused hard links or never syncs directories passes them. The tests in `src/` cover these, and a passing test alone does not show that it would notice a missing guard.

No earlier version judges the program any more. The tests define the behaviour, together with the recorded results of the Rust version in `src/testdata/`.

---

<a id="01MATDTCZ04WDHFSE8TPD2GXZV"></a>

### Refuse an archive that is a symbolic link

| Type | Decision |
| --- | --- |
| ID | ADR-REFUSE-LINKED-ARCHIVE |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-ONE-FILE](issues.mara.md#01M764FJ3ZF9DQZ05TX19YZKPY) |
| Enforcement | behavioral |

When `.zban/archive` is a symbolic link, every operation that reads issues fails with `io` and changes nothing. The same goes for an archive whose kind cannot be read. The link could lead to the archive of another project, for example in a repository that someone cloned, and `delete` and `check --fix` would then delete the files of that project.

A linked `.zban/` stays allowed, because it leads to one complete project, such as a backlog that several checkouts share.

Rejected: refusing only the operations that write, because `list` and `show` would then present the issues of another project as this one's.

---

<a id="01MAY0Q84T979W01NKZ49F115R"></a>

### Report a link that leads nowhere in the check

| Type | Decision |
| --- | --- |
| ID | ADR-REPORT-BROKEN-LINKS |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-CHECK](issues.mara.md#01M764FJ3ZBK44WBWNMZ4ZK98W) |
| Enforcement | behavioral |

An issue file can be a symbolic link to another one. When that file moves, for example because its issue closes, the link leads nowhere. `check` then reports `unparseable`, only for a name that is an issue ID, because editors such as Emacs create other links that lead nowhere on purpose. This needs no new command, option or code word.

After its repairs, `check --fix` runs a new check, because its own moves can break links.

Rejected: refusing the move, because `git mv`, a deletion or a merge breaks a link as well. Rejected: accepting it, because `No problems found.` would hide a lost issue. Rejected: rewriting the link, because an interruption between the move and the new link needs guards of its own. Rejected: a warning in `list`, because `check` is the place for the integrity of the project.

---

## Risks

---

<a id="01M764FJ3ZM69JRX3088WM98RP"></a>

### Parallel agents duplicate work

| Type | Risk |
| --- | --- |
| ID | RISK-DUPLICATE-WORK |
| Status | Accepted |
| Kind | operational |
| Threatens | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

Agents in separate checkouts can start the same issue before they share commits.
Coordinate assignments outside zban when duplicate work would be costly.

---

<a id="01M764FJ3Z4YEGWP7Z0Y8VZE9N"></a>

### Issues created independently share an ID

| Type | Risk |
| --- | --- |
| ID | RISK-ID-COLLISION |
| Status | Accepted |
| Kind | operational |
| Threatens | [REQ-MERGE-SAFE-IDS](issues.mara.md#01M764FJ3ZQ5N4A9NJC8NNK6SA) |

Independent branches can draw the same ID. Inspect add/add conflicts and run
`zban check` after merging. Resolve duplicates before editing links.

---

<a id="01M772MFTG88ME51FKVXTNF540"></a>

### Agents started above a project miss the guide

| Type | Risk |
| --- | --- |
| ID | RISK-SESSION-ABOVE-PROJECT |
| Status | Accepted |
| Kind | operational |
| Threatens | [REQ-AGENT-GUIDE](agents.mara.md#01M764FJ3Z4GXPTR8FHAF3XX7E) |

A session started above the project misses the full guide. Start inside the project
or run `zban prime -C DIR`.

---

<a id="01M764FJ3ZVFTZJKT1TXJQ3SM9"></a>

### Concurrent edits to one issue conflict on merge

| Type | Risk |
| --- | --- |
| ID | RISK-MERGE-CONFLICTS |
| Status | Accepted |
| Kind | operational |
| Threatens | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

Parallel edits to the same header or body can conflict. Resolve the file in Git and
run `zban check` before continuing.

---

<a id="01M764FJ3Z2R43ACV2SEMDKTXB"></a>

### zban grows beyond a small tool

| Type | Risk |
| --- | --- |
| ID | RISK-SCOPE-CREEP |
| Status | Accepted |
| Kind | operational |
| Threatens | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |

Each new workflow option adds rules for agents to learn. Require a demonstrated use
case and a scope decision before extending v1.

---

<a id="01MASY1QMJ71ZNB1YYFPT527A6"></a>

### Blood can change or stop under zban

| Type | Risk |
| --- | --- |
| ID | RISK-PRE-ALPHA-LANGUAGE |
| Status | Accepted |
| Kind | operational |
| Threatens | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Threatens | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |

Blood is pre-alpha. The port met a target that does not compile, valid code that the compiler refuses, and a check that accepts code which a build refuses. An upgrade can demand changes across the code. The released Rust version 1.0.0 stays usable as a fallback: both read and write the same issue files.

---

## Retired decisions

The first three gave way to Blood decisions when the Blood sources replaced the Rust ones. The last one ended with the comparison that it describes.

---

<a id="01M764FJ3ZRYT7TB8RKNHPFM8K"></a>

### Ship self-contained Rust binaries

| Type | Decision |
| --- | --- |
| ID | ADR-RUST-BINARY |
| Status | Retired |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Enforcement | structural |

Ship one MIT or Apache-2.0 Rust binary per target for Linux and macOS on x86_64 and
aarch64. Linux uses musl to avoid a host glibc dependency. Defer Windows until file
replacement and path handling have tests there. Pin the build toolchain separately
from the minimum Rust version.

Include crate and standard library notices in both archive formats, plus musl and
libunwind notices on Linux. Copy the pinned toolchain's `COPYRIGHT-library.html`
unchanged so each build ships the file supplied with its Rust version.

Rust 1.100.0 and 1.100.1 supply the same file. It omits `addr2line`, `adler2`,
`miniz_oxide` and `object` and lists `memchr` 2.8.0 where the standard library
uses 2.8.3. Recheck these entries when changing the pin. Remove this caveat
once the pinned file covers them.

---

<a id="01M779N7PPXZEFMF6M942DMS6H"></a>

### Build on established crates

| Type | Decision |
| --- | --- |
| ID | ADR-DEPENDENCIES |
| Status | Retired |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |

Use `clap` for arguments, `serde` and `serde_json` for JSON, `saphyr-parser` for YAML
events, `petgraph` for relations, and `getrandom` for IDs. Use `rmcp` and `tokio` for
MCP. Handwritten protocol parsers would need ongoing compatibility work. Keep
`tempfile` and `pulldown-cmark` test-only. Record a decision before adding a runtime
dependency.

---

<a id="01M764FJ3Z27M3C4E700KAKEE6"></a>

### Share issue operations between CLI and MCP

| Type | Decision |
| --- | --- |
| ID | ADR-CLI-AND-MCP |
| Status | Retired |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Justifies | [REQ-SURFACE-PARITY](cli.mara.md#01M764FJ3ZGF33SBBZTSCZ1FTM) |
| Justifies | [REQ-AGENT-GUIDE](agents.mara.md#01M764FJ3Z4GXPTR8FHAF3XX7E) |
| Justifies | [REQ-MCP-STDIO](mcp.mara.md#01M764FJ3ZY1HWBNVEGEVYMDFR) |
| Enforcement | behavioral |

Use one synchronous Rust core for issue operations. Thin CLI and MCP adapters
translate inputs and results. Independent implementations would drift on validation
and errors. Only the MCP server starts an async runtime.

---

<a id="01MASY1QMJ7CJWFX9205C40HDX"></a>

### Compare zban with the last Rust version until the first Blood release

| Type | Decision |
| --- | --- |
| ID | ADR-REFERENCE-CHECK |
| Status | Retired |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-PRESERVE-CONTENT](issues.mara.md#01M764FJ3Z0CDR7D6WGHMJYWXK) |
| Justifies | [REQ-JSON-OUTPUT](cli.mara.md#01M764FJ3ZR331SYJPBK6THY9V) |

`verify:cli` runs the same cases through this checkout's zban and a build of the last Rust commit, and compares output, exit status and files. `reference/accepted.json` lists every accepted difference with its exact output. Delete `reference/` once a release ships the Blood version, because that version then defines the behaviour. Keep `reference/guards.mjs`.

`tests/suite` alone is not enough: a build that skips the check before a delete, ignores refused hard links, never syncs directories and starts another program passes it. The tests in `src/` cover these.

`reference/guards.mjs` breaks each guard against lost or partial writes, one at a time in a scratch copy, and requires that a test then fails. Run it after a change to `src/files.blood`.

`reference/sessions.mjs` runs random sequences of commands, MCP calls and hand edits on both versions and compares the results after each one. It finds faults that need a history of changes, which the fixed cases do not build up.

Rejected: recorded snapshots, which could be refreshed from the version under test.
