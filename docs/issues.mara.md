# Issues

Each issue is one Markdown file with a YAML header.

## A quick look

```markdown
---
title: Parse issue files
status: in-progress
type: feature
priority: high
tags:
  - storage
parent: zb-9jra34
blocked_by:
  - zb-naex76
created_at: 2026-11-11T20:00:00Z
---

Load every issue in `.zban/` and `.zban/archive/`.

- [x] Read frontmatter
- [ ] Preserve unknown keys
```

The example comes from `.zban/zb-n938cw.md`. The filename supplies the ID.
`zban init` writes `format_version = 1` and `prefix = "zb"` to
`.zban/config.toml`. These are the only configuration keys. A custom prefix
starts with a lowercase ASCII letter and has up to eight lowercase ASCII
letters or digits. The six random characters after the hyphen use
`0123456789abcdefghjkmnpqrstvwxyz`.

## Editing the header

The header is YAML between `---` lines. zban writes these forms and reads others too,
such as a list `[cli, docs]` or a title over several lines (`>-`).

```yaml
title: Plain text
tags:
  - cli
  - docs
```

```yaml
title: "Quoted: with a colon, or [ at the start"
```

Quote a value that contains `: ` or ` #`, or starts with a character that has a
meaning in YAML, such as `[`, `&`, `@` or a quote. Start each key in the first column,
without quotes, and use it once. Do not use anchors, aliases or tags such as `!!str`.
`zban check` names the line of a header that it cannot read.

zban keeps the lines below a key that it does not know as they are and warns about the
key. It drops all other comments on rewrite. Leave one blank line before the Markdown
body. Use LF line endings and UTC timestamps with whole seconds as in the example.

Supply `title`, `status`, `type`, and `created_at`. Use a nonempty single-line
title. Include `closed_at` only on closed issues. The CLI defaults to `todo`,
`task`, and `normal`. Omit `priority` for `normal`. Write `tags`, `related`,
and `blocked_by` as lists of distinct values. A tag starts with a lowercase
ASCII letter and uses lowercase ASCII letters or digits in words separated
by single hyphens, such as `release-2`.

## Types, statuses and priorities

These sets are fixed for every project ([ADR-FIXED-VOCABULARY](decisions.mara.md#01M764FJ3ZYNNKFADFY3G06GRD)).

| Type | Use for |
| --- | --- |
| `epic` | A larger outcome that groups features, tasks and smaller epics, such as phases. Not worked on directly. |
| `feature` | A user-facing capability or enhancement |
| `bug` | Something that is broken |
| `task` | A concrete piece of work: a chore, or a step of a feature |

| Status | Meaning |
| --- | --- |
| `draft` | Captured but not refined, or parked on purpose. Neither it nor anything under it is offered as ready work. |
| `todo` | Refined and waiting to be started |
| `in-progress` | Being worked on |
| `done` | Finished. Moved to the archive. |
| `cancelled` | Will not be done (duplicate, obsolete, rejected). Moved to the archive. |

Priorities, highest first: `critical`, `high`, `normal` (the default), `low`, `deferred`.

## Relations

- `parent`: the issue this one belongs to, usually an epic or a feature. zban
  does not restrict which types can be parents.
- `blocked_by`: issues that must be closed before this one can start.
- `related`: informational links with no effect on readiness.
- `discovered_from`: the issue that was being worked on when this one was found.

Store each relation on one issue. `show` reports the reverse links as
`children`, `blocks`, `related_from`, and `discovered`. Removing a `related`
link changes whichever file holds it.

zban refuses relations that could never resolve: a loop through `parent` and
`blocked_by`, such as an epic blocked by its own child, and an issue blocked by
one of its own ancestors.

## Ready work

`zban list --ready` shows `todo` issues that can start now: their blockers are
closed and nothing above them in the parent chain is closed, blocked or a
`draft`. An unknown blocker counts as open. An unknown parent ends the
ancestor search. Keep planned epics, backlog and work only a human can do as `draft`,
and move them out of `draft` when work can start. A parent's status
`in-progress` does not by itself hold its children back. Epics are never ready,
because their children carry the work. Every listing uses the same order:
priority, then age, then ID.

Because readiness follows the whole parent chain, nested epics can split larger
work into phases. A `blocked_by` between sibling epics puts the phases in order:

```text
zb-9jra34  epic  Deliver zban v1
├─ zb-h4p1q7  epic  Phase 1: core
│   └─ tasks, ready now
└─ zb-m2x8r5  epic  Phase 2: integrations   (blocked_by: zb-h4p1q7)
    └─ tasks, ready once Phase 1 is closed
```

Phase 1 can close only after all its children have closed, so Phase 2's work
appears in the ready list exactly when Phase 1 is finished.

## Closing and the archive

Setting `done` or `cancelled` moves the file to `.zban/archive/` and records
`closed_at`. Reopening moves it back. Archived issues still show up in `show`,
in searches, in relations and in `list --all`. zban refuses a project
whose `archive/` is a symbolic link, because the link could lead to another project.

zban refuses to close unfinished work unless you force it:

- `done` while the body still has unchecked `- [ ]` items;
- `done` or `cancelled` while the issue has open children.

`zban create -s done` also refuses a body with unchecked items, and `create`
has no `--force`: create the issue open, then close it with
`zban update ID -s done --force`.

zban never closes children for you. Close or cancel each child with its own
summary or reason first. A forced close leaves the children open, and
`zban check` warns about them.

By convention, a finished issue gets a `## Summary of Changes` section and a
cancelled one gets `## Reasons for Cancelling`. An unfinished issue can carry a
[handoff note](agents.mara.md#handoffs) for the next session.

A task is a list item that starts with `[ ]`, `[x]`, or `[X]`, a space and some text,
such as `- [ ] Read` or `1. [ ] Read`. zban counts what GitHub shows as a task, so
examples in code blocks and comments do not count. In a list item, indent the whole
code block, both fences included, like the text of the item. Otherwise the block ends
early, and what follows may count or be hidden. A single update can check the final
task, append a summary, and close the issue.

## Simultaneous changes

On `conflict`, show the issue again before retrying. zban checks for changed
bytes before replacing, moving or deleting files. Where supported, a short
directory lock lets readers share a snapshot and serializes competing zban writes.
Editors and Git can change files without taking that lock. On file systems without
hard links, a competing program can create a file after zban checks
that the name is free.

An update can stop between file replacements or after saving a status change
but before moving the file. If the error lists changes already applied, do
not repeat the command. Inspect the files and apply only the missing edits.
Run `zban check` to find misplaced files and `zban check --fix` to move them.
A directory sync failure leaves completed moves in place. The error marks
each saved file that still needs to move with `(move pending)`.

## Broken files

Fix unreadable files by hand. `list` and `show` warn about skipped files.
If you request a damaged issue by ID, the command fails.
`zban check` prints `No problems found.` on a clean project.

| Severity | Finding codes |
| --- | --- |
| Warning | `unknown_key`, `related_both_sides`, `open_under_closed`, `temporary_file` |
| Error | `invalid_config`, `invalid_filename`, `unparseable`, `missing_field`, `invalid_value`, `duplicate_id`, `invalid_reference`, `cycle`, `misplaced` |

Fix `invalid_config` first and rerun the check. Wait for writes to finish
before `zban check --fix`. It moves misplaced files, except relative symbolic
links, which would break in the other directory, and deletes `.zban-*.tmp`
files, including those a running write may still need.

`unparseable` also covers an issue file that is a symbolic link and leads
nowhere, for example because its target was archived or deleted. `list` and
`show` treat such an issue as missing without a warning. Point the link to its
file again, or delete it. `check --fix` can itself break a link when it moves
the target, and then reports that.

## Requirements

---

<a id="01M764FJ3ZF9DQZ05TX19YZKPY"></a>

### Store each issue as one Markdown file

| Type | Requirement |
| --- | --- |
| ID | REQ-ONE-FILE |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

Read each issue from one UTF-8 Markdown file with a YAML header. Use the nearest
`.zban/` and only the `*.md` files directly in it and its `archive/`.
Stop with `io` when a `.zban/` on the way up cannot be examined.
Validate the [header](#editing-the-header) on write. Use no database or index.

---

<a id="01M764FJ3Z0CDR7D6WGHMJYWXK"></a>

### Preserve content an operation does not change

| Type | Requirement |
| --- | --- |
| ID | REQ-PRESERVE-CONTENT |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Mitigates | [RISK-MERGE-CONFLICTS](decisions.mara.md#01M764FJ3ZVFTZJKT1TXJQ3SM9) |

Preserve unknown header entries and the bytes of an unedited body. Each replacement
is atomic. An interrupted write leaves the old or the complete new file.

A replacement keeps the read, write and execute permissions of the old file, as far
as the system lets zban read and set them.

---

<a id="01M76XFGSJMTW8EQ1TN4W3KV1F"></a>

### Detect stale writes before replacing, moving or deleting files

| Type | Requirement |
| --- | --- |
| ID | REQ-NO-LOST-UPDATES |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

Compare every file in an update before replacing any. A mismatch fails the batch with
`conflict`. Concurrent zban writers that share the lock cannot silently overwrite one
another. Creation must reject a taken name. See
[Simultaneous changes](#simultaneous-changes) for limits.

Before moving or deleting an issue, compare its bytes with those last read or
written. Leave a changed file in place. A stale deletion fails with `conflict`.
If the source of a move changed or vanished, `check --fix` goes on with the next file
and reports what is on disk afterwards.

---

<a id="01M779N58NATQJ611QCSYK1PWB"></a>

### Keep working when some issue data is broken

| Type | Requirement |
| --- | --- |
| ID | REQ-DAMAGED-DATA |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

List readable issues and warn about skipped files. When a request needs a
specific issue, report `unreadable` for a damaged file or `ambiguous_id` for
two copies. Allow changes to unrelated issues.

---

<a id="01M764FJ3ZQ5N4A9NJC8NNK6SA"></a>

### Create issue IDs without coordination

| Type | Requirement |
| --- | --- |
| ID | REQ-MERGE-SAFE-IDS |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Mitigates | [RISK-ID-COLLISION](decisions.mara.md#01M764FJ3Z4YEGWP7Z0Y8VZE9N) |

Generate a random six-character suffix locally. Retry an ID found in either issue
directory. Match input IDs without regard to case.

---

<a id="01M764FJ3ZMN288AGT0HD4V1DW"></a>

### Leave version control to the user

| Type | Requirement |
| --- | --- |
| ID | REQ-NO-GIT |
| Status | Accepted |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Enforcement | structural |

zban starts no external processes, works outside a Git checkout, and writes project
data only under `.zban/`. Only the user's commits and merges carry changes between
branches.

---

<a id="01M764FJ3ZJGRCCPD3K9XH12B0"></a>

### Use a fixed status, type and priority vocabulary

| Type | Requirement |
| --- | --- |
| ID | REQ-FIXED-VOCABULARY |
| Status | Accepted |
| Contributes to | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |
| Enforcement | structural |

Accept only the statuses, types, and priorities listed above. Reject any other value
on write and report it on check. No project can extend these sets.

---

<a id="01M764FJ3ZZZJS6M31EWC6TJMG"></a>

### Relate issues to each other

| Type | Requirement |
| --- | --- |
| ID | REQ-RELATIONS |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

Allow one parent, one source of discovery, and multiple blockers and related issues.
Show links in both directions. Reject missing targets, self-links, cycles across
parent and blocker edges, and blockers on ancestors. Refuse deletion while another
issue references the target.

---

<a id="01M764FJ3ZGP807YGG3R6CBPNN"></a>

### Explain which issues can start

| Type | Requirement |
| --- | --- |
| ID | REQ-READY |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

An issue is ready exactly when it is a `todo`, its type is not `epic`, all its
blockers are closed, and no ancestor is closed, blocked, or in `draft`. Report
every reason an open issue must wait. Sort lists by priority, then creation
time with the oldest first, then ID.

---

<a id="01M764FJ3Z4DX6RS09TWKY84QC"></a>

### Do not close unfinished work

| Type | Requirement |
| --- | --- |
| ID | REQ-CLOSE-CHECKLIST |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

Count checked and total tasks. A task is what GitHub Flavored Markdown shows as one: a
list item, also a numbered, nested or quoted one, that starts with a box and text, and is
in no code block, comment or other HTML. Check the final body before
setting `done`. Reject unchecked tasks for `done` and open children for either closed
status unless an update forces the change. Leave children unchanged.

---

<a id="01M764FJ3ZKD4N35SRK3JR3Y3B"></a>

### Archive closed issues automatically

| Type | Requirement |
| --- | --- |
| ID | REQ-AUTO-ARCHIVE |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

Move a closed issue to `.zban/archive/` and set `closed_at` on entry to a closed
status. Reopening clears the timestamp and moves the file back. Keep archived issues
available to explicit listings, search, `show`, and relations.

If a move fails after an update writes one or more files, name the written
files, warn against repeating the command, and point to `zban check --fix`.
Report a taken destination as `ambiguous_id`. Otherwise, report a changed
or vanished source as `io`.
If a directory sync fails, report any move that just succeeded. Mark each
written file whose move is still pending and suggest `zban check --fix` only
if at least one such file remains.

---

<a id="01M764FJ3ZBK44WBWNMZ4ZK98W"></a>

### Detect and repair inconsistent issue data

| Type | Requirement |
| --- | --- |
| ID | REQ-CHECK |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Mitigates | [RISK-ID-COLLISION](decisions.mara.md#01M764FJ3Z4YEGWP7Z0Y8VZE9N) |

Report findings in path and code order with severity, code, absolute path, and
message. Only errors fail the check. With `--fix`, move misplaced files without
replacing a target or breaking a relative symbolic link, delete leftover temporary
files, and report the findings that remain on disk afterwards. Report an issue file
that is a symbolic link and leads nowhere as `unparseable`.
