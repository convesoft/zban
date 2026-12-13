---
title: Treat only a level 2 Handoff heading as the handoff section
status: in-progress
type: bug
priority: high
created_at: 2026-12-01T12:03:37Z
---

Found by the architecture audit after milestone zb-ybvth5, at 54b2b94. A bug that ordinary use reaches: an issue body with a top-level `# Handoff` heading.

`handoff::sections` (`src/handoff.rs`, about lines 115–143) lets a level 1 or level 2 heading end a section, and then opens a handoff section for any such heading whose text names a handoff, without looking at the level. `REQ-HANDOFF` defines the section as a level 2 heading only. So a body with `# Handoff` is reported as a handoff by `show` and `list`, is replaced by `update --handoff` and removed by `update --no-handoff`, and makes a real `## Handoff` in the same body fail with `invalid_handoff`. The function also parses each heading line twice.

## Tasks

- [ ] Parse each heading once; close an open section at level 1 or 2, and open a handoff section only at level 2
- [ ] Cover `# Handoff` alone and next to `## Handoff`, through the real binary and check that updating or clearing the note preserves the top-level section

## Done when

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `pnpm mara schema validate` and `pnpm mara project validate` report 0 errors
- [ ] `zban check` reports no errors
