---
title: Correct DES-AGENT-GUIDE on which commands the CLI guide lists
status: done
type: task
parent: zb-ybvth5
discovered_from: zb-banzx5
created_at: 2026-11-22T13:09:00Z
closed_at: 2026-11-30T17:09:30Z
---

`DES-AGENT-GUIDE` (`docs/agents.mara.md`, section 8 "Reference") says the command-line rendering of the guide "lists every command with its options". The guide deliberately leaves out the setup commands `init`, `prime`, `mcp` and `help` (`SETUP_COMMANDS` in `tests/prime.rs`, checked by `guide_lists_every_command_agents_use`).

Found while reviewing zb-banzx5. The gap predates that change.

## Tasks

- [x] Reword `DES-AGENT-GUIDE` (and `VER-AGENT-GUIDE` if it repeats the claim) so that the reference lists every command agents use, leaving out the setup commands
- [x] `mara schema validate` and `mara project validate` report `valid: true` with complete evaluation

## Summary of Changes

- `DES-AGENT-GUIDE` (`docs/agents.mara.md`, section 8): the command-line reference lists every command agents use, with its options, and leaves out the setup commands `init`, `prime` and `mcp` and the `help` that the argument parser adds. This matches `src/guide.md` and `SETUP_COMMANDS` in `tests/prime.rs`.
- `VER-AGENT-GUIDE` (`docs/verification.mara.md`) did not repeat the wrong claim, but did not state the check either; it now says the reference lists every command except `init`, `prime`, `mcp` and `help`, which is what `guide_lists_every_command_agents_use` checks.
- A text search of `docs/`, `README.md` and the user guide in `docs/agents.mara.md` found no other item repeating the claim. No code, test, snapshot or guide text changed.

Checks run: `pnpm mara project fix` (nothing to fix), `pnpm mara schema validate` and `pnpm mara project validate` (`valid: true`, 0 errors, 0 warnings, no `next_cursor`), `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass), `zban check`.

## Decisions made

- The design names the left-out commands explicitly (`init`, `prime`, `mcp`, `help`) with the reason (they set zban up or deliver the guide; `help` comes from the argument parser), rather than a general "setup commands", so the item and `SETUP_COMMANDS` can be compared directly.
- `VER-AGENT-GUIDE` gains the matching sentence, because an existing test already implements it under that item.
