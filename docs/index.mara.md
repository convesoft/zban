# zban documentation

Start with [what zban is](product.mara.md) for the goals and limits of the tool.

| Page | Use it to |
| --- | --- |
| [Issues](issues.mara.md) | Edit issue files, interpret readiness, and repair the backlog |
| [Command line](cli.mara.md) | Run commands and interpret JSON results and errors |
| [MCP server](mcp.mara.md) | Configure a client and select a project for each tool call |
| [Using zban with agents](agents.mara.md) | Load the workflow guide and hand off work |
| [Decisions and risks](decisions.mara.md) | Understand the tradeoffs and known limits |
| [Port to Blood](blood-port.mara.md) | Judge the draft decisions of the trial port |

Topic pages put user guidance first. The tables identify goals (`GOAL`),
requirements (`REQ`), decisions (`ADR`), and risks (`RISK`). `Accepted` means
the project agrees with the item. Run `pnpm mara query view enforcement-map`
in the repository to find linked checks. Run those checks for current results.
