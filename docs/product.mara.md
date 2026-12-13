# What zban is

zban keeps your backlog in Markdown files under `.zban/`. Edit them with a
text editor, the [CLI](cli.mara.md), or an [MCP client](mcp.mara.md).
Commit issue changes with the code. Each branch has its own backlog.

## What zban deliberately does not do

zban never runs Git or agents, manages worktrees, or claims work across
checkouts. It has no server-side state, custom fields, or project-specific
workflows. See the [scope decision](decisions.mara.md#01M764FJ3ZAAC9D0V2C1WQY9CB).

## Goals

---

<a id="01M764FJ3Z3R4W2ZGMT5P434J0"></a>

### Keep issue tracking in the repository

| Type | Goal |
| --- | --- |
| ID | GOAL-REPO-ISSUES |
| Status | Accepted |

A checkout carries the backlog. People can read, review, branch, and merge issues
with the code without an account or service.

---

<a id="01M764FJ3Z3VPB3JGPG1P94AXW"></a>

### Let coding agents manage their own work

| Type | Goal |
| --- | --- |
| ID | GOAL-AGENT-WORKFLOW |
| Status | Accepted |

An agent can find work, record progress, and resume a task in a new session using
only the checkout and zban's guide.

---

<a id="01M764FJ3Z3P69KAH9C5ZFPZWD"></a>

### Stay understandable and predictable

| Type | Goal |
| --- | --- |
| ID | GOAL-SMALL-TOOL |
| Status | Accepted |

One person can understand the tool. Keep the vocabulary fixed, the command set short,
and the state visible in files. Add a capability only for a demonstrated need.
