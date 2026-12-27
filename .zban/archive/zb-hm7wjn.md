---
title: Make list --search faster
status: done
type: task
created_at: 2026-12-27T17:34:59Z
closed_at: 2026-12-27T17:53:56Z
---

`list --search` puts every body into lower case, one character at a time. On 10,000 issues that is about a third of the time (REQ-LIST-FILTERS).

## Tasks

- [x] Measure the released program and name the limiter
- [x] Give `lower_case` a faster path for ASCII and keep every result byte-identical
- [x] Compare the old and the new form over all characters, random mixed text and whole JSON output

## Done when

- [x] `list --search` is at least 1.2 times as fast on 1,000 and 10,000 issues
- [x] Mixed text and `list` without a search are not slower
- [x] `dev checks` passes

## Summary of Changes

`lower_case` returns an ASCII text through `std.text.ascii_lower_str`. Any other text goes through one byte loop into a `std.text.Builder` with its room reserved. Only characters beyond ASCII are decoded. No package, cache or option was added.

`list --all --search needle --json`, median of 11 alternating runs a side, release musl build, i5-7300HQ, warm file cache:

| Project | Before | After | Factor |
| --- | --- | --- | --- |
| 100 issues | 4.7 ms | 3.2 ms | 1.48 |
| 1,000 issues | 35.9 ms | 20.8 ms | 1.73 |
| 10,000 issues | 348.4 ms | 197.5 ms | 1.76 |
| 1,000 issues, one dash in each body | 36.1 ms | 26.8 ms | 1.35 |
| 100 ASCII bodies of 100 KB | 136.8 ms | 45.4 ms | 3.01 |
| 100 Cyrillic bodies of 100 KB | 299.3 ms | 157.6 ms | 1.90 |
| 100 bodies of 100 KB, ASCII and other characters in turn | 216.2 ms | 158.0 ms | 1.37 |
| 10,000 issues without a search | 309.6 ms | 309.6 ms | 1.00 |

With the CPU limited to 25%, 10,000 issues take 803 ms instead of 1,400 ms (10 runs a side). Before, `lower_case` and the calls in it took about 41% of the samples. Now reading and parsing the files is the limit.

Checked: `dev checks`. The old and the new form agree on every Unicode scalar value and on 3,000 random mixed texts, which the new tests keep. The old and the new program gave the same output for 238 searches on seven projects.

Rejected:

- Only a `Builder` in the old loop: 1.18 times as fast on 10,000 issues, below the goal.
- The byte loop without the path for ASCII texts: 1.39 on 10,000 issues.
- The path for ASCII texts with the old loop for the rest: 1.12 with one dash in each body, and 25 of the 155 issues here hold such a character.
- Copying whole runs of ASCII: 1.62 with one dash in each body, but 0.85 on ASCII and other characters in turn.
- Changing the counting loops of `body_excerpt`: they do not show in the profile.
