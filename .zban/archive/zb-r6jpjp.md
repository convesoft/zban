---
title: Simplify the file and header code
status: done
type: task
created_at: 2026-12-28T08:15:11Z
closed_at: 2026-12-28T08:57:05Z
---

The slop audit of 2026-12-27 found helpers in `src/files.blood`, `src/header.blood` and `src/config.blood` that repeat the standard library or another function, tests that others cover, and two stale comments. Remove or correct them without a change in behaviour (`REQ-PRESERVE-CONTENT`, `REQ-NO-LOST-UPDATES`, `REQ-MERGE-SAFE-IDS`).

## Done when

- [x] `dev checks` passes
- [x] `dev verify guards` catches all 47 guards
- [x] No `@mara` marker is gone

## Summary of Changes

`src/header.blood` and `src/config.blood` use the standard library for hexadecimal text, digits and searches in a set of characters. Both prefix checks are now `is_prefix`, which implements `REQ-MERGE-SAFE-IDS`, and the guard in `scripts/verify-guards.mjs` names it. One test and two assertions that other tests cover are gone. The comments on `RawFile` and on the duration of the guards are correct again. Behaviour is unchanged.

`dev verify guards` caught all 47 guards, in three calls at once. The checks of `dev checks` passed: 170 tests in `src/`, 127 in `tests/`, 33 contracts judged. In the first run the build of `verify contracts` was superseded by that of `test`, which ran at the same time. `dev verify contracts` passed when run again alone.

After the merge with `main`, `is_regular_file` in `src/files.blood` stays, because the fix of zb-fj08jf needs it. `dev checks` passed again on the result, and `dev verify guards` caught the guard of the prefix. The other guards ran before the merge.

The comment on the duration of the guards is that of #184 on `main`, which corrected it first.
