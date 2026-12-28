---
title: scripts/version.mjs succeeds after updating one of two files
status: todo
type: bug
priority: low
created_at: 2026-12-28T08:11:29Z
---

Found by the slop audit of 2026-12-27. It affects maintainers only.

When the version line in `src/command.blood` no longer matches the pattern, `node scripts/version.mjs VERSION` updates `src/package.blood`, leaves the other file alone and exits 0. `ADR-NPM-DISTRIBUTION` asks to keep both the same.

## Done when

- [ ] The script checks both files before it writes either one, and fails when a pattern does not match.
- [ ] A normal version change works as before.
