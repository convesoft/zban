---
title: scripts/version.mjs succeeds after updating one of two files
status: done
type: bug
priority: low
created_at: 2026-12-28T08:11:29Z
closed_at: 2026-12-28T09:26:11Z
---

Found by the slop audit of 2026-12-27. It affects maintainers only.

When the version line in `src/command.blood` no longer matches the pattern, `node scripts/version.mjs VERSION` updates `src/package.blood`, leaves the other file alone and exits 0. `ADR-NPM-DISTRIBUTION` asks to keep both the same.

## Done when

- [x] The script checks both files before it writes either one, and fails when a pattern does not match.
- [x] A normal version change works as before.

## Summary of Changes

`node scripts/version.mjs VERSION` now reads and checks both files before it writes either one. If a pattern does not match, it exits 1, names the file and changes nothing.

Checks:

- Ran the old and the new script on scratch copies of both files. With the pattern broken in either file, the old script exited 0 and changed the other file. The new one exits 1, names the broken file and leaves both byte-identical.
- An invalid version still exits 1 and changes nothing.
- A normal change, the current version again, two different versions and an empty version give the same files as with the old script.
- `dev checks` passed. `release.yml` has not run.

Ruled out:

- Calling `readVersion` before the write. It also fails when the two files hold different versions, which the script must be able to repair.
- Comparing the text before and after the replacement. It would refuse the current version, which changes nothing.
- An automated test. No existing test covers the scripts, and this one does not justify new test infrastructure.
