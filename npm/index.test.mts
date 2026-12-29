import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { afterEach, beforeEach, expect, expectTypeOf, test } from "vitest";
import {
  CLOSED_STATUSES, getIssue, getIssues, ISSUE_KEY_PATTERN, isIssueKey, issueUrl, listIssues, OPEN_STATUSES,
  parseIssueUrl, schemas, stateOf, type IssueDetail, type IssueSummary,
} from "./index.mts";

const bin = process.env["ZBAN_BIN"] ?? "";
let root: string;
let directory: string;

beforeEach(() => {
  if (!path.isAbsolute(bin)) throw new Error("ZBAN_BIN names no zban to test: run scripts/test-bindings.sh");
  root = realpathSync(mkdtempSync(path.join(tmpdir(), "zban bindings #")));
  directory = root;
  zban("init", "--prefix", "web");
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

function zban(...args: string[]): string {
  return execFileSync(bin, args, { cwd: directory, encoding: "utf8" });
}
function create(title: string, ...args: string[]): string {
  return JSON.parse(zban("--json", "create", title, ...args)).id;
}
/** Writes an issue file, for a creation time that `zban create` cannot give. */
function write(key: string, createdAt: string, title = key): void {
  const text = `---\ntitle: ${title}\nstatus: todo\ntype: task\ncreated_at: ${createdAt}\n---\n`;
  writeFileSync(path.join(directory, ".zban", `${key}.md`), text);
}
/** An executable that prints `output` and exits with `status`. */
function fakeProgram(output: string, status: number): string {
  const file = path.join(directory, "fake");
  writeFileSync(path.join(directory, "output"), output);
  writeFileSync(file, `#!/bin/sh\ncat "$(dirname "$0")/output"\necho "a reason" >&2\nexit ${status}\n`);
  chmodSync(file, 0o755);
  return file;
}
const keys = (page: { readonly issues: readonly IssueSummary[] }) => page.issues.map((issue) => issue.id);

/** The fields in `value` that `schema` does not declare. */
function undeclared(schema: any, value: any, at = ""): string[] {
  if (schema.anyOf) return value === null ? [] : undeclared(schema.anyOf[0], value, at);
  if (schema.type === "array") return value.flatMap((item: unknown) => undeclared(schema.items, item, `${at}[]`));
  if (schema.type !== "object") return [];
  return Object.entries(value).flatMap(([name, field]) =>
    name in schema.properties ? undeclared(schema.properties[name], field, `${at}.${name}`) : [`${at}.${name}`]);
}

// @mara verifies REQ-TYPESCRIPT-READS
test("the schema declares every field that zban prints", () => {
  const parent = create("Parent", "--type", "epic");
  const blocker = create("Blocker", "--discovered-from", parent);
  const key = create("Find me", "--body", "- [ ] needle", "--parent", parent, "--blocked-by", blocker, "--related", blocker, "--tag", "a");
  zban("update", key, "--handoff", "Go on here.");
  writeFileSync(path.join(directory, ".zban", "web-aaaaaa.md"), "broken");

  const list = JSON.parse(zban("--json", "list", "--search", "needle"));
  const show = JSON.parse(zban("--json", "show", key, blocker));
  expect(list.issues[0].excerpt.text).toBe("- [ ] needle");
  expect(show.issues[0].handoff.text).toContain("Go on here.");
  expect(list.warnings).toHaveLength(1);
  expect(undeclared(schemas.list, list)).toEqual([]);
  expect(undeclared(schemas.show, show)).toEqual([]);
});

// @mara verifies REQ-TYPESCRIPT-READS
test("a listing has the fields of zban, the state and the link", async () => {
  const key = create("Parse files", "--type", "bug", "--priority", "high", "--tag", "storage");
  const page = await listIssues({ directory, bin });
  const [printed] = JSON.parse(zban("--json", "list")).issues;
  expect(page).toEqual({
    issues: [{ ...printed, state: "open", url: issueUrl({ directory, key }) }],
    nextCursor: null,
    warnings: [],
  });
});

// @mara verifies REQ-TYPESCRIPT-READS
test("a listing filters by search and status, and lists open issues by default", async () => {
  const open = create("Read the NEEDLE");
  const closed = create("Other", "--body", "a needle", "--status", "done");
  const draft = create("Draft", "--status", "draft");
  expect(keys(await listIssues({ directory, bin })).sort()).toEqual([open, draft].sort());
  expect(keys(await listIssues({ directory, bin, search: "needle" }))).toEqual([open]);
  expect(keys(await listIssues({ directory, bin, search: "needle", status: CLOSED_STATUSES }))).toEqual([closed]);
  const all = await listIssues({ directory, bin, search: "needle", status: [...OPEN_STATUSES, ...CLOSED_STATUSES] });
  expect(keys(all).sort()).toEqual([open, closed].sort());
  expect(keys(await listIssues({ directory, bin, search: "--json" }))).toEqual([]);
});

// @mara verifies REQ-TYPESCRIPT-READS
test("pages go from new to old and give each issue once while others change", async () => {
  write("web-000001", "2026-01-01T00:00:00Z");
  write("web-000002", "2026-01-02T00:00:00Z");
  write("web-000003", "2026-01-02T00:00:00Z");
  write("web-000004", "2026-01-03T00:00:00Z");
  const first = await listIssues({ directory, bin, limit: 2 });
  expect(keys(first)).toEqual(["web-000004", "web-000003"]);

  // The issue that the cursor names closes, and a new one appears before it.
  zban("update", "web-000003", "--status", "done");
  write("web-000005", "2026-01-04T00:00:00Z");
  const second = await listIssues({ directory, bin, limit: 1, cursor: first.nextCursor ?? "" });
  expect(keys(second)).toEqual(["web-000002"]);
  const third = await listIssues({ directory, bin, limit: 1, cursor: second.nextCursor ?? "" });
  expect(keys(third)).toEqual(["web-000001"]);
  expect(third.nextCursor).toBeNull();
});

// @mara verifies REQ-TYPESCRIPT-READS
test("a wrong limit or cursor is a usage error", async () => {
  for (const limit of [0, -1, 1.5, Number.NaN]) {
    await expect(listIssues({ directory, bin, limit })).rejects.toMatchObject({ code: "usage" });
  }
  await expect(listIssues({ directory, bin, cursor: "2" })).rejects.toMatchObject({ code: "usage" });
});

// @mara verifies REQ-TYPESCRIPT-READS
test("one issue comes with its body and the issues that refer to it", async () => {
  const key = create("Parent", "--type", "epic", "--body", "Goal: ünïcode\n\n- [ ] Step");
  const child = create("Child", "--parent", key);
  const issue = await getIssue({ directory, bin, key: key.toUpperCase() });
  expect(issue).toMatchObject({ id: key, body: "Goal: ünïcode\n\n- [ ] Step\n", children: [child], state: "open" });
  expect(issue.url).toBe(issueUrl({ directory, key }));
  expectTypeOf<IssueDetail["body"]>().toEqualTypeOf<string>();
  expectTypeOf<IssueDetail["status"]>().toEqualTypeOf<"draft" | "todo" | "in-progress" | "done" | "cancelled">();
  expectTypeOf<IssueSummary["closed_at"]>().toEqualTypeOf<string | null>();
});

// @mara verifies REQ-TYPESCRIPT-READS
test("many keys give their issues in order, without those that cannot be read", async () => {
  const open = create("Open");
  const closed = create("Closed", "--status", "cancelled");
  writeFileSync(path.join(directory, ".zban", "web-aaaaaa.md"), "broken");
  const found = await getIssues({ directory, bin, keys: [closed, "web-aaaaaa", "ENG-123", open.toUpperCase(), closed] });
  expect(keys(found)).toEqual([closed, open]);
  expect(found.issues.map((issue) => issue.state)).toEqual(["closed", "open"]);
  expect(found.warnings).toMatchObject([{ path: path.join(directory, ".zban/web-aaaaaa.md") }]);
});

// @mara verifies REQ-TYPESCRIPT-READS
test("keys ignore the case of ASCII letters only, as zban does", async () => {
  write("web-00000k", "2026-01-01T00:00:00Z");
  expect(keys(await getIssues({ directory, bin, keys: ["WEB-00000K"] }))).toEqual(["web-00000k"]);
  expect(keys(await getIssues({ directory, bin, keys: ["web-00000\u212a"] }))).toEqual([]);
});

// @mara verifies REQ-TYPESCRIPT-READS
test("the folder means the same as on the command line", async () => {
  const outer = create("Outer");
  const other = path.join(root, "other");
  mkdirSync(path.join(other, "sub"), { recursive: true });
  directory = other;
  zban("init", "--prefix", "web");
  const inner = create("Inner");
  symlinkSync(path.join(other, "sub"), path.join(root, "link"));
  const { issues } = await listIssues({ directory: `${root}/link/..`, bin });
  expect(keys({ issues })).toEqual([inner]);
  expect(issues.map((issue) => parseIssueUrl(issue.url))).toEqual([{ directory: other, key: inner }]);

  mkdirSync(path.join(root, "-=x"));
  const before = process.cwd();
  process.chdir(root);
  try {
    for (const relative of ["", ".", "-=x"]) expect(keys(await listIssues({ directory: relative, bin })), relative).toEqual([outer]);
  } finally {
    process.chdir(before);
  }
});

// @mara verifies REQ-TYPESCRIPT-READS
test("a failure has the code of zban", async () => {
  await expect(getIssue({ directory, bin, key: "web-zzzzzz" })).rejects.toMatchObject({ name: "ZbanError", code: "not_found" });
  await expect(getIssue({ directory, bin, key: "--help" })).rejects.toMatchObject({ code: "not_found" });
  writeFileSync(path.join(directory, ".zban", "web-aaaaaa.md"), "broken");
  await expect(getIssue({ directory, bin, key: "web-aaaaaa" })).rejects.toMatchObject({ code: "unreadable" });
  rmSync(path.join(directory, ".zban"), { recursive: true });
  await expect(listIssues({ directory, bin })).rejects.toMatchObject({ code: "project_not_found" });
});

// @mara verifies REQ-TYPESCRIPT-READS
test("a program that gives no answer is unavailable", async () => {
  const missing = path.join(directory, "missing");
  await expect(listIssues({ directory, bin: missing })).rejects.toMatchObject({ code: "unavailable" });
  // The system refuses to start a program with these arguments.
  for (const search of ["a\0b", "x".repeat(3_000_000)]) {
    await expect(listIssues({ directory, bin, search })).rejects.toMatchObject({ name: "ZbanError", code: "unavailable" });
  }
  // What the command prints until its install script is allowed.
  await expect(listIssues({ directory, bin: fakeProgram("", 127) })).rejects.toMatchObject({ code: "unavailable", message: "a reason" });
});

// @mara verifies REQ-TYPESCRIPT-READS
test("output in another form is an error that names the place", async () => {
  create("One");
  const document = JSON.parse(zban("--json", "list"));
  document.issues[0].new_field = 1;
  expect((await listIssues({ directory, bin: fakeProgram(JSON.stringify(document), 0) })).issues).toHaveLength(1);
  document.issues[0].status = "waiting";
  await expect(listIssues({ directory, bin: fakeProgram(JSON.stringify(document), 0) })).rejects.toMatchObject({
    code: "invalid_output",
    message: expect.stringContaining("$.issues[0].status"),
  });
  delete document.issues[0].status;
  await expect(listIssues({ directory, bin: fakeProgram(JSON.stringify(document), 0) })).rejects.toMatchObject({ code: "invalid_output" });
  await expect(listIssues({ directory, bin: fakeProgram("Issues:", 0) })).rejects.toMatchObject({ code: "invalid_output" });
  const failure = JSON.stringify({ error: { code: "new_code", message: "?" } });
  await expect(listIssues({ directory, bin: fakeProgram(failure, 1) })).rejects.toMatchObject({ code: "invalid_output" });
});

// @mara verifies REQ-TYPESCRIPT-READS
test("a signal stops the call", async () => {
  await expect(listIssues({ directory, bin, signal: AbortSignal.abort() })).rejects.toMatchObject({ name: "AbortError" });
});

// @mara verifies REQ-TYPESCRIPT-READS
test("output of more than a megabyte arrives whole", async () => {
  const title = "x".repeat(1000);
  for (let i = 0; i < 1100; i++) write(`web-${String(i).padStart(6, "0")}`, "2026-01-01T00:00:00Z", title);
  expect((await listIssues({ directory, bin })).issues).toHaveLength(1100);
});

// @mara verifies REQ-TYPESCRIPT-READS
test("each status of zban is open or closed", () => {
  const states = [...OPEN_STATUSES, ...CLOSED_STATUSES].map((status) => [status, stateOf(status)]);
  expect(Object.fromEntries(states)).toEqual({ draft: "open", todo: "open", "in-progress": "open", done: "closed", cancelled: "closed" });
});

// @mara verifies REQ-ISSUE-LINKS
test("the key pattern accepts every ID of zban and no key of another tracker", () => {
  const source = readFileSync(new URL("../src/id.blood", import.meta.url), "utf8");
  const alphabet = /const ID_ALPHABET: str = "([^"]+)"/.exec(source)?.[1] ?? "";
  expect(alphabet).toHaveLength(32);
  for (let code = 0; code < 128; code++) {
    const character = String.fromCharCode(code);
    expect(isIssueKey(`a-${character}00000`), character).toBe(alphabet.includes(character));
  }
  expect(create("Any")).toMatch(ISSUE_KEY_PATTERN);
  for (const key of ["a1234567-000000", "z-zzzzzz"]) expect(isIssueKey(key), key).toBe(true);
  for (const key of ["ENG-123", "ENG-123456", "#123", "123", "1a-000000", "a12345678-000000", "zb-00000", "zb-0000000", "zb-000000\n", ""]) {
    expect(isIssueKey(key), key).toBe(false);
  }
});

// @mara verifies REQ-ISSUE-LINKS
test("a link gives back the folder and the key", () => {
  const key = "zb-n938cw";
  expect(issueUrl({ directory: "/home/me/project", key })).toBe("zban:///home/me/project/zb-n938cw");
  for (const directory of ["/", "/a b", "/ü/#1?x", "/100%", "/a%2Fb", "/A/b;c@d:e", "/it's (new)", "/back\\slash", "/\u{1f600}"]) {
    const url = issueUrl({ directory, key });
    expect(parseIssueUrl(url), url).toEqual({ directory, key });
    // A URL object must not rewrite it.
    expect(parseIssueUrl(new URL(url)), url).toEqual({ directory, key });
  }
});

// @mara verifies REQ-ISSUE-LINKS
test("a link refuses a folder or key that it cannot name", () => {
  const key = "zb-n938cw";
  for (const directory of ["", ".", "a", "./a", "/a/link/..", "/a/./b", "/..", "/a\0b", "/\ud800"]) {
    expect(() => issueUrl({ directory, key }), directory).toThrow(expect.objectContaining({ code: "usage" }));
  }
  expect(() => issueUrl({ directory: "/a", key: "ENG-123" })).toThrow(expect.objectContaining({ code: "usage" }));
  expect(parseIssueUrl(issueUrl({ directory: "/a/..b/...", key }))).toEqual({ directory: "/a/..b/...", key });
});

// @mara verifies REQ-ISSUE-LINKS
test("another URL is no issue link", () => {
  for (const url of [
    "https://linear.app/a/issue/ENG-123", "file:///a/.zban/zb-n938cw.md", "zban://host/a/zb-n938cw", "zban:///a/ENG-123",
    "zban:///a/zb-n938cw?x=1", "zban:///a/zb-n938cw#x", "zban:///a/%zz/zb-n938cw", "zban:///a%2Fb/zb-n938cw",
    "zban:///a/../b/zb-n938cw", "zban:///a/%2e%2e/zb-n938cw", "zban:///a//zb-n938cw",
    "zban:///a/\ud800/zb-n938cw", "zban:///a/%00b/zb-n938cw", "zban:///\ud83d\ude00/zb-n938cw", "zban:///", "zb-n938cw", "",
  ]) {
    expect(parseIssueUrl(url), url).toBeNull();
  }
});

// @mara verifies REQ-ISSUE-LINKS
test("closing an issue keeps its link", async () => {
  // The project folder itself may be called archive.
  directory = path.join(directory, "archive");
  mkdirSync(directory);
  zban("init", "--prefix", "web");
  const key = create("One");
  const before = await getIssue({ directory, bin, key });
  zban("update", key, "--status", "done");
  const after = await getIssue({ directory, bin, key });
  expect(after.path).not.toBe(before.path);
  expect(after.url).toBe(before.url);
  expect(parseIssueUrl(after.url)).toEqual({ directory, key });
});
