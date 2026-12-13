---
title: Say whether REQ-BODY-EDITS and REQ-NO-LOST-UPDATES should state the limits of a write that replaces several files
status: cancelled
type: task
tags:
  - maintainer
  - question
discovered_from: zb-28k32g
created_at: 2026-12-01T11:52:48Z
closed_at: 2026-12-13T17:01:31Z
---

A question for the maintainer, raised by the review of zb-28k32g (pull request #82). The orchestrator went ahead with its recommendation, provisionally.

`REQ-BODY-EDITS` says the body edits and metadata changes of one request are applied all or nothing, and `REQ-NO-LOST-UPDATES` says zban does not replace a file that changed since it was read. Since zb-28k32g, an update that replaces several issue files compares all of them under one lock before the first rename, so a changed file leaves every file untouched. The reviewer pointed out that both requirements are still not strictly true as worded in three cases, which `DES-SHARED-CORE` and `ADR-WRITE-LOCK` now state:

- a later rename fails after an earlier one succeeded (a directory that cannot be written, or a temporary file removed meanwhile, which `zban check --fix` can do), and the update fails with `io` naming the files already replaced;
- the process is killed between two renames;
- a writer that takes no lock (an editor, Git, a branch switch) changes a file between its comparison and its rename, and that change is lost. This was already so for one file.

Undoing the replacements, a journal, a second existence check before each rename and taking the lock in `check --fix` are recorded as rejected in `ADR-WRITE-LOCK`.

## Options

1. Recommended by the orchestrator, and what pull request #82 does: leave both requirements as worded. They state what zban guarantees for a request it validates and for zban processes that share the lock, and the design and the decision state the limits.
2. Add one sentence to each requirement that names the limits and points to `ADR-WRITE-LOCK`.
3. Close a limit in code, for example by taking the exclusive lock in `check --fix` or by a journal, with a new issue for it.

## Tasks

- [ ] The maintainer has chosen an option, and the answer is recorded here and, for option 2, in the two requirements

## Reasons for Cancelling

The maintainer will review the multi-file write limits in zb-w9383v. The choice remains open.
