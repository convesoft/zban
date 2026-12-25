---
title: Index workflows with Mara's YAML grammar
status: done
type: task
created_at: 2026-12-25T15:04:10Z
closed_at: 2026-12-25T15:04:23Z
---

Mara reads the `@mara` markers in `.github/workflows/` as plain comments, so their links name no step. Its YAML grammar attaches each marker to the job or named step below it.

## Done when

- [x] Replace `[code.languages.ci]` with the `yaml` language, limited to the workflows.
- [x] CI and the setup docs fetch the grammar.
- [x] All seven workflow markers name their step and no link is lost.

## Summary of Changes

Replaced the comment-only `ci` language with `yaml` 0.7.2, still limited to `.github/workflows/*.yml`. CI, `README.md` and `.mara/README.md` now fetch both grammars.

The enforcement-links query returned 303 links before and after. All seven workflow markers name their step and the other links are identical.

Ruled out: the default YAML globs, which would also index files that carry no markers, and the JavaScript and shell grammars, because no such file has a marker.

cargo fmt, Clippy, cargo test, zban check and Mara validation passed. CI on the pull request covers fetching the grammar on a fresh runner.
