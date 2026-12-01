# Verification

How we establish that zban meets its requirements and goals. Each definition
says what to check and what to expect. A definition is not a result: results
come from actual test runs, cited when an issue is closed.

## Requirement checks

---

<a id="01M764FJ3ZP3SETQ9WX71Z5RYM"></a>

### Round-trip issue files

| Type | Verification |
| --- | --- |
| ID | VER-ISSUE-FILES |
| Status | Accepted |
| Methods | Test |
| Verifies | [REQ-ONE-FILE](issues.mara.md#01M764FJ3ZF9DQZ05TX19YZKPY) |
| Verifies | [REQ-PRESERVE-CONTENT](issues.mara.md#01M764FJ3Z0CDR7D6WGHMJYWXK) |
| Verifies | [REQ-FIXED-VOCABULARY](issues.mara.md#01M764FJ3ZJGRCCPD3K9XH12B0) |
| Verifies | [REQ-NO-LOST-UPDATES](issues.mara.md#01M76XFGSJMTW8EQ1TN4W3KV1F) |

Load fixture projects, including a copy of this repository's `.zban/`, and write each issue back without changes. Files already in canonical form are byte-identical. Metadata-only updates leave body bytes and unknown keys intact. A hand-written header with comments, quoted scalars and flow lists loads, and rewriting it drops the comments and writes the canonical form. Titles that YAML would read as another type, or that contain `: ` or ` #`, survive a write and a read unchanged. The blank line after the header is not part of the body, and an issue with an empty body ends after the closing line. Values outside the fixed vocabulary are rejected by create and update and reported by check. Through the real binary and the MCP server, tags the rule of [DES-ISSUE-FILE](issues.mara.md#01M764FJ3ZZGJNFXW9VV1NNVAD) accepts, such as `release-2` and `multi-word-tag`, are stored by create and update and select issues in `list --tag` and `--not-tag`, while a tag with a non-ASCII lowercase letter, such as `café`, or with a trailing hyphen fails with `invalid_value` in each of them without writing, also beside an accepted tag, and check reports it in a hand-written file. A write interrupted before its rename leaves the original file unchanged and no partial issue file. When a file changes between the read and the write of an update, the update fails with `conflict` and the other change survives. Through the real binary held at its pause points, an update that appends to or closes an issue and removes a `related` link that another issue stores writes both temporary files before it replaces either file; when the other issue's file changes meanwhile, the update fails with `conflict` naming it, leaves the named issue's file unwritten and in its directory, and keeps the other change. When the second rename fails after the first file was replaced, the update fails with `io` naming the replaced file and saying not to repeat the command, and when such a close then fails to move its file, the error names both written files, says not to repeat the command and gives no advice to retry, and `check --fix` moves the file. Both checks are skipped, with a printed note, where the process can still replace an entry in a read-only directory. Removing a hand-written link from an issue to itself succeeds and writes the issue once, also together with an append, which the file then holds. A batch of replacements that names one file twice writes nothing. The error of such a move whose source was moved or deleted meanwhile has the code `io`, not `conflict`, and gives no advice to retry, while a taken target name keeps `ambiguous_id`. Many processes of the real binary update one issue at the same time, each retrying after `conflict`; none fails with another error, and every change an update reported as written is in the final file exactly once. Processes that run `zban show` and `zban list --all` find the issue every time and warn about no file, both while another process keeps renaming a copy of the issue over it under the lock and while another process keeps closing and reopening it as `zban update` does, rewriting it in place and then moving it into the other directory, each step under the lock. An update, a delete and a move by `zban check --fix` wait while another process holds the lock on `.zban/`, and so do `show` and `list`, which do not wait while another process holds it shared. A failure to take the lock lets the write or read go ahead only when it means that locking is unsupported. Create never replaces an existing file. A test makes linking fail as on a file system without hard links, since CI has none: with `EPERM` on Linux or as unsupported, `init` and `create` rename the new file into place instead, a create skips an ID taken in `.zban/` or `.zban/archive/`, and no temporary file is left; any other linking error fails with `io` and creates no file. When writing the configuration of `init` fails, by linking or by the write itself, `init` leaves no `.zban/`, and running it again succeeds. In a debug build, a create and an update of the real binary with `ZBAN_TEST_PAUSE` set stop once their temporary file holds the new issue, leaving the issue file as it was, and complete once `paused` is removed; with the variable empty, a write does not pause. The Release workflow checks that no release binary holds `ZBAN_TEST_` and that `init` and `create` of a release binary with `ZBAN_TEST_PAUSE` set end without creating `paused` ([ADR-DEBUG-PAUSE-POINT](decisions.mara.md#01M8PR3HAN9WVR08MJDQ4G7E7C)).

---

<a id="01M764FJ3ZJ4XPRVDCB25S8X0A"></a>

### Generate merge-safe IDs

| Type | Verification |
| --- | --- |
| ID | VER-ID-GENERATION |
| Status | Accepted |
| Methods | Test |
| Methods | Analysis |
| Verifies | [REQ-MERGE-SAFE-IDS](issues.mara.md#01M764FJ3ZQ5N4A9NJC8NNK6SA) |

Generated IDs match `<prefix>-[0-9a-hjkmnp-tv-z]{6}`. With an injected generator that returns an existing ID first, create retries and succeeds with a fresh ID, checking both `.zban/` and `.zban/archive/`. `zban init` without `--prefix` writes prefix `zb`, and an invalid `--prefix` is rejected without creating `.zban/`. The collision analysis in [RISK-ID-COLLISION](decisions.mara.md#01M764FJ3Z4YEGWP7Z0Y8VZE9N) still holds for the implemented alphabet and length.

---

<a id="01M764FJ3ZRQW0D630KWF72XY9"></a>

### Work without version control

| Type | Verification |
| --- | --- |
| ID | VER-NO-GIT |
| Status | Accepted |
| Methods | Test |
| Methods | Inspection |
| Verifies | [REQ-NO-GIT](issues.mara.md#01M764FJ3ZMN288AGT0HD4V1DW) |

Run every command in a temporary directory that is not a Git repository and confirm they all succeed. Snapshot the files outside `.zban/` before and after a full create, update, close, reopen and check cycle, and confirm nothing changed. Inspect the source and confirm that zban starts no external processes.

---

<a id="01M764FJ3Z2PGEHD2FMGDY4N6G"></a>

### Compute relations and readiness

| Type | Verification |
| --- | --- |
| ID | VER-RELATIONS-READY |
| Status | Accepted |
| Methods | Test |
| Verifies | [REQ-RELATIONS](issues.mara.md#01M764FJ3ZZZJS6M31EWC6TJMG) |
| Verifies | [REQ-READY](issues.mara.md#01M764FJ3ZGP807YGG3R6CBPNN) |

The fixture contains: A blocking B; an independent C; an epic E; a child D whose parent is blocked; a task G under an epic that sits inside another epic blocked by an open epic J; a draft F; and issues of differing priority and age. The ready list contains exactly the expected issues in priority, age and ID order. Each non-ready issue reports its reasons. A `todo` child of a `draft` parent, and a `todo` issue below that child, report `ancestor_draft` naming that parent and become ready once it is `todo`, also through the real binary and the MCP server; an issue below two `draft` ancestors reports both, nearest first. A `todo` child of an `in-progress` parent is ready. Closing A makes B ready. G reports `ancestor_blocked` and becomes ready once J closes. An issue blocked by an unreadable file is not ready, and an unreadable parent ends the ancestor chain. Adding a `related` link that already exists in the reverse direction changes no file, and removing it from either side deletes it from the issue that stores it. References to unknown issues and self references fail with `invalid_reference`. Cycles through `parent`, through `blocked_by`, and through both together, such as an epic blocked by its own child, fail with `cycle`, and so does a `blocked_by` on an ancestor. Deleting a referenced issue is refused. `show` lists children, blocks, related and discovered issues in the reverse direction.

---

<a id="01M764FJ3Z7VZZATFZS034NZXH"></a>

### Close, archive and reopen issues

| Type | Verification |
| --- | --- |
| ID | VER-LIFECYCLE |
| Status | Accepted |
| Methods | Test |
| Verifies | [REQ-CLOSE-CHECKLIST](issues.mara.md#01M764FJ3Z4DX6RS09TWKY84QC) |
| Verifies | [REQ-AUTO-ARCHIVE](issues.mara.md#01M764FJ3ZKD4N35SRK3JR3Y3B) |

Setting `done` with an unchecked task item fails and changes nothing. With force it succeeds. Creating an issue as `done` with an unchecked task item fails with the same code and creates no file, through the command line and MCP alike, and `create` accepts no force. A task item inside a fenced code block does not count, including a block nested in list items whose fence is indented to their content. A fence line indented by four columns outside a list item, or by four columns more than the content of its list item, opens no block, so the task items after it count. Setting `done` or `cancelled` on an issue with an open child fails, names the child and changes nothing. With force it succeeds and leaves the child unchanged. Closing sets `closed_at` and moves the file to `.zban/archive/`, and reopening clears `closed_at` and moves it back. Archived issues appear in `show`, in search, in relations and in `list --all`, but not in the default listing. Listings report checklist progress.

---

<a id="01M777QQGM8AY4TX1GGM86HG6F"></a>

### Write and read handoff notes

| Type | Verification |
| --- | --- |
| ID | VER-HANDOFF |
| Status | Accepted |
| Methods | Test |
| Verifies | [REQ-HANDOFF](agents.mara.md#01M777QQGMEKBF23H6FN17YY39) |

Through the real binary: `update --handoff` adds a timestamped `## Handoff` section to a body without one, and a second update replaces it in place while every byte outside the section stays unchanged. Text read from standard input works. `--no-handoff` removes the section. Text containing a level 2 heading is rejected, a `## Handoff` heading inside a fenced code block is ignored while one after a fence line indented by four columns outside a list item is found, a body with two handoff sections makes both options fail without writing, and so does `--handoff` on a body that leaves a fenced code block open. `show` returns the text and time, a heading without a timestamp gives `written_at: null`, and `list` reports `handoff_at`. Closing an issue leaves its handoff untouched, and `zban prime` and the MCP instructions contain no handoff text.

---

<a id="01M764FJ3ZPNVFEX72X29BGRTT"></a>

### Report and repair inconsistencies

| Type | Verification |
| --- | --- |
| ID | VER-CHECK |
| Status | Accepted |
| Methods | Test |
| Verifies | [REQ-CHECK](issues.mara.md#01M764FJ3ZBK44WBWNMZ4ZK98W) |

Use a corpus of broken projects, one for each finding code in [DES-CHECK](issues.mara.md#01M779N2S6013TMF0ZXVSNVZBN). `zban check` reports each problem with that code, its severity and path. It exits non-zero on errors, and exits 0 when it finds only the warnings named in [REQ-CHECK](issues.mara.md#01M764FJ3ZBK44WBWNMZ4ZK98W). A clean project prints `No problems found.` and exits 0, and its `--json` output is `{"findings": []}`. A check that finds only warnings prints them without that line, and a `zban check --fix` that repairs every finding prints it. `zban check --fix` moves only misplaced files and deletes only leftover temporary files, leaving every other file untouched. A second check omits the findings that `--fix` repaired. Every remaining finding retains its code, severity and message. A finding on a moved file uses its new path. A misplaced file whose target path is taken stays in place and is still reported. A real `zban` process killed at the pause point of [ADR-DEBUG-PAUSE-POINT](decisions.mara.md#01M8PR3HAN9WVR08MJDQ4G7E7C) during a `create` or an `update` leaves its temporary file behind, and `zban check` and the `check_issues` tool report it. `zban check --fix` and `check_issues` with `fix: true` each delete exactly the leftovers, preserve the issue files and leave the otherwise clean fixture with no findings. Lookalikes, files whose names only resemble a temporary file, are not reported as `temporary_file` and are not deleted by this repair.

---

<a id="01M764FJ3ZZBZYQWC7EQ4093FG"></a>

### Exercise the command line contract

| Type | Verification |
| --- | --- |
| ID | VER-CLI |
| Status | Accepted |
| Methods | Test |
| Verifies | [REQ-JSON-OUTPUT](cli.mara.md#01M764FJ3ZR331SYJPBK6THY9V) |
| Verifies | [REQ-LIST-FILTERS](cli.mara.md#01M764FJ3Z8MJPVMEH31KKANCY) |
| Verifies | [REQ-BODY-EDITS](cli.mara.md#01M764FJ3ZZC411PJMKE9WERPY) |
| Verifies | [REQ-DAMAGED-DATA](issues.mara.md#01M779N58NATQJ611QCSYK1PWB) |

Run every command with `--json` through the real binary. The output parses as one document with the fields documented in [DES-CLI](cli.mara.md#01M764FJ3Z6N3M80E0PMQZXSD4). Failures return an error object and exit status 1, and invalid usage exits with 2. Each error code in [DES-CLI](cli.mara.md#01M764FJ3Z6N3M80E0PMQZXSD4) is produced by at least one test. Each list filter alone and in combination, search and `--all` select the expected issues, in the order defined by [DES-READINESS](issues.mara.md#01M764FJ3ZXCS66TCPPJ3HF04V), and `--parent` selects direct children only. A fixture holds issues that `--not-tag` keeps and issues it drops: one value, repeated values, and `--not-tag` combined with `--tag`, `--status`, `--type`, `--parent`, `--search`, `--ready` and `--all` leave out exactly the issues carrying an excluded tag, including an issue that also carries a tag of `--tag`, and a valid tag that no issue carries is accepted and excludes nothing. A `--tag` or `--not-tag` value that is not a valid tag fails with `invalid_value`, and so does an `update --remove-tag` value, alone or beside a valid one, without writing; removing a valid tag that the issue does not carry succeeds and changes nothing. `child_counts` is `{closed: 0, total: 0}` for an issue without children, counts `done` and `cancelled` children as closed whether archived or not, leaves out grandchildren, also of an epic under an epic, and follows a child moved to another parent, in `list`, `show` and mutation results, and human output shows it only when `total` is above 0. An issue whose hand-written file names itself as `parent` is left out of its own `child_counts` in `list` and `show`, while its other children count. The result of a `create` or `update` matches the fields it shares with the issue in a `show` that follows, through the real binary and the MCP server, also for an update that closes, reopens or detaches such an issue and for one that reopens an issue whose hand-written file names itself as blocker. A child whose ID names two files is left out of the parent's `child_counts` with `duplicate_id` warnings, while closing the parent fails with `open_children` naming it. `list --parent` with a malformed or unknown ID fails with `not_found`, and with an unreadable or duplicated ID fails like `show`. The short options `-s`, `-t` and `-p` of `list` select the same issues as `--status`, `--type` and `--priority`. The `not_found` message for an unknown ID in the project's format, in human and JSON output, carries the hint about another branch or worktree, and the message for any other value does not and shows the ID format instead. Commands run outside a project fail with `project_not_found`. `-C DIR`, given a project root or one of its subdirectories, behaves like starting in `DIR`. `init` inside a project returns that project's `.zban/` as `enclosing` and names it in human output, and `init` outside any project returns `enclosing: null` and prints no note. Replacing text that is absent or occurs more than once fails without writing. `--append` joins its text after exactly one blank line. An update that combines replacements, an append and metadata changes is all or nothing, and one update can check the last task item and set `done`. Body input from standard input works for create and update. A `create` or `update` request with several faults fails with the first of them in the order of [DES-CLI](cli.mara.md#01M764FJ3Z6N3M80E0PMQZXSD4), the same over MCP, and writes nothing: an invalid status, type, priority, title, or added or removed tag fails with `invalid_value` for an unknown issue; an invalid type, priority, title, or added or removed tag also fails with `invalid_value` together with a status change that the closing rules refuse, as does an invalid title or tag of a `create` as `done` with an unchecked task item; a malformed relation ID fails with `invalid_reference` for a malformed or unknown issue ID; a relation to an unknown issue fails with `invalid_reference` together with a refused status change; and an invalid title fails before a malformed parent, an unknown issue before an absent replacement text and an unknown blocker, an absent replacement text before a removed `related` link that an unreadable issue may store, that link before a refused `done`, an absent replacement text before a refused `done`, and an invalid value before closing a parent that has an open child. The same requests without those faults fail with `not_found`, `unchecked_items` or `open_children`. In a project that cannot be loaded, a request with an invalid value still fails with `invalid_value`, and the same request with valid values fails with `io`.

A fixture holds a file with Git conflict markers, an issue with an invalid status, an issue with a dangling `blocked_by` and an ID present in both `.zban/` and `.zban/archive/`. `list` and `show` of other issues succeed and report warnings for the broken files. Updating the issue with the dangling blocker, for example setting it `in-progress`, succeeds. Showing or updating an unreadable issue fails with `unreadable`, and showing the duplicated ID fails with `ambiguous_id`. If the issue being updated stores a `related` link that the update removes, removal succeeds and changes only that issue even when the target is unreadable, ambiguous or unknown. Otherwise, removal fails with `unreadable` or `ambiguous_id` for a damaged target and succeeds for an unknown target, without writing in any of those cases. Verify these results through the real binary and the MCP server.

---

<a id="01M764FJ3Z01GJN91JB409C3GW"></a>

### Match CLI and MCP behaviour

| Type | Verification |
| --- | --- |
| ID | VER-SURFACE-PARITY |
| Status | Accepted |
| Methods | Test |
| Verifies | [REQ-SURFACE-PARITY](cli.mara.md#01M764FJ3ZGF33SBBZTSCZ1FTM) |
| Verifies | [REQ-MCP-STDIO](mcp.mara.md#01M764FJ3ZY1HWBNVEGEVYMDFR) |

A real MCP client talks to `zban mcp` over stdio and runs a create, block, ready, update, close and check flow. For the same requests against identical fixtures, the tool results equal the CLI's JSON output, and invalid arguments produce the same error codes, also for a request with several faults ([VER-CLI](#01M764FJ3ZZBZYQWC7EQ4093FG)). The fixtures include a parent with a nested child, so the results compare `child_counts` too. The tool list matches [DES-MCP-TOOLS](mcp.mara.md#01M764FJ3Z6VP70QDFVWGMZFB8), `create_issue` and `list_issues` take `tags` and refuse `tag` as an unknown parameter, and `list_issues` takes `not_tags` and refuses `not_tag`. `list_issues` with `not_tags`, alone, repeated and combined with `tags`, `ready`, `parent`, `type`, `priority` and `all`, returns the CLI's JSON for the same `list --not-tag` request on a fixture where the parameter changes the result, and an invalid tag in `tags` or `not_tags` of `list_issues`, or in `add_tag` or `remove_tag` of `update_issue`, fails with `invalid_value` on both surfaces without changing any file. Started outside a project, the server sends the short note as its instructions and every tool without a `directory` fails with `project_not_found`. Calls whose `directory` points into another project or worktree read and write only that project, and a relative `directory` is rejected.

---

<a id="01M764FJ3ZZ9YTCWGRGCH00BBV"></a>

### Keep the agent guide consistent

| Type | Verification |
| --- | --- |
| ID | VER-AGENT-GUIDE |
| Status | Accepted |
| Methods | Test |
| Methods | Inspection |
| Verifies | [REQ-AGENT-GUIDE](agents.mara.md#01M764FJ3Z4GXPTR8FHAF3XX7E) |

Snapshot tests cover `zban prime` and the MCP server instructions, both rendered from the same template. The vocabulary lists in the guide equal the enumerations in the code, and every command or tool the guide names exists. The command-line reference lists every command except `init`, `prime`, `mcp` and `help`, and every option of each command it names, such as `list --not-tag`, and each option is a parameter of its tool under the names of [DES-MCP-TOOLS](mcp.mara.md#01M764FJ3Z6VP70QDFVWGMZFB8). A test fails when the MCP rendering exceeds the character budget in [DES-AGENT-GUIDE](agents.mara.md#01M764FJ3ZPFMKF31AGPP8X9PA). `zban prime` outside a project prints nothing and exits 0, and `zban prime -C <project>` from there prints the full guide. `zban prime --json` prints `{"guide": ...}`, with `null` outside a project. A server started inside a project sends the full guide; one started outside sends the short note, which names `directory` and `zban prime -C`. Both renderings start with the heading `# zban workflow`, which the short note does not, and the line that the setup guidance in `docs/agents.mara.md` recommends names that heading and `zban prime`. Both renderings tell agents to park planned epics, backlog and human-only work as `draft`, and their readiness rule names `draft` ancestors. Inspection confirms the guide covers the sections in [DES-AGENT-GUIDE](agents.mara.md#01M764FJ3ZPFMKF31AGPP8X9PA) and stays under about 150 lines.

---

## Outcome checks

---

<a id="01M764FJ3ZND8RM7NMZNT08MP6"></a>

### Track zban's own development with zban

| Type | Validation |
| --- | --- |
| ID | VAL-DOGFOOD |
| Status | Accepted |
| Methods | Demonstration |
| Validates | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Validates | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Exercises | [SCN-AGENT-SESSION](agents.mara.md#01M764FJ3ZRJ3Q9GY8PMXWG7PF) |
| Exercises | [SCN-PARALLEL-BRANCHES](issues.mara.md#01M764FJ3Z89Y0KG9KKRR216PZ) |

After the CLI works, zban's own backlog is managed only through zban. Over at least ten issues worked on by agents, including some in parallel worktrees, review the history. Whoever chose the work, a single agent or whoever ran the parallel agents ([ADR-NO-CLAIMS](decisions.mara.md#01M764FJ3ZDTFAZ4GG9A8BJ03S)), found it with `zban list --ready`. Given only an issue to work on, agents kept checklists and summaries and closed their issues without further prompting. Discovered work was filed as issues. No issue needed a manual frontmatter repair other than merge conflicts. `zban check` stayed clean on `main`. Record shortfalls as issues or as changes to this knowledge.

---

<a id="01M774FDH7HRY5CQ0DNGHYY3FG"></a>

### Review zban's size before each release

| Type | Validation |
| --- | --- |
| ID | VAL-SCOPE-REVIEW |
| Status | Accepted |
| Methods | Inspection |
| Validates | [GOAL-SMALL-TOOL](product.mara.md#01M764FJ3Z3P69KAH9C5ZFPZWD) |

Before each release, review the knowledge and the agent guide. Every capability traces to an accepted need. The commands in [DES-CLI](cli.mara.md#01M764FJ3Z6N3M80E0PMQZXSD4) and the keys in [DES-ISSUE-FILE](issues.mara.md#01M764FJ3ZZGJNFXW9VV1NNVAD) changed only through recorded decisions. The agent guide stays under about 150 lines and covers every operation. In [VAL-DOGFOOD](#01M764FJ3ZND8RM7NMZNT08MP6), agents needed nothing beyond the guide to predict what zban would do. Record shortfalls as issues or as changes to this knowledge.
