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

<a id="01M764FJ3Z27M3C4E700KAKEE6"></a>

### Share issue operations between CLI and MCP

| Type | Decision |
| --- | --- |
| ID | ADR-CLI-AND-MCP |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Justifies | [REQ-SURFACE-PARITY](cli.mara.md#01M764FJ3ZGF33SBBZTSCZ1FTM) |
| Justifies | [REQ-AGENT-GUIDE](agents.mara.md#01M764FJ3Z4GXPTR8FHAF3XX7E) |
| Justifies | [REQ-MCP-STDIO](mcp.mara.md#01M764FJ3ZY1HWBNVEGEVYMDFR) |
| Enforcement | behavioral |

Use one synchronous Rust core for issue operations. Thin CLI and MCP adapters
translate inputs and results. Independent implementations would drift on validation
and errors. Only the MCP server starts an async runtime.

---

<a id="01M764FJ3ZRYT7TB8RKNHPFM8K"></a>

### Ship self-contained Rust binaries

| Type | Decision |
| --- | --- |
| ID | ADR-RUST-BINARY |
| Status | Accepted |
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

<a id="01M81JCJFBWY36PNAJD0Y3B125"></a>

### Ship platform binaries and versioned docs on npm

| Type | Decision |
| --- | --- |
| ID | ADR-NPM-DISTRIBUTION |
| Status | Accepted |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Enforcement | structural |

Ship a dispatcher with versioned docs and exact optional dependencies on four
platform packages. A download hook would fail with install scripts disabled. Keep
`Cargo.toml` authoritative for Nx releases so a tagged checkout reports the same
version. Publish platform packages first with trusted publishing. Do not store a
registry token.

On pull requests and pushes to `main`, pack the dispatcher and check that it
includes the CLI launcher, licenses, README and every file in `docs/`. Reserve
the four native builds and installation tests for the manually dispatched
release workflow. A dry run checks the release commit before publication.

---

<a id="01M779N7PPXZEFMF6M942DMS6H"></a>

### Build on established crates

| Type | Decision |
| --- | --- |
| ID | ADR-DEPENDENCIES |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |

Use `clap` for arguments, `serde` and `serde_json` for JSON, `saphyr-parser` for YAML
events, `petgraph` for relations, and `getrandom` for IDs. Use `rmcp` and `tokio` for
MCP. Handwritten protocol parsers would need ongoing compatibility work. Keep
`tempfile` and `pulldown-cmark` test-only. Record a decision before adding a runtime
dependency.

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
because a wrong answer can be fast. Rust benchmark libraries such as Criterion time
functions inside one Rust process and cannot run a port. Report times without a limit,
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

The debug `zban` binary opts in at startup when `ZBAN_TEST_PAUSE` names a
directory. Only then may a write publish a `paused` marker there. The library
ignores inherited settings so direct calls cannot fail or hang because a test
exported the variable. Release binaries must contain no test hook.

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
