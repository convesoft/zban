---
title: Adopt govern-verification and cover stale deletes
status: done
type: task
created_at: 2026-12-25T15:16:41Z
closed_at: 2026-12-25T15:17:12Z
---

Check that the tests behind zban's most consequential promise, not losing or corrupting issue files, fail when a guard is missing. Point AGENTS.md at the checks to use.

## Done when

- [x] The guards in `src/store.rs` listed in the summary were disabled in turn and the results recorded.
- [x] REQ-NO-LOST-UPDATES covers deletion, linked to the check in the code and to a test that fails without it.
- [x] AGENTS.md has a Verification section.

## Summary of Changes

Disabled 14 guards in `src/store.rs` one at a time in scratch copies and ran the full suite on each. The unmodified control passed 228 tests. Eleven faults failed tests: the refusal of a batch that names one file twice, the byte comparison before a replacement and before a move, both locks, the read-back before a write, the atomic rename, the directory sync, both name checks on creation and the check of a taken destination.

Three faults passed all tests. The byte comparison in `delete` now has a test, `a_stale_delete_keeps_the_changed_issue`, and the maintainer confirmed the promise, so REQ-NO-LOST-UPDATES covers deletion. The behaviour did not change. The test fails without the comparison and also when every deletion is refused. The other two, kept permissions and the content sync, are in zb-83qazn.

AGENTS.md has a Verification section. Reconsider these checks when a new operation writes or removes issue files, or when the lock changes.

cargo fmt, Clippy, 229 tests, zban check and Mara validation passed. Mara's comparison with the base lists no lost test or link.

Ruled out: a driver skill, because the tests already run the real binary and MCP server; and a formal model of the lock, because the tests stop real processes at the pause points and one short directory lock covers each comparison and change.
