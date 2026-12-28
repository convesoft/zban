---
title: Port the rest of zban to Blood
status: in-progress
type: epic
discovered_from: zb-cz3s5t
created_at: 2026-12-26T20:34:09Z
---

## Goal

Replace the Rust `zban` with a Blood binary that behaves the same, on the four current release targets. The trial `zb-cz3s5t` ported `update`, one MCP tool and their base: about 5,300 lines of Blood in `port/` without tests. The user accepted the plan on 2026-12-26.

## Rules for every step

- The installed Rust `zban` stays in use until the last step.
- `pnpm run verify:cli` runs from the start for each command that a step ports, on the native binary and on the static Linux binary.
- Each step also ports the matching tests of the list of Rust-only tests (removed when the port was finished, see `git show aa025ba:.audit/rust-only-tests.md`) or records why one is not needed. `verify:cli` and the executable tests alone let a broken version pass.
- Another agent reviews each step. The port of `src/store.rs` gets the stricter review.

## Steps, in order

The trial kept the port in `port/`. zb-ebkff4 moved it: `port/blood` is `scripts/blood`, `port/release.sh` is `scripts/build-release.sh`, and `targets.yml` replaced `blood-trial.yml`.

- [x] **Decisions.** Accept or change the drafts. List each accepted difference in `verify:cli`, so that a new difference fails and an accepted one does not. Compare the saved times with the reported ones, because `verify:cli` accepts any time during its run.
- [x] **Blood version.** 0.0.24 is the newest release on 2026-12-27. The trial runs on 0.0.24, without the direct C call and the workaround for Intel Macs. Move to the newest release if there is one, and run the macOS checks again.
- [x] **Parallel worktrees.** `port/blood` starts each new worktree from a copy of a warm Blood store, so that its first test run takes about 2 s instead of 14 s. At most 3 agents on the 8 GB laptop.
- [x] **Loading.** The strict header format, which the user accepted, with all problems of a file with their codes and warnings, and a project whose configuration is damaged.
- [x] **Reading commands.** `list`, `show`, `check`, `prime` and `--help`.
- [x] **Writing commands.** `init`, `create`, `delete` and `check --fix`. Test the system errors that `verify:cli` cannot cause, and use the text of the system for errors that Blood does not know, such as a full quota.
- [x] **MCP.** The five other tools.
- [x] **Safety check.** `reference/guards.mjs` breaks each guard, 47 by now, one at a time, and a test fails for each. Break the Blood version on purpose, once per guard against lost or partial writes, and confirm that a test fails each time. Confirm that release binaries have no test pause and start no program.
- [x] **Bugs of the Rust version.** Fix them in the port, not in Rust, as the user decided. List each difference in `verify:cli`, so that it is not taken for a mistake. The first is zb-gjm8z6, which is fixed; no case of `verify:cli` reaches it. The second is the search for Greek words in capitals, recorded in `ADR-BLOOD-DEPENDENCIES`.
- [x] **Releases.** `port/release.sh` builds each target, and `blood-trial.yml` runs all cases on it. Describe the strict header format in the user guide. Build Linux for `x86-64` and `generic` processors and keep the ARM sysroot reproducible. Add the licence notices. Run all cases on each target.
- [x] **Trial use.** Use the port on disposable copies next to the Rust version.
- [ ] **Publishing.** zb-ebkff4 replaces the Rust program on `main` and retires its decisions. Publish the Blood version once the user agrees, and keep the last Rust release available.

## Stop conditions

- A Blood release removes something that the port needs, and the pinned release has a defect without a workaround.
- A guard against lost or partial writes cannot be tested in Blood.

## Speed

Static Linux release at 623bb28 against Rust, `pnpm run benchmark:cli`, 10,000 issues, median.

| Command | Rust | Port |
| --- | --- | --- |
| `list` | 261 ms | 197 ms |
| `list --all --search` | 280 ms | 354 ms |
| `show` | 251 ms | 197 ms |
| `check` | 253 ms | 189 ms |
| `update --append` | 266 ms | 192 ms |

Against the published Rust 1.0.0, the migrated program at 666a5fa takes 191 instead of 347 ms for `list`, 335 instead of 371 for the search, 180 instead of 329 for `show`, 189 instead of 344 for `check` and 173 instead of 337 for `update`. The Rust column above is a build of the last Rust source, which is newer than 1.0.0.

Memory is about equal, 51 to 56 MB. The program has 1.3 MB instead of 5.8 MB.

## Trial use on 2026-12-27

Copies of the seven projects with a `.zban/` on this machine, 1,245 issues in all. The installed Rust version and the port ran the same 3,170 commands: every issue shown, lists, searches and checks, and for up to 60 issues of each project appending, editing, closing, reopening, cancelling and deleting. Output, exit status and files were the same after normalising new IDs and times. The MCP servers gave the same answers on a copy of one project. The originals did not change through the trial.

Three differences in a first run came from issues created in the same second, which both versions list by their random ID.

The user accepted the decisions, which are now in `docs/decisions.mara.md`. Saved and reported times were equal in 3,900 comparisons.
