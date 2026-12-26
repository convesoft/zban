---
title: Port the rest of zban to Blood
status: draft
type: epic
discovered_from: zb-cz3s5t
created_at: 2026-12-26T20:34:09Z
---

## Goal

Replace the Rust `zban` with a Blood binary that behaves the same, on the four current release targets. The trial `zb-cz3s5t` ported `update`, one MCP tool and their base: about 5,300 lines of Blood in `port/` without tests. This epic stays a draft until the user accepts the plan and the draft decisions in `docs/blood-port.mara.md`.

## Rules for every step

- The installed Rust `zban` stays in use until the last step.
- `pnpm run verify:cli` runs from the start for each command that a step ports, on the native binary and on the static Linux binary.
- Each step also ports the matching tests of `.audit/rust-only-tests.md` or records why one is not needed. `verify:cli` and the executable tests alone let a broken version pass.
- Another agent reviews each step. The port of `src/store.rs` gets the stricter review.

## Steps, in order

- [ ] **Decisions.** Accept or change the drafts. List each accepted difference in `verify:cli`, so that a new difference fails and an accepted one does not. Compare the saved times with the reported ones, because `verify:cli` accepts any time during its run.
- [ ] **Blood version.** The trial runs on 0.0.24, without the direct C call and the workaround for Intel Macs. Move to the newest release if there is one, and run the macOS checks again.
- [ ] **Parallel worktrees.** Proposed: let each new worktree start from a copy of a warm Blood store, chosen with `BLOOD_DB`. The first test run then takes about 2 s instead of 14 s. Keep one store per worktree, and at most 3 agents on the 8 GB laptop.
- [ ] **Loading.** Use the strict header format, which the user accepted: replace `port/header.blood` with `port/strict.blood` and update the user guide. Keep the exact bytes of file names and of the `--directory` argument, all problems of a file with their codes and warnings, and find a project whose configuration is damaged. `check`, `list`, `show` and `init` need these, and later steps build on them.
- [ ] **Reading commands.** `list`, `show`, `check`, `prime` and `--help`. Own the lower case of `İ` and a final `Σ`, and compare it with Rust for every code point.
- [ ] **Writing commands.** `init`, `create`, `delete` and `check --fix`. Test the system errors that `verify:cli` cannot cause, and use the text of the system for errors that Blood does not know, such as a full quota.
- [ ] **MCP.** The five other tools.
- [ ] **Safety check.** Break the Blood version on purpose, once per guard against lost or partial writes, and confirm that a test fails each time. Confirm that release binaries have no test pause and start no program.
- [ ] **Bugs of the Rust version.** Fix them in the port, not in Rust, as the user decided. List each difference in `verify:cli`, so that it is not taken for a mistake. The first is zb-gjm8z6, which is fixed; no case of `verify:cli` reaches it.
- [ ] **Releases.** Build Linux for `x86-64` and `generic` processors and keep the ARM sysroot reproducible. Add the licence notices. Run all cases on each target.
- [ ] **Trial use.** Use the port on disposable copies next to the Rust version, then publish it. Keep the last Rust release available.

## Stop conditions

- A Blood release removes something that the port needs, and the pinned release has a defect without a workaround.
- A guard against lost or partial writes cannot be tested in Blood.
