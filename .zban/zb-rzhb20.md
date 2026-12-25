---
title: Cache Mara's grammars in CI
status: in-progress
type: task
created_at: 2026-12-25T17:12:45Z
---

"Docs validation" downloads Mara's Rust and YAML grammars from GitHub on every run. On 2026-12-25 GitHub answered 503 twice in a row for #113, for a different file each time. The check is required, so such an outage blocks every merge.

Keep `~/.cache/mara` between runs with `actions/cache`. `mara code add` stays: it downloads what the cache lacks and replaces files that do not match the checksums pinned in `.mara/config.toml`.

## Done when

- [ ] The job restores the grammars before `mara code add` and saves them after a successful run.
- [ ] A changed pin or Mara version still starts from the previous cache.
- [ ] With the cached files, `mara code add` and `mara project validate` pass without a network, and a damaged cached file is not used.
- [ ] A second run of the job on the pull request restores the cache and reports both grammars as cached.
