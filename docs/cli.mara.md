# Command line

`zban` is a single binary. Commands other than `mcp` print text by default.
Use `--json` for machine-readable results. Run `zban <command> --help` for full options.

## Common tasks

Run one `init` command. For later examples, substitute IDs from your project.

```sh
zban init                                   # create .zban/ here, with ID prefix zb
zban init --prefix web                      # ... or with your own prefix
zban create "Parse issue files" -t feature -p high --parent zb-9jra34
zban create "Crash on empty title" -t bug --discovered-from zb-n938cw --body - < notes.md
zban list --ready                           # what can be started now
zban list --status in-progress              # what is being worked on
zban list --parent zb-9jra34                # direct children of an epic
zban list --type bug --tag storage --search "frontmatter"
zban list --ready --not-tag maintainer      # ready work, without issues tagged maintainer
zban show zb-n938cw zb-2b3mf7               # full issues, including body and reverse relations
zban update zb-n938cw -s in-progress
zban update zb-n938cw --replace-old "- [ ] Preserve unknown keys" --replace-new "- [x] Preserve unknown keys"
zban update zb-n938cw --append "## Summary of Changes

Parser and writer implemented." -s done
zban update zb-2b3mf7 --handoff - < handoff.md   # replace the handoff note
zban prime                                  # print the agent guide
zban mcp                                    # start the stdio server
zban check                                  # report problems in .zban/
zban check --fix                            # move misplaced files, delete leftover temporary files
```

`create`, `list` and `update` take `-s`, `-t` and `-p` as short forms of
`--status`, `--type` and `--priority`, so `zban list -t bug -p high` lists the
open high-priority bugs.

Use `zban delete ID` only to remove an unreferenced issue permanently.
To keep a record of abandoned work, set its status to `cancelled`.

zban searches upward for the nearest `.zban/`. Use `-C DIR` or
`--directory DIR` to start the search in another directory.

```sh
zban -C ../other-repo list --ready
```

`zban init` inside an existing project creates a nested project, and commands
run at or below it then use the nested project only. `init` prints a note naming
the enclosing project, and returns its `.zban/` as `enclosing` with `--json`.

## JSON results

`list` and `show` return `{"issues": [...], "warnings": [...]}`. Lists follow
[ready work order](issues.mara.md#ready-work). `show` follows the requested ID
order. A warning contains `code`, `path`, and `message`. Paths are absolute.

An issue includes its [header fields](issues.mara.md#editing-the-header),
`id`, `path`, `checklist` with `checked` and `total`, `child_counts` with
`closed` and `total`, `ready`, and `not_ready`. Counts cover direct children
only and exclude unreadable or ambiguous children and the issue itself.
A readable open copy of an ambiguous child can still prevent closing.

`not_ready` lists applicable reasons in order, nearest ancestor first
within each group. They are `status`, `epic`, `blocked_by:<id>`,
`ancestor_closed:<id>`, `ancestor_blocked:<id>`, and `ancestor_draft:<id>`.

| Command | Result |
| --- | --- |
| `init` | `path`, `prefix`, and `enclosing`, which is null outside another project |
| `list` | Issues with `handoff_at`, an optional `excerpt`, and no full body |
| `show` | Issues with `body`, `handoff`, `children`, `blocks`, `related_from`, and `discovered` |
| `create`, `update`, `delete` | The issue after the change, or before removal for `delete` |
| `check` | `findings` with `severity`, `code`, `path`, and `message` |
| `prime` | `guide`, which is null outside a project |

When the first matching body line has visible text, `list --search` includes
an `excerpt` object such as
`{"field": "body", "line": 3, "text": "Read the frontmatter."}`.
`line` counts from 1 in the body, including blank lines. `text` preserves
the original case.

`handoff` holds `written_at` and `text`, or is null without a note. An
undated note has a null time. Without intervening writes, a mutation and
the next `show` agree on all shared fields.

## Errors

A failed command returns `{"error": {"code": "...", "message": "..."}}`
with `--json`. A completed `check` returns findings even when it exits 1.

| Code | When |
| --- | --- |
| `usage` | Missing, unknown, or incompatible arguments |
| `project_not_found`, `project_exists`, `invalid_config` | Missing project, repeated init, or invalid configuration |
| `not_found`, `ambiguous_id`, `unreadable` | Unknown ID, duplicate ID, or unreadable file |
| `invalid_value`, `invalid_reference`, `cycle` | Invalid field, bad relation target, or cycle including a blocker on an ancestor |
| `text_not_found`, `text_ambiguous`, `invalid_handoff` | No match, multiple matches, or an invalid note |
| `unchecked_items`, `open_children`, `referenced` | Unfinished work on close or an incoming link on delete |
| `conflict` | A file changed before the update wrote anything, before `check --fix` could move it or before `delete` could remove it. Show the issue again before retrying. |
| `io` | File error. If zban reports [applied changes](issues.mara.md#simultaneous-changes), do not repeat the command. The same goes for a command that finished although its output could not be written. That error goes to standard error, also with `--json`. |

After usage checks, `create` and `update` check field values and ID syntax
before loading the project. Next come the update target, body edits,
relations, and closing rules. The first fault wins.

## Requirements

---

<a id="01M764FJ3ZR331SYJPBK6THY9V"></a>

### Return one JSON document per command

| Type | Requirement |
| --- | --- |
| ID | REQ-JSON-OUTPUT |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

Except for `mcp`, `--json` writes one document to stdout with the documented
[JSON fields](#json-results). Omit `excerpt` for absent or empty searches,
title-only matches, and blank first matching lines.
Failures return a stable code and nonzero exit status.
Usage errors exit 2. Operation failures and checks with errors exit 1.
If standard output cannot be written, exit 1 with an `io` error on standard error
that says whether the command finished. A closed pipe is no error and keeps the exit status.

---

<a id="01M764FJ3Z8MJPVMEH31KKANCY"></a>

### Find issues by their fields

| Type | Requirement |
| --- | --- |
| ID | REQ-LIST-FILTERS |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

List open issues by default. Include closed issues with `--all` or a closed status.
Combine filters by intersection and repeated values by union. Exclude every issue
with any excluded tag. Reject invalid vocabulary and tags. Resolve the parent as
`show` does and match direct children only. Search titles and bodies
case-insensitively. An empty search matches every issue.

For a nonempty search, show the line where the first body match starts,
even when the title also matches. Trim surrounding whitespace. If the line
is then empty, keep the issue and omit the excerpt. Center the excerpt on
the match and limit it to 140 Unicode scalar values, including
`…` at each truncated end. In human output, print one row per issue and
indent the excerpt, when present, by two spaces on the next line.

---

<a id="01M764FJ3ZZC411PJMKE9WERPY"></a>

### Edit issue bodies precisely

| Type | Requirement |
| --- | --- |
| ID | REQ-BODY-EDITS |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

Apply the new body, ordered replacements, append, and handoff in that order.
Append after one blank line when the body has content. Only spaces, tabs and line
endings at its end give way for that. Each replacement must
match exactly once. Validate the entire update before writing any file. A rejected
edit leaves the body and metadata unchanged. At most one text input can read stdin.
Refuse several with `usage` before reading it.

---

<a id="01M764FJ3ZGF33SBBZTSCZ1FTM"></a>

### Offer the same operations through CLI and MCP

| Type | Requirement |
| --- | --- |
| ID | REQ-SURFACE-PARITY |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

CLI and MCP issue operations follow the same [validation order](#errors).
They return the same data and error codes. Both report check findings even
when the CLI exits 1. Neither calls the other.
