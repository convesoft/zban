---
title: Write issues from TypeScript through the bindings
status: draft
type: feature
discovered_from: zb-9h7qc5
created_at: 2026-12-29T20:34:08Z
---

The TypeScript bindings only read (`REQ-TYPESCRIPT-READS`, `ADR-TYPESCRIPT-BINDINGS`). The zban tracker in araketski/t3code starts with reads (t3f-8b9rk2). When it needs to create issues or change them, add functions that run `zban create` and `zban update` with `--json`.

## Before starting

- [ ] A program needs the writes. Name it here.
- [ ] Update the requirement and the decision in Mara, which exclude writes now.

## Tasks

- [ ] Add typed functions for `create` and `update`. The output is one issue without `body` and `handoff`, which the schema of the bindings lacks.
- [ ] Say what a caller must do after `conflict` and after an `io` error that lists applied changes. A stopped call may have written already.

## Done when

- [ ] Tests against the real program cover a change, `conflict`, and an update that is refused.
