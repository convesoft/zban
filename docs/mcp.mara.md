# MCP server

`zban mcp` serves zban to MCP clients over stdio. It provides the same operations
as the [command line](cli.mara.md) and tells the client how to use them.

## Setup

One server can serve every project, so you can configure it once for your user.

Claude Code, for all projects:

```sh
claude mcp add --scope user zban -- zban mcp
```

or for one project, in its `.mcp.json`:

```json
{
  "mcpServers": {
    "zban": { "command": "zban", "args": ["mcp"] }
  }
}
```

Or without a global `zban` binary on `PATH`, via `npx`. `--allow-scripts` lets the install
script of zban run, which puts the program in place:

```json
{
  "mcpServers": {
    "zban": { "command": "npx", "args": ["-y", "--allow-scripts=@convesoft/zban", "@convesoft/zban", "mcp"] }
  }
}
```

Without this option, npm 12 blocks the script, and the server ends at once with the status 127
and a text on how to allow it. `npx` then keeps the blocked copy, also after you add the
option. Delete it with `rm -rf "$(npm config get cache)/_npx"`, which only empties the cache of
`npx`. If your npm settings have `ignore-scripts=true`, also add `"--ignore-scripts=false"`
before `"@convesoft/zban"`.

Codex, in `~/.codex/config.toml`:

```toml
[mcp_servers.zban]
command = "zban"
args = ["mcp"]
```

## Tools

Use `list_issues`, `show_issues`, `create_issue`, `update_issue`,
`delete_issue`, and `check_issues` for the corresponding
[commands](cli.mara.md). Replace hyphens with underscores in option names.
Pass a list for a repeatable option and `true` for a flag. Use `tags`
for `--tag` and `not_tags` for `--not-tag`.

| Command line | MCP tool call |
| --- | --- |
| `zban list --status todo --status in-progress --ready` | `list_issues {"status": ["todo", "in-progress"], "ready": true}` |
| `zban list --tag cli --tag storage` | `list_issues {"tags": ["cli", "storage"]}` |
| `zban list --ready --not-tag maintainer` | `list_issues {"ready": true, "not_tags": ["maintainer"]}` |
| `zban list --all --search frontmatter` | `list_issues {"all": true, "search": "frontmatter"}` |
| `zban update zb-n938cw --add-tag cli --no-parent` | `update_issue {"id": "zb-n938cw", "add_tag": ["cli"], "no_parent": true}` |

For a nonempty `search`, `list_issues` returns the first body match as an
[`excerpt`](cli.mara.md#json-results) in both structured content and text.
Title-only matches and blank first matching lines omit `excerpt`.

Use `title` for creation, `ids` for show, and `id` for update and deletion.
Initialize a new project with `zban init` in the shell. A check with
findings returns a result even when some findings are errors.

## Choosing the project

Pass your absolute working directory as `directory` on each call,
especially in a worktree. zban searches upward for the nearest project.
Without `directory`, the search starts at the server's `-C` directory or
its working directory. A server started outside a project can still
serve calls with `directory`. Otherwise it reports `project_not_found`.

The server chooses the [agent guide](agents.mara.md#setup) at startup.
Starting outside a project gives the client only a short note. Passing
`directory` later selects the project for that call without changing
the startup instructions.

## Requirements

---

<a id="01M764FJ3ZY1HWBNVEGEVYMDFR"></a>

### Serve zban over MCP

| Type | Requirement |
| --- | --- |
| ID | REQ-MCP-STDIO |
| Status | Accepted |
| Enforcement | behavioral |
| Contributes to | [GOAL-AGENT-WORKFLOW](product.mara.md#01M764FJ3Z3VPB3JGPG1P94AXW) |

Serve the six issue tools over stdio. Resolve each call against its absolute
`directory`, then the server's `-C` or working directory if omitted. Reject relative
paths. Return the CLI JSON as structured content and text. Mark operation failures as
tool errors.
