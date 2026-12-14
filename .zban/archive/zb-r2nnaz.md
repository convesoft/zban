---
title: Review the decisions made in 1.0.0-rc.1
status: done
type: task
tags:
  - maintainer
related:
  - zb-v90b0k
created_at: 2026-11-22T12:59:51Z
closed_at: 2026-12-14T20:08:13Z
---

The maintainer delegated the review of milestone zb-v90b0k. The original decision list follows.

## Decisions

Milestone:

- The milestone ships as `1.0.0-rc.1` under the npm dist-tag `next` instead of `0.2.0`: the maintainer decided this on 2026-11-22, because the v1 specification is implemented and no further enhancements are queued. It rests on `ADR-NPM-DISTRIBUTION` (the version comes from `Cargo.toml`, bumped with `pnpm nx release version <version>` in a release pull request). Undo: bump to `0.2.0` instead and rename zb-v90b0k back.

zb-a76tqw, success line of `zban check` (pull request #49):

- `No problems found.` is printed only when there are no findings at all; a check that finds only warnings prints the warnings alone. Rests on `REQ-CHECK`. Undo: print the line whenever there are no errors, in `findings` in `src/cli/human.rs`.
- A `check --fix` that repairs every finding prints the line. See `REQ-CHECK` for the findings left after a repair. Undo: suppress the line after `--fix`.

zb-banzx5, `draft` ancestors hold back descendants (pull request #53):

- `ancestor_draft:<id>` reasons come after the reasons 0.1.0 already reported, one per `draft` ancestor, nearest first. Rests on `REQ-READY`, `ADR-DRAFT-HOLDS-DESCENDANTS`. Undo: reorder in `Graph::not_ready` in `src/relations.rs`.
- An ancestor's status `in-progress` still holds nothing back by itself. Rests on `ADR-DRAFT-HOLDS-DESCENDANTS`. Undo: nothing to undo, this is the 0.1.0 behaviour.
- To stay inside the rc.1 MCP character budget (3,787 of 3,800 characters used), the guide lost "An epic groups other issues." and the explanation in brackets after `discovered_from`; other sections say the same. Undo: restore the phrases in `src/guide.md` and cut elsewhere or raise the budget.
- The pull request title is marked breaking (`feat!`), because the change reverses the documented rule that a `draft` parent does not hold its children back. Decided by the orchestrator. It affects only the changelog.

zb-q3z2gz, docs bundled in `@convesoft/zban` (pull request #50):

- The whole `docs/` folder is copied, not a fixed list of pages. Rests on `ADR-NPM-DISTRIBUTION`. Undo: list the pages in `scripts/package-npm.mjs`.
- No separate pointer file; one sentence in `README.md` points to the bundled pages. Rests on `ADR-NPM-DISTRIBUTION`. Undo: add a pointer file to the package.
- Accepted limits: relative links that leave `docs/` do not resolve inside the package; the README in the platform packages and release archives links to a `docs/` folder they do not carry; the main package grows from about 21 kB to about 133 kB unpacked. Rests on `ADR-NPM-DISTRIBUTION`. Undo: rewrite the links when packing, or ship the pages in the archives too.
- A pull request that changes only the pages does not run the release workflow. Rests on `ADR-NPM-DISTRIBUTION`. Undo: add `docs/**` to the workflow's pull-request paths.
- The release workflow's check lists every entry of `docs/` that is not a directory, so a symlinked page, which `npm pack` leaves out, fails the release by name. Decided by the orchestrator from a review finding. Undo: go back to `find docs -type f` in `.github/workflows/release.yml`.

zb-y2kwfz, `child_counts` (pull request #54):

- The children counted are exactly those in `show`'s `children`, and a child counts as closed when it is `done` or `cancelled`, archived or not. Rests on `REQ-JSON-OUTPUT`, `REQ-CLOSE-CHECKLIST`. Undo: change `Graph::new` in `src/relations.rs`.
- Human output is `children 2/7 closed` on a `list` line, after `[checked/total]` and before the handoff age, and `child_counts: 2/7 closed` in `show`; the agent guide does not mention the field. Undo by changing `src/cli/human.rs`.
- A child whose file is unreadable or whose ID names two files is left out of `child_counts`, as it is from `children`, while closing the parent still counts it as open. So in a damaged project the counts can read 1/1 closed while the close fails with `open_children`. The reviewer rated this a blocking mismatch; the orchestrator decided to keep the code and document the limit. Rests on `REQ-DAMAGED-DATA` (an ambiguous ID is not resolved by guessing) and `REQ-CLOSE-CHECKLIST`. Undo: count such a child as open in `Graph::new`, so that `closed == total` always means the parent can close, at the cost that `total` no longer equals the length of `children`.

zb-wbm14r, MCP `tag` renamed to `tags` (pull request #55):

- Only `create_issue` and `list_issues` are renamed, as the issue says; `update_issue` keeps `add_tag` and `remove_tag`. See the tool list in `docs/mcp.mara.md`. Undo: rename those two as well, which is another breaking change.
- The rename left guide tests unchanged. The team recorded no separate decision for it. Undo: add an ADR.
- The guide's parameter table can give a parameter a command-line option name that differs from its MCP name (`Param::option` in `src/guide.rs`). See `REQ-AGENT-GUIDE`. Undo: none needed unless the CLI option is renamed to `--tags`.

zb-35d4qp, hint in `not_found` messages (pull request #56):

- Only an ID in this project's format, with its prefix, that names no issue gets the hint; any other value, including an ID with another project's prefix, keeps the message showing the ID format, and `invalid_reference` is unchanged. Rests on `REQ-JSON-OUTPUT`, `REQ-NO-GIT`. Undo: add the hint to `named` in `src/operations.rs` as well.

zb-esx9nv, `--not-tag` / `not_tags` (pull request #57):

- An issue that carries both a wanted and an excluded tag is left out: the exclusion wins over `--tag`/`tags` and every other filter. Rests on `REQ-LIST-FILTERS`. Undo: change the filter in `list` in `src/operations.rs`.
- A valid tag that no issue carries is accepted and excludes nothing. Rests on `REQ-LIST-FILTERS`. Undo: refuse unknown tags, which would need a list of known tags.
- The MCP rendering of the agent guide does not mention `not_tags` (it stays at 3,787 of 3,800 characters); the tool schema describes it, and the CLI guide's synopsis shows `[--not-tag T]...`. See `REQ-AGENT-GUIDE`. Undo: add it to `src/guide.md` and cut something else.
- Confirmed by the maintainer on 2026-11-22 (zb-q6q2fz): a value that is not a valid tag fails with `invalid_value` in `--tag`/`tags` as well as in `--not-tag`/`not_tags`, where 0.1.0 returned an empty list for `--tag`. The worker decided it and the orchestrator let it stand, because status, type and priority already refuse unknown values. Rests on `REQ-LIST-FILTERS`. Undo: drop the `check_tag` call for `tags` in `list`, revise the filter requirement and remove the `--tag` rows from the tests.

## Questions put to the maintainer

- zb-q6q2fz: should `list --tag` refuse invalid tag values, as `--not-tag` does (zb-esx9nv, pull request #57)? Answered on 2026-11-22: yes, refuse them in both filters, as pull request #57 does. No change is needed.

## Done when

- [x] Review all 23 decisions on the maintainer's behalf, accept the existing choices and later fixes, and flag anything that still needs the maintainer's decision.

## Summary of Changes

I reviewed all 23 entries on the maintainer's behalf against the rc.1 tag and e78c9a8. I accept the choices and later fixes. No reversal or maintainer decision remains.

- Keep `1.0.0-rc.1` on `next` and bundle the full docs only in the main npm package. The README pointer, link limits and release checks still fit ADR-NPM-DISTRIBUTION. The size estimate dates to the decision. The tarball path fix in #62 and shared publish checks in #94 preserve that policy.
- Keep the success line only for a clean check, including after repairs. Reading both sets of files under one lock in #66 preserves REQ-CHECK. Draft ancestors still block work nearest first, after the other reasons. An in-progress ancestor alone does not. The breaking change in #53 matches REQ-READY and ADR-DRAFT-HOLDS-DESCENDANTS.
- Keep direct-child counts and their display. Since zb-q9hg97, counts exclude the issue itself and updates report the written state. An unreadable child alone cannot block closure. A readable open copy of an ambiguous child can, even when counts show all children closed. This matches REQ-JSON-OUTPUT, REQ-DAMAGED-DATA and REQ-CLOSE-CHECKLIST.
- Keep MCP `tags` for create and list, `add_tag` and `remove_tag` for updates, and CLI `--tag`. In #55 the guide snapshots stayed unchanged, but the parity test changed to map `tags` to `--tag`. The revised recovery guidance in #98 still fits the 3,800-character budget. The MCP schema covers `not_tags` and the CLI guide shows `--not-tag` (REQ-AGENT-GUIDE).
- Keep the branch hint for missing IDs in this project's format without querying Git (REQ-NO-GIT). Exclusion wins, absent valid tags exclude nothing, and both filters reject invalid tags per zb-q6q2fz and REQ-LIST-FILTERS. The same validation now covers `--remove-tag` in #75.

Local `npm pack --offline` checks matched every bundled page to its source at both revisions. A CLI check confirmed that a parent with only an unreadable child can close. `pnpm mara --no-daemon schema validate`, `pnpm mara --no-daemon project validate`, `zban check`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` all passed (224 tests).
