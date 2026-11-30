---
title: Quote YAML 1.1 boolean words when writing headers
status: cancelled
type: bug
priority: low
discovered_from: zb-aapz52
created_at: 2026-11-12T12:56:21Z
closed_at: 2026-11-30T15:47:32Z
---

Found by the v0.1.0 review: a title such as `yes` is written plain, which is correct YAML 1.2 (`DES-ISSUE-FILE`), but YAML 1.1 readers such as PyYAML read it as a boolean. Quoting `yes`, `no`, `on`, `off` and their case variants would change the canonical form, so it needs a `DES-ISSUE-FILE` decision first.

## Reasons for Cancelling

The maintainer decided on 2026-11-30 not to do this. zban is the only parser of its issue files, and `DES-ISSUE-FILE` specifies YAML 1.2, in which these words are plain strings. A reader that applies YAML 1.1 rules to an issue file is not supported, so the canonical form stays as it is.
