---
title: Removing a self-related link writes, then fails with conflict
status: todo
type: bug
priority: deferred
tags:
  - deferred
  - backlog
discovered_from: zb-q9hg97
created_at: 2026-11-30T18:25:11Z
---

A hand-edited issue file can list its own ID under `related`; the tools refuse to write such a link, and `zban check` reports it. `zban update A --remove-related A` on such an issue removes the link from A and writes A, then `Graph::remove_related` (`src/relations.rs`) also returns A as the other issue that stores the link, so `update` (`src/operations.rs`) saves A a second time from the state loaded before the first write, and the request fails with `conflict` although the link is gone.

Reproduce: a project with `.zban/zb-aaaaaa.md` holding `related: [zb-aaaaaa]`, then `zban --json update zb-aaaaaa --remove-related zb-aaaaaa`: exit 1, `conflict`, and the file no longer holds the link.

Found while working on zb-q9hg97. Exotic: it needs a hand edit that the tools refuse.

- [ ] Make the removal of a link to the issue itself write once and succeed (`DES-ISSUE-FILE`, `REQ-DAMAGED-DATA`), with a test through the real binary and the MCP server

Note from the orchestrator of milestone zb-ybvth5, 2026-12-01: zb-28k32g (pull request #82) changed `Graph::remove_related` so that the removal of a link to the issue itself goes into that issue's own change, and the request now writes once and succeeds. `tests/two_file_update.rs` covers it through the real binary, with and without another edit. What is left of this issue is the test through the MCP server.
