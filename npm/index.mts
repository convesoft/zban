/**
 * Reads zban issues by running the `zban` program with `--json`. The guide is
 * `docs/typescript.mara.md` in this package.
 */
import { execFile } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** The state of each status, in workflow order. */
const STATES = {
  draft: "open",
  todo: "open",
  "in-progress": "open",
  done: "closed",
  cancelled: "closed",
} as const;

export type IssueStatus = keyof typeof STATES;
export type IssueState = (typeof STATES)[IssueStatus];

export const OPEN_STATUSES = ["draft", "todo", "in-progress"] as const satisfies readonly IssueStatus[];
export const CLOSED_STATUSES = ["done", "cancelled"] as const satisfies readonly IssueStatus[];

/** Whether an issue with this status is open or closed. */
// @mara implements REQ-TYPESCRIPT-READS
export function stateOf(status: IssueStatus): IssueState {
  return STATES[status];
}

const text = { type: "string" } as const;
const texts = { type: "array", items: text } as const;
const count = { type: "integer" } as const;
const nullableText = { anyOf: [text, { type: "null" }] } as const;

const issueFields = {
  id: text,
  title: text,
  status: { enum: [...OPEN_STATUSES, ...CLOSED_STATUSES] },
  type: { enum: ["epic", "feature", "bug", "task"] },
  priority: { enum: ["critical", "high", "normal", "low", "deferred"] },
  tags: texts,
  parent: nullableText,
  blocked_by: texts,
  related: texts,
  discovered_from: nullableText,
  created_at: text,
  closed_at: nullableText,
  path: text,
  checklist: { type: "object", properties: { checked: count, total: count }, required: ["checked", "total"] },
  child_counts: { type: "object", properties: { closed: count, total: count }, required: ["closed", "total"] },
  ready: { type: "boolean" },
  not_ready: texts,
} as const;
const requiredIssueFields = [
  "id", "title", "status", "type", "priority", "tags", "parent", "blocked_by", "related", "discovered_from",
  "created_at", "closed_at", "path", "checklist", "child_counts", "ready", "not_ready",
] as const;

const listedIssue = {
  type: "object",
  properties: {
    ...issueFields,
    handoff_at: nullableText,
    excerpt: {
      type: "object",
      properties: { field: { enum: ["body"] }, line: count, text },
      required: ["field", "line", "text"],
    },
  },
  required: [...requiredIssueFields, "handoff_at"],
} as const;

const shownIssue = {
  type: "object",
  properties: {
    ...issueFields,
    body: text,
    handoff: {
      anyOf: [
        { type: "object", properties: { written_at: nullableText, text }, required: ["written_at", "text"] },
        { type: "null" },
      ],
    },
    children: texts,
    blocks: texts,
    related_from: texts,
    discovered: texts,
  },
  required: [...requiredIssueFields, "body", "handoff", "children", "blocks", "related_from", "discovered"],
} as const;

const warning = {
  type: "object",
  properties: { code: text, path: text, message: text },
  required: ["code", "path", "message"],
} as const;

/** The JSON Schema of what `zban list --json` and `zban show --json` print. The types come from it. */
// @mara implements REQ-TYPESCRIPT-READS
export const schemas = {
  list: {
    type: "object",
    properties: { issues: { type: "array", items: listedIssue }, warnings: { type: "array", items: warning } },
    required: ["issues", "warnings"],
  },
  show: {
    type: "object",
    properties: { issues: { type: "array", items: shownIssue }, warnings: { type: "array", items: warning } },
    required: ["issues", "warnings"],
  },
} as const;

/** The error codes of zban's command line, and the two of these functions. */
const ERROR_CODES = [
  "usage", "project_not_found", "project_exists", "invalid_config", "not_found", "ambiguous_id", "unreadable",
  "invalid_value", "invalid_reference", "cycle", "unchecked_items", "open_children", "referenced", "text_not_found",
  "text_ambiguous", "invalid_handoff", "conflict", "io",
] as const;
export type ZbanErrorCode = (typeof ERROR_CODES)[number] | "unavailable" | "invalid_output";

const errorDocument = {
  type: "object",
  properties: {
    error: { type: "object", properties: { code: { enum: ERROR_CODES }, message: text }, required: ["code", "message"] },
  },
  required: ["error"],
} as const;

/** The part of JSON Schema that the schemas above use. */
type Schema =
  | { readonly type: "string" | "integer" | "boolean" | "null" }
  | { readonly enum: readonly string[] }
  | { readonly anyOf: readonly Schema[] }
  | { readonly type: "array"; readonly items: Schema }
  | { readonly type: "object"; readonly properties: Readonly<Record<string, Schema>>; readonly required: readonly string[] };

/** The type of the values that fit `S`. */
type Value<S> = S extends { enum: readonly (infer V)[] } ? V
  : S extends { anyOf: readonly (infer V)[] } ? Value<V>
  : S extends { type: "array"; items: infer I } ? readonly Value<I>[]
  : S extends { type: "object"; properties: infer P; required: readonly (infer R)[] }
    ? { readonly [K in keyof P as K extends R ? K : never]: Value<P[K]> }
      & { readonly [K in keyof P as K extends R ? never : K]?: Value<P[K]> }
  : S extends { type: "string" } ? string
  : S extends { type: "integer" } ? number
  : S extends { type: "boolean" } ? boolean
  : S extends { type: "null" } ? null
  : never;

/** Where `value` does not fit `schema`, or `null` if it does. Fields that the schema lacks are allowed. */
function misfit(schema: Schema, value: unknown, at: string): string | null {
  if ("enum" in schema) return typeof value === "string" && schema.enum.includes(value) ? null : at;
  if ("anyOf" in schema) return schema.anyOf.some((option) => misfit(option, value, at) === null) ? null : at;
  switch (schema.type) {
    case "null":
      return value === null ? null : at;
    case "integer":
      return Number.isInteger(value) ? null : at;
    case "string":
    case "boolean":
      return typeof value === schema.type ? null : at;
    case "array": {
      if (!Array.isArray(value)) return at;
      for (const [index, item] of value.entries()) {
        const found = misfit(schema.items, item, `${at}[${index}]`);
        if (found !== null) return found;
      }
      return null;
    }
    case "object": {
      if (typeof value !== "object" || value === null || Array.isArray(value)) return at;
      const fields = new Map<string, unknown>(Object.entries(value));
      for (const [name, field] of Object.entries(schema.properties)) {
        if (!fields.has(name) && !schema.required.includes(name)) continue;
        const found = misfit(field, fields.get(name), `${at}.${name}`);
        if (found !== null) return found;
      }
      return null;
    }
  }
}

function fits<S>(schema: S & Schema, value: unknown): value is Value<S> {
  return misfit(schema, value, "") === null;
}

type ListedIssue = Value<typeof listedIssue>;
type ShownIssue = Value<typeof shownIssue>;

/** What the functions add to the fields that zban prints. */
export interface IssueExtras {
  readonly state: IssueState;
  /** Names the issue in a link. See `issueUrl`. */
  readonly url: string;
}
/** An issue without its body. */
export type IssueSummary = ListedIssue & IssueExtras;
/** An issue with its body and the issues that refer to it. */
export type IssueDetail = ShownIssue & IssueExtras;
/** A file in `.zban/` that zban skipped. */
export type IssueWarning = Value<typeof warning>;

export class ZbanError extends Error {
  override readonly name = "ZbanError";
  readonly code: ZbanErrorCode;

  constructor(code: ZbanErrorCode, message: string, options?: ErrorOptions) {
    super(message, options);
    this.code = code;
  }
}

export interface ProjectOptions {
  /** A folder in the project. zban searches upward from there for `.zban/`. */
  readonly directory: string;
  /** The program to run, as a path or a name on `PATH`. The default is the one of this package. */
  readonly bin?: string | undefined;
  /** Stops the program. The function then rejects with an `AbortError`. */
  readonly signal?: AbortSignal | undefined;
}

export interface ListOptions extends ProjectOptions {
  /** Text to find in the title or body, ignoring case. */
  readonly search?: string | undefined;
  /** The statuses to list. Without any, the open ones. */
  readonly status?: readonly IssueStatus[] | undefined;
  /** The most issues to return, at least 1. Without it, all of them. */
  readonly limit?: number | undefined;
  /** The `nextCursor` of the page before, from a call with the same `search` and `status`. */
  readonly cursor?: string | undefined;
}

export interface IssuePage {
  /** Newest first. */
  readonly issues: readonly IssueSummary[];
  /** Where the next page starts, or `null` after the last one. */
  readonly nextCursor: string | null;
  readonly warnings: readonly IssueWarning[];
}

/** Lists the issues that match. */
// @mara implements REQ-TYPESCRIPT-READS
export async function listIssues(options: ListOptions): Promise<IssuePage> {
  const { search, status = [], limit = Infinity, cursor } = options;
  if (limit !== Infinity && !(Number.isInteger(limit) && limit > 0)) {
    throw new ZbanError("usage", `limit must be a positive integer, not ${limit}`);
  }
  if (cursor !== undefined && !CURSOR.test(cursor)) throw new ZbanError("usage", "cursor is not from an earlier page");

  const args = ["list", ...status.flatMap((name) => ["--status", name])];
  if (search !== undefined) args.push("--search", search);
  const { issues, warnings } = await run(options, args, schemas.list);
  const rest = issues
    .map((issue) => ({ issue, position: `${issue.created_at} ${issue.id}` }))
    .filter(({ position }) => cursor === undefined || position < cursor)
    .sort((a, b) => (a.position < b.position ? 1 : -1));
  const page = rest.slice(0, limit);
  return {
    issues: page.map(({ issue }) => withExtras(issue)),
    nextCursor: rest.length > page.length ? (page.at(-1)?.position ?? null) : null,
    warnings,
  };
}

/** The issue `key` with its body. Rejects with the code `not_found` if the project has no such issue. */
// @mara implements REQ-TYPESCRIPT-READS
export async function getIssue(options: ProjectOptions & { readonly key: string }): Promise<IssueDetail> {
  const { issues } = await run(options, ["show", "--", options.key], schemas.show);
  const [issue] = issues;
  if (issue === undefined) throw new ZbanError("invalid_output", "zban show printed no issue");
  return withExtras(issue);
}

/**
 * The issues with these keys, open or closed, in the order of the keys and each one once. Leaves out
 * a key that names no readable issue. Runs zban once, however many keys there are.
 */
// @mara implements REQ-TYPESCRIPT-READS
export async function getIssues(
  options: ProjectOptions & { readonly keys: readonly string[] },
): Promise<Pick<IssuePage, "issues" | "warnings">> {
  const { issues, warnings } = await run(options, ["list", "--all"], schemas.list);
  const byKey = new Map(issues.map((issue) => [issue.id, issue]));
  // zban ignores the case of ASCII letters only, and `toLowerCase` also turns the Kelvin sign into a `k`.
  const keys = options.keys.map((key) => key.replace(/[A-Z]/g, (letter) => letter.toLowerCase()));
  const found = [...new Set(keys)].flatMap((key) => byKey.get(key) ?? []);
  return { issues: found.map(withExtras), warnings };
}

/** A project prefix, a hyphen and six characters of Crockford's base32 in lower case. */
const KEY = "[a-z][a-z0-9]{0,7}-[0-9a-hjkmnp-tv-z]{6}";

/** Matches a text that is a zban key and nothing else. For a search in a longer text, use its `source` without the anchors. */
// @mara implements REQ-ISSUE-LINKS
export const ISSUE_KEY_PATTERN = new RegExp(`^${KEY}$`);

const CURSOR = new RegExp(`^\\d{4}-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\dZ ${KEY}$`);

/** Whether `value` has the form of a zban key. An issue with this key need not exist. */
export function isIssueKey(value: string): boolean {
  return ISSUE_KEY_PATTERN.test(value);
}

/** An issue as a link names it. */
export interface IssueLink {
  /** The absolute path of the folder that holds `.zban/`. */
  readonly directory: string;
  readonly key: string;
}

/**
 * The link of an issue: `zban://`, the folder that holds `.zban/`, `/` and the key. Throws a
 * `ZbanError` with the code `usage` for a key in another form, and for a folder that is not absolute
 * or has a part `.` or `..`, because only the file system knows which folder that is.
 */
// @mara implements REQ-ISSUE-LINKS
export function issueUrl({ directory, key }: IssueLink): string {
  const parts = directory.split("/").filter((part) => part !== "");
  if (!directory.startsWith("/") || !parts.every(isFolderName)) {
    throw new ZbanError("usage", `a link needs a valid absolute folder without \`.\` or \`..\`, not ${directory}`);
  }
  if (!isIssueKey(key)) throw new ZbanError("usage", `not a zban key: ${key}`);
  return `zban:///${[...parts, key].map(encodeURIComponent).join("/")}`;
}

/** Reads a link that `issueUrl` wrote, or returns `null` for any other text or URL. */
// @mara implements REQ-ISSUE-LINKS
export function parseIssueUrl(url: string | URL): IssueLink | null {
  const [, encoded] = /^zban:\/\/\/([^?#]+)$/.exec(String(url)) ?? [];
  if (encoded === undefined) return null;
  let parts: string[];
  try {
    parts = encoded.split("/").map(decodeURIComponent);
  } catch {
    return null;
  }
  const key = parts.pop();
  if (key === undefined || !isIssueKey(key) || !parts.every(isFolderName)) return null;
  const link = { directory: `/${parts.join("/")}`, key };
  return issueUrl(link) === String(url) ? link : null;
}

/** Whether a link can name this folder. No path has a NUL, and half a surrogate pair has no percent-encoding. */
function isFolderName(part: string): boolean {
  return part !== "" && part !== "." && part !== ".." && !/[/\0\p{Surrogate}]/u.test(part);
}

function withExtras<I extends ListedIssue | ShownIssue>(issue: I): I & IssueExtras {
  // An issue file is in `.zban/` or in `.zban/archive/`.
  const folder = path.dirname(issue.path);
  const zban = path.basename(folder) === "archive" ? path.dirname(folder) : folder;
  return { ...issue, state: stateOf(issue.status), url: issueUrl({ directory: path.dirname(zban), key: issue.id }) };
}

/** Runs zban and returns its JSON document, which fits `schema`. */
async function run<S>(options: ProjectOptions, args: readonly string[], schema: S & Schema): Promise<Value<S>> {
  const bin = options.bin ?? fileURLToPath(new URL("../bin/zban", import.meta.url));
  // zban refuses a value that starts with a hyphen. `path.resolve` would read `link/..` as the folder that
  // holds the link, and the system reads it as the parent of the link's target.
  const directory = path.isAbsolute(options.directory) ? options.directory : `./${options.directory}`;
  const { stdout, stderr, error } = await execute(bin, ["--json", "--directory", directory, ...args], options.signal);
  if (error?.name === "AbortError") throw error;

  const document = parseJson(stdout);
  if (error === null) {
    if (fits(schema, document)) return document;
    const place = document === undefined ? "text that is not JSON" : `an unknown form at ${misfit(schema, document, "$")}`;
    throw new ZbanError("invalid_output", `${bin} printed ${place}`);
  }
  if (fits(errorDocument, document)) throw new ZbanError(document.error.code, document.error.message, { cause: error });
  if (document !== undefined) throw new ZbanError("invalid_output", `${bin} failed with ${stdout.trim()}`, { cause: error });
  throw new ZbanError("unavailable", stderr.trim() || error.message, { cause: error });
}

function execute(bin: string, args: readonly string[], signal: AbortSignal | undefined) {
  return new Promise<{ stdout: string; stderr: string; error: Error | null }>((resolve) => {
    try {
      // The default limit of 1 MB is less than the output for a few thousand issues.
      execFile(bin, args, { maxBuffer: Infinity, ...(signal && { signal }) }, (error, stdout, stderr) => {
        resolve({ stdout, stderr, error });
      });
    } catch (error) {
      // Node throws for some arguments that no program can get, such as a text with a NUL or a too long one.
      resolve({ stdout: "", stderr: "", error: error instanceof Error ? error : new Error(String(error)) });
    }
  });
}

function parseJson(source: string): unknown {
  try {
    return JSON.parse(source);
  } catch {
    return undefined;
  }
}
