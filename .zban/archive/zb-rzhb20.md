---
title: Cache Mara's grammars in CI
status: done
type: task
created_at: 2026-12-25T17:12:45Z
closed_at: 2026-12-25T17:16:07Z
---

"Docs validation" downloads Mara's Rust and YAML grammars from GitHub on every run. On 2026-12-25 GitHub answered 503 twice in a row for #113, for a different file each time. The check is required, so such an outage blocks every merge.

Keep `~/.cache/mara` between runs with `actions/cache`. `mara code add` stays: it downloads what the cache lacks and replaces files that do not match the checksums pinned in `.mara/config.toml`.

## Done when

- [x] The job restores the grammars before `mara code add` and saves them after a successful run.
- [x] A changed pin or Mara version still starts from the previous cache.
- [x] With the cached files, `mara code add` and `mara project validate` pass without a network, and a damaged cached file is not used.
- [x] A second run of the job on the pull request restores the cache and reports both grammars as cached.

## Summary of Changes

- `ci.yml` keeps `~/.cache/mara` with `actions/cache`, keyed on `.mara/config.toml` and `pnpm-lock.yaml`. A changed key starts from the previous cache.
- Locally, with a filled cache and no network, `mara code add` for both languages and `mara project validate` passed. After a change to a grammar, a tag query or the test query, Mara rejected the file and tried to download it again.
- On #114, the first run saved the cache. The second restored it and reported both grammars as already cached.
- Ruled out: skipping `mara code add` on a cache hit. It repairs a damaged or partial cache and needs no network otherwise.
- Not covered: a run without any cache still needs the download, for example after GitHub evicts it.
- Checks run: `cargo test --locked` (234 tests), `pnpm run check`, `pnpm run check:assumptions` and actionlint on `ci.yml`, all passing.
