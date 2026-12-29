# TypeScript

The npm package `@convesoft/zban` exports typed functions that read issues. They run
the `zban` program with `--json` and check its output, so your code parses nothing
itself. They only read.

```ts
import { getIssue, getIssues, listIssues } from "@convesoft/zban";

const directory = "/home/me/project";
const page = await listIssues({ directory, search: "frontmatter", limit: 20 });
const next = page.nextCursor && (await listIssues({ directory, search: "frontmatter", limit: 20, cursor: page.nextCursor }));
const issue = await getIssue({ directory, key: "zb-n938cw" });
const { issues } = await getIssues({ directory, keys: ["zb-n938cw", "zb-2b3mf7"] });
```

| Function | Returns |
| --- | --- |
| `listIssues` | A page of issues, newest first, and the cursor of the next page or `null`. Lists open issues unless `status` names others |
| `getIssue` | One issue with its body, its handoff note and the issues that refer to it |
| `getIssues` | The issues with the given keys, without their bodies, in the order of the keys. Leaves out a key that names no readable issue |

Issues have the [JSON fields](cli.mara.md#json-results) of the command line, and two
more. `state` is `open` or `closed`, and `url` names the issue in a link. zban records
when an issue was created and closed, but not when it last changed.

`directory` is a folder in the project. As on the command line, zban searches upward from
there for `.zban/`. Every function also takes a `signal` to stop the program.

## Keys and links

- `isIssueKey(text)` tells whether a text has the form of a zban key. Keys are in lower
  case, so `ENG-123` of another tracker never matches. In prose, a word such as `re-create`
  also has this form. Pass the candidates to `getIssues` to find the real ones.
- `issueUrl({ directory, key })` writes a link such as `zban:///home/me/project/zb-n938cw`.
  `parseIssueUrl(url)` reads it, and returns `null` for any other URL. `directory` must be the
  absolute path of the folder that holds `.zban/`, without `.` or `..`.
- A link names the folder that holds `.zban/`, not the file, so closing an issue does not
  change it. Another worktree or machine has another folder and so another link.
- `stateOf(status)`, `OPEN_STATUSES` and `CLOSED_STATUSES` map each status to `open` or
  `closed`.

## Errors

A failure is a `ZbanError`. Its `code` is one of the [error codes](cli.mara.md#errors) of
the command line or one of these:

| Code | Meaning |
| --- | --- |
| `unavailable` | The program did not start or gave no answer. The message says why, such as an install script that was not allowed |
| `invalid_output` | The program answered in a form that these functions do not know, as another version might |

## The program

The functions run the program of their own package, which has the same version. Your package
manager must [allow its install script](../README.md#npm). Set `bin` to run another one:
`"zban"` for the one on `PATH`, or an absolute path. Do so too when you bundle your code,
because the functions then no longer find their package.

The package does not install on Windows, where zban does not run.

`schemas` holds the JSON Schema of the output of `list` and `show`, for a check in another
library.

## Requirements

---

<a id="01MB1QXDJG74EDWS6A8GEJ164X"></a>

### Read issues from TypeScript

| Type | Requirement |
| --- | --- |
| ID | REQ-TYPESCRIPT-READS |
| Status | Accepted |
| Enforcement | Behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

The npm package `@convesoft/zban` exports typed functions that list issues, show one issue and return many issues by key in one run of the program. They only read.

A listing takes a search text, statuses, a limit and a cursor. It is ordered by creation time, newest first. Following the cursors gives every issue that matches all the time exactly once, also when other issues are created, closed or deleted between pages. A lookup by keys leaves out every key without a readable issue instead of failing.

Each issue has the documented [JSON fields](cli.mara.md#json-results), its state `open` or `closed`, and its link. The types come from one schema, and output that does not fit it is an error and never a wrong value. Fields that the schema does not know are allowed.

A failure has a stable code: that of the program, `unavailable` if the program gave no answer, or `invalid_output`.

---

<a id="01MB1QXDM1275S0MP6SNE1AN1Y"></a>

### Recognise zban keys and link to issues

| Type | Requirement |
| --- | --- |
| ID | REQ-ISSUE-LINKS |
| Status | Accepted |
| Enforcement | Behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |

The npm package tells the form of a zban key from the keys of other trackers, without access to a project. Every ID that zban can create matches.

An issue link is `zban://`, the absolute path of the folder that holds `.zban/` with each part percent-encoded, `/` and the key. Reading a link gives back the same folder and key. A folder that is not absolute or has a part `.` or `..` has no link, and neither has a text that is no key. Any other URL is no issue link. Closing or reopening an issue does not change its link.

## Decisions

---

<a id="01MB1QXDNEWAZ05986T1E31CNH"></a>

### Ship the TypeScript bindings in the main npm package

| Type | Decision |
| --- | --- |
| ID | ADR-TYPESCRIPT-BINDINGS |
| Status | Accepted |
| Enforcement | Behavioral |
| Contributes to | [GOAL-REPO-ISSUES](product.mara.md#01M764FJ3Z3R4W2ZGMT5P434J0) |
| Justifies | [REQ-TYPESCRIPT-READS](#01MB1QXDJG74EDWS6A8GEJ164X) |
| Justifies | [REQ-ISSUE-LINKS](#01MB1QXDM1275S0MP6SNE1AN1Y) |

Export the bindings from `@convesoft/zban` itself. The T3 Code tracker needs to read issues (t3f-8b9rk2 in araketski/t3code), and other programs would otherwise each write a parser for `--json`. In one package, the program, the types and the schema always have the same version, and a release stays one set of files.

Run the program of the package with `--json` for each call. It keeps one implementation of the file format, and no state that can go stale. Run it through `bin/zban`, so a blocked install script fails with its own message ([ADR-NPM-DISTRIBUTION](decisions.mara.md#01M81JCJFBWY36PNAJD0Y3B125)). Sort and cut pages in the bindings, because the program reads every issue for each listing anyway, and an option for pages would be one more rule for agents to learn.

Write one TypeScript file in `npm/` without runtime dependencies. One constant holds the JSON Schema of the output. The types are derived from it, and the bindings check the output with it. `tsc` compiles the file for a release. The tests run with Vitest against the real program, because Mara reads its results. They are the only tests of the repository that need Node.

Accept that the package does not install on Windows, where zban does not run, and that code bundled into one file must name the program.

Out of scope: writes, a watcher and an update time, which zban does not record.

- Rejected: a second npm package for the bindings. Its version could differ from that of the program, and it could install on Windows but do nothing there.
- Rejected: reading `.zban/` in TypeScript, which is a second implementation of the file format.
- Rejected: `zban mcp` as the source, which needs a client library and a process that someone must stop.
- Rejected: `file:` links, because closing an issue moves its file.
