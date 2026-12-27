# Using zban with agents

Give agents the workflow through MCP or `zban prime`.

## Setup

**With MCP** (recommended where supported): configure the [MCP server](mcp.mara.md).
The server's instructions carry the agent guide, and clients such as Claude Code
keep them in context across compaction. Started outside a zban project, the
server sends only a short note instead of the full guide.

**In your agent instructions**: add this line to your `AGENTS.md` or `CLAUDE.md`,
so that agents without the guide read it from `zban prime`:

```markdown
**IMPORTANT**: this project tracks its work with zban. If your instructions already
contain the zban workflow guide (it starts with `# zban workflow`), for example from
the zban MCP server, follow it and use the zban tools. Otherwise, before anything
else, run `zban prime` and follow its output.
```

An agent with the MCP server finds the guide in its instructions and skips
`zban prime`, so it does not read the guide twice. CLI-only agents, CI jobs and
clients that ignore server instructions run `zban prime`.

**Without MCP**, Claude Code can instead inject the guide with hooks in
`.claude/settings.json`:

```json
{
  "hooks": {
    "SessionStart": [{ "hooks": [{ "type": "command", "command": "zban prime" }] }],
    "PreCompact": [{ "hooks": [{ "type": "command", "command": "zban prime" }] }]
  }
}
```

`zban prime` prints nothing outside a zban project, so these hooks can also go in
your user-level settings. A hook adds the guide even when the MCP server has sent
it, so do not combine the hooks with the server.

> **Known limitation:** zban decides whether to deliver the guide from the
> directory where the session starts. If you start your agent in a folder above
> the project, such as a folder holding several repositories, or the top of a
> monorepo whose `.zban/` lives in a subfolder, the agent gets no guide from
> `zban prime`, and only the short note over MCP. Start the session inside the
> project, or ask the agent to run `zban prime -C <project>`.

Project-specific rules belong in your own `AGENTS.md`, for example "include the
issue ID in commit messages as `Refs: zb-xxxxxx`". zban does not configure them.

## Things to ask your agent

- "Are there tasks we should be tracking? Create issues for them."
- "What should we work on next?"
- "Start on zb-n938cw."
- "Break the export feature into an epic with tasks and dependencies."
- "Write a handoff for zb-n938cw."
- "Continue where we left off on zb-n938cw."

## Handoffs

Ask for a handoff before you clear the session. The agent records what the
next session needs in the issue body. `zban update ID --handoff -` reads a
note from stdin and replaces the previous note.

```markdown
## Handoff (2026-11-12T18:40:00Z)

- At 5b93272 on feat/parser, working tree clean.
- Finished the reader and writer.
- Next, preserve unknown keys. Check flow lists in hand-written headers.
- A generic YAML serializer lost key order.
- Files changed include `src/store.rs` and `tests/issue_files.rs`.
```

Use plain bullets. Omit task items, level 1 and 2 headings, and unclosed
code fences and comments. A line of `---` or `===` right below text makes that text a
heading, so leave a blank line before it. If several handoff sections exist, fix them by hand first.
`show` reads the first. Use `--no-handoff` to remove the note.

Ask the next agent to resume the issue and check the recorded state against
the checkout. On completion, replace the handoff with `## Summary of Changes`
and keep the rejected approaches. Closing alone leaves the note in place.

## Requirements

---

<a id="01M764FJ3Z4GXPTR8FHAF3XX7E"></a>

### Teach agents the zban workflow

| Type | Requirement |
| --- | --- |
| ID | REQ-AGENT-GUIDE |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |
| Mitigates | [RISK-SESSION-ABOVE-PROJECT](decisions.mara.md#01M772MFTG88ME51FKVXTNF540) |

Inside a project, `prime` and MCP instructions start with `# zban workflow` and teach
the same workflow using their own operation names. The guide lists the current
vocabulary and issue operations. Outside a project, `prime` prints nothing and MCP
sends a short note.

---

<a id="01M777QQGMEKBF23H6FN17YY39"></a>

### Hand off unfinished work through the issue

| Type | Requirement |
| --- | --- |
| ID | REQ-HANDOFF |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

A handoff occupies one `## Handoff` section, optionally timestamped, up to the next
level 1 or 2 heading. Headings are those of GitHub Flavored Markdown, underlined ones
included, outside lists, quotes, code blocks and HTML. An explicit update replaces or removes it
without changing unrelated text. Reject multiple sections or a note that would read
back differently. Show the note and time on `show` and the time on `list`. Never
include notes in the guide.
