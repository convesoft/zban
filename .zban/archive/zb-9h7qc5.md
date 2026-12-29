---
title: Read issues from TypeScript through typed bindings
status: done
type: feature
priority: high
created_at: 2026-12-29T20:28:20Z
closed_at: 2026-12-29T20:34:27Z
---

TypeScript programs that read zban issues should not each parse `zban --json` themselves. The first one is the zban tracker package in araketski/t3code (issue t3f-8b9rk2 there). zban owns typed bindings and releases them with the program. Reads only.

The consumer needs to list issues (search, status filter, limit, cursor), show one with its body, get summaries for many keys in one call, recognise a zban key, name an issue in a link by project folder and key, and map each status to open or closed.

## Tasks

- [x] Record the requirements and the decision in Mara before writing code.
- [x] Write the bindings with tests against the real program.
- [x] Pack them into `@convesoft/zban` and check the packed files.
- [x] Record the contract here, with a note for t3f-8b9rk2.

## Done when

- [x] `dev checks` passes and runs the tests of the bindings.
- [x] Packed files install, and the bindings in them read a project with the packed program.

## Contract

`import { ... } from "@convesoft/zban"`. The guide is `docs/typescript.mara.md`, which the npm package holds too. The contract is `REQ-TYPESCRIPT-READS` and `REQ-ISSUE-LINKS`, and the reasons are in `ADR-TYPESCRIPT-BINDINGS`.

| Need | Export |
| --- | --- |
| List with search, statuses, limit and cursor | `listIssues({ directory, search?, status?, limit?, cursor? })` gives `{ issues, nextCursor, warnings }`, newest first |
| Show one with its body | `getIssue({ directory, key })` |
| Summaries for many keys in one call | `getIssues({ directory, keys })` gives `{ issues, warnings }` and leaves out keys without a readable issue |
| Recognise a key | `isIssueKey`, `ISSUE_KEY_PATTERN` |
| Name an issue in a link | `issueUrl({ directory, key })` gives `zban:///folder/key`, and `parseIssueUrl(url)` reads it. Each issue also has it as `url` |
| Open or closed | `state` on each issue, `stateOf`, `OPEN_STATUSES`, `CLOSED_STATUSES` |
| Failures | `ZbanError` with `code`. `unavailable` fits `missing-tool` of the tracker interface, and `not_found` fits `not-found` |
| Schema of the output | `schemas` |

Each function also takes `bin` and `signal`.

## For t3f-8b9rk2

The issue t3f-8b9rk2 in araketski/t3code can use these bindings instead of a parser of its own, from 2.0.0-rc.7, which is on npm under `next`. What its tracker package has to decide itself:

- zban records no update time. `IssueSummary.updatedAt` there needs a value, such as `closed_at ?? created_at`. Pages are ordered by creation, also when the interface asks for `updated`.
- `labels` there means every one of the labels. `listIssues` has no filter for tags.
- Links there are compared in lower case, but folder names can differ only in case. Do not change the case of `directory`.
- The package does not install on Windows. Declare it as an optional dependency and load it with `import()`.
- pnpm must allow the install script of `@convesoft/zban` (`allowBuilds`), and npm with `allowScripts` in `package.json`. Otherwise, and in a bundled server, set `bin`.

## Summary of Changes

- `npm/index.mts` holds the bindings, without runtime dependencies. One schema constant gives the types and checks the output. `npm/index.test.mts` has 20 tests, which run against the real program.
- `dev.toml` packs `npm/` into `@convesoft/zban`, `release.yml` compiles it and reads an issue with the installed package, and `ci.yml` runs the tests. `dev checks` judges their results by contract.
- `dev checks` passed: 322 test results, 36 contracts, 0 problems. `scripts/lint-workflows.sh` passed.
- `dev npm pack` packed the five packages in a scratch copy, with the programs of 2.0.0-rc.6 from npm. After `npm install` of these files, the bindings read an issue with the packed program. With the install script blocked, they fail with `unavailable` and the text on how to allow it. The packed types compile with the module resolutions `NodeNext` and `Bundler`.
- Twelve faults put into the bindings one at a time each made a test fail.
- Not run: the changed `release.yml`, which runs in the dry run of the next release, and anything on macOS.

Writes are a follow-up (zb-04xrma).

Tried and ruled out: a second npm package, whose version could differ from the program; a client object, because the consumer passes a folder with each call; `zban show` for many keys, because one unknown key fails the whole call; `file:` links, because closing an issue moves its file.
