# Port to Blood

Draft decisions of the trial port. They take effect only if the user accepts them, and then replace the Rust decisions they name. `.audit/blood-port.tsv` holds the evidence.

---

<a id="01MASY1QMJ2ZQ72ASB76VHNNKQ"></a>

## Ship Blood binaries for Linux and macOS

| Type | Decision |
| --- | --- |
| ID | ADR-BLOOD-BINARY |
| Status | Draft |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Supersedes | [ADR-RUST-BINARY](decisions.mara.md#01M764FJ3ZRYT7TB8RKNHPFM8K) |

Ship one MIT or Apache-2.0 Blood binary per target for the four targets of ADR-RUST-BINARY. Pin the compiler to one exact release in `package.blood`, because Blood is pre-alpha and each release can break the code. Linux stays static with musl. Set `BLOOD_CPU` to `x86-64` and `generic` for the Linux builds, and to `x86-64` for Intel Macs: by default Blood compiles for newer processors, and the binary crashes on older ones that the Rust version supports, such as the Raspberry Pi 4.

macOS needs version 14.4 or later, although the port has not run on a Mac that old, because Blood's runtime waits with `os_sync_wait_on_address`. Use Blood 0.0.24 or later: 0.0.23 cannot compile for Intel Macs.

Ship the notices of Blood's standard library and of musl.

Rejected: waiting for Blood 1.0, which has no date. Rejected: dropping Intel Macs, which 0.0.24 compiles for.

---

<a id="01MASY1QMJQZTWH1RM1D3E9H48"></a>

## Use only Blood's standard library and MCP packages

| Type | Decision |
| --- | --- |
| ID | ADR-BLOOD-DEPENDENCIES |
| Status | Draft |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Supersedes | [ADR-DEPENDENCIES](decisions.mara.md#01M779N7PPXZEFMF6M942DMS6H) |

Use `mcp` and `mcp.stdio` from the pinned Blood release for the protocol, and the standard library for JSON and random bytes. Write the argument parser, the issue graph and the configuration reader in zban.

Accept the protocol behaviour of `mcp`, which differs from the Rust version: it answers the versions 2024-11-05 and 2025-03-26 with 2025-11-25, has no empty lists of resources and prompts, refuses `null` arguments and duplicate keys, answers malformed and over-long lines, and exits with 0 when a client never initializes. [accepted.json](../reference/accepted.json) lists each accepted difference with its exact output for `verify:cli`, and nothing in it may still say `Not ported yet.` when the port is released.

Own the lower case for searches (REQ-LIST-FILTERS): `İ` becomes `i` with a dot above, which `std.text.lower` maps differently, and a final `ς` equals `σ`. The Rust version tells the two sigmas apart, so a search there can miss a Greek word written in capitals.

Refuse a project whose path is not valid UTF-8 with a clear error, because Blood resolves only text paths. The Rust version accepts one.

Read issue headers with a strict parser of about 200 lines in zban, and define the header as this subset of YAML: `key: value` lines, and lists as equally indented `- item` lines or `[a, b]`. Below an unknown key, blank lines, comments, indented lines, `- item` lines and lines that start with `]` or `}` are kept as text and not checked (REQ-PRESERVE-CONTENT). A carriage return without a line feed is refused everywhere, because YAML ends a line there. Anything else is refused with its line number. All 777 different headers of the existing projects read the same, so no issue file has to change. `reference/headers.mjs` compares about 40,000 generated headers with the Rust version: whatever the port reads must be the same issue.

Declare no C function. From 0.0.24 the standard library tells `EPERM` from `EACCES` for a refused hard link, which ADR-CREATE-WITHOUT-HARD-LINKS needs. Two removals go through `std.os` instead of `std.sys`: `Fs.remove` deletes files and empty directories alike, so it could take what another program has just put in the place of a file. `package.blood` therefore permits C calls, with an empty list of own symbols, and only `main` provides them.

Rejected: the `yaml` package. It also reads all existing headers, but gives no positions, so zban would still have to split the lines of unknown keys, and it accepts far more than a header needs. Rejected: the port of `saphyr-parser` from the trial, about 2,000 lines for cases that no issue file contains. Rejected: calling the Rust parser through FFI, which keeps two toolchains.

---

<a id="01MASY1QMJJM6RMMV1SRWCRPVN"></a>

## Decide changes in a pure core

| Type | Decision |
| --- | --- |
| ID | ADR-PURE-CORE |
| Status | Draft |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Justifies | [REQ-SURFACE-PARITY](cli.mara.md#01M764FJ3ZGF33SBBZTSCZ1FTM) |
| Supersedes | [ADR-CLI-AND-MCP](decisions.mara.md#01M764FJ3Z27M3C4E700KAKEE6) |

Each operation loads the files, calls a pure function with the files, the request and the current time, and writes the changes that it returns. The command line and MCP adapters stay thin over the same operations.

Blood caches a test's result until code that it uses changes, but never for a test that reaches an atomic operation. That excludes the in-memory file system and every layer that owns text. So test rules on pure functions, pass time as an argument, and use the in-memory file system only to test files. A small suite drives the real binary.

The cached results belong to one directory. A new worktree or CI runner runs every test once.

Rejected: testing every operation on the in-memory file system, because each run would repeat all of it.

---

<a id="01MASY1QMJ7CJWFX9205C40HDX"></a>

## Compare the port with the pinned Rust version

| Type | Decision |
| --- | --- |
| ID | ADR-REFERENCE-CHECK |
| Status | Draft |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-PRESERVE-CONTENT](issues.mara.md#01M764FJ3Z0CDR7D6WGHMJYWXK) |
| Justifies | [REQ-JSON-OUTPUT](cli.mara.md#01M764FJ3ZR331SYJPBK6THY9V) |

`verify:cli` runs the same cases through the port and a build of the last Rust commit, and compares output, exit status and files. The Rust version stays the released `zban` until the port passes this check and the executable tests on every target, and until each test in `.audit/rust-only-tests.md` has a counterpart in Blood or a recorded reason to drop it. The first two alone are not enough: a Rust build that skips the check before a delete, ignores refused hard links, never syncs directories and starts another program passes both. Delete the check once the port is released, because the port then defines the behaviour.

Rejected: recorded snapshots, which could be refreshed from the port. Rejected: the Rust suite alone, because half of it runs only Rust code.

`reference/guards.mjs` breaks each guard of the port against lost or partial writes, one at a time in a scratch copy, and requires that a test of the port then fails. Run it after a change to `port/files.blood`.

`reference/sessions.mjs` runs random sequences of commands, MCP calls and hand edits on both versions and compares the results after each one. It finds faults that need a history of changes, which the fixed cases do not build up.

---

<a id="01MATDTCZ04WDHFSE8TPD2GXZV"></a>

## Refuse an archive that is a symbolic link

| Type | Decision |
| --- | --- |
| ID | ADR-REFUSE-LINKED-ARCHIVE |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-ONE-FILE](issues.mara.md#01M764FJ3ZF9DQZ05TX19YZKPY) |

When `.zban/archive` is a symbolic link, every operation that reads issues fails with `io` and changes nothing. The same goes for an archive whose kind cannot be read. The link could lead to the archive of another project, for example in a repository that someone cloned, and `delete` and `check --fix` would then delete the files of that project. The Rust version follows the link.

A linked `.zban/` stays allowed, because it leads to one complete project, such as a backlog that several checkouts share.

Rejected: refusing only the operations that write, because `list` and `show` would then present the issues of another project as this one's.

---

<a id="01MASY1QMJ71ZNB1YYFPT527A6"></a>

## Blood can change or stop under zban

| Type | Risk |
| --- | --- |
| ID | RISK-PRE-ALPHA-LANGUAGE |
| Status | Draft |
| Kind | operational |
| Threatens | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Threatens | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |

Blood is pre-alpha. The trial met a target that does not compile, valid code that the compiler refuses, and a check that accepts code which a build refuses. An upgrade can demand changes across the code. Keep the Rust version releasable until the port has shipped on all targets.
