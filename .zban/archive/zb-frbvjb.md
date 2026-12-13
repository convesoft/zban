---
title: Say whether REQ-NO-GIT needs a clause for the pause file that debug builds write
status: cancelled
type: task
tags:
  - maintainer
  - question
discovered_from: zb-kjnq43
created_at: 2026-11-30T17:32:40Z
closed_at: 2026-12-13T17:01:31Z
---

A question for the maintainer, raised by the worker of zb-kjnq43 (pull request #73). The orchestrator went ahead with its recommendation, provisionally.

`REQ-NO-GIT` says zban writes only inside `.zban/`. With zb-kjnq43, a debug build whose environment sets `ZBAN_TEST_PAUSE` to a directory writes a file `paused` in that directory and waits until it is removed. A release build does not read the variable and does not contain its name; the Release workflow is to check that. The new `ADR-DEBUG-PAUSE-POINT` says that the shipped binaries are release builds and never write the file.

## Options

1. Recommended by the orchestrator, and what pull request #73 does: leave `REQ-NO-GIT` as it is. It binds the binaries that zban ships, and `ADR-DEBUG-PAUSE-POINT` records the exception for debug builds under test.
2. Recommended by the worker: add a short clause to `REQ-NO-GIT` that names the exception.
3. Reject the pause points: cancel zb-kjnq43, as the review issue zb-w9383v describes.

## Tasks

- [ ] The maintainer has chosen an option, and the answer is recorded here and, for option 2, in `REQ-NO-GIT`

## Reasons for Cancelling

The maintainer will review the debug pause exception in zb-w9383v alongside the revised project-data wording. The choice remains open.
