---
title: Random sessions differ when random IDs sort differently
status: todo
type: bug
priority: low
discovered_from: zb-cfw6j5
created_at: 2026-12-27T10:16:02Z
---

`reference/sessions.mjs` rarely reports a difference that is none. An error that lists several new issues sorts them by ID. IDs are random, so the Rust version and zban can name them in another order.

Seen once in about 400 sessions: `<zb new 2> is referenced by <zb new 1>, <zb new 3>` against `<zb new 3>, <zb new 1>`. A second run of the same seeds passes.

## Tasks

- [ ] Compare lists of generated IDs in messages without their order.
- [ ] The same seeds pass ten times in a row.
