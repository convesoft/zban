// Compares a zban executable with the pinned Rust version on random multi-step sessions.
//
//   node reference/sessions.mjs CANDIDATE [SEED] [COUNT]
//
// Each session creates two disposable projects (one for the pinned Rust version and one for
// CANDIDATE) under $TMPDIR (or $HOME/.tmp, never /tmp), starts one long-lived `zban mcp`
// server per project, and sends the same random sequence of ~30 CLI commands, MCP tool calls,
// and hand edits to both. After every operation it compares exit status, output, error code,
// and all files with their permissions.
//
// Bodies hold only tasks that both versions count. zban also counts others, such as numbered ones
// (REQ-CLOSE-CHECKLIST), which `src/markdown_tests.blood` and accepted.json pin.
//
// Defaults: SEED=1, COUNT=100 when omitted; if SEED is given without COUNT, COUNT=1.
// Exits 0 if every session matches, 1 if any difference is found, and 2 on broken setup.

import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  buildReference,
  environment,
  loosen,
  normalizer,
  snapshot,
  sorted,
  withoutVersion,
} from './cli.mjs';

const DEADLINE = 20_000;
const CONCURRENCY = 2;
const PREFIXES = ['zb', 'app', 'web', 'a1'];
const PREFIX_PATTERN = PREFIXES.join('|');
const STATUSES = ['draft', 'todo', 'in-progress', 'done', 'cancelled'];
const OPEN_STATUSES = ['draft', 'todo', 'in-progress'];
const CLOSED_STATUSES = ['done', 'cancelled'];
const TYPES = ['epic', 'feature', 'bug', 'task'];
const PRIORITIES = ['critical', 'high', 'normal', 'low', 'deferred'];
const TAGS = ['cli', 'storage', 'mcp', 'release-2', 'v1', 'core', 'docs', 'ux'];
const BASE32 = '0123456789abcdefghjkmnpqrstvwxyz';

const TRICKY_TITLES = [
  'Plain task',
  'fix: a colon',
  'a #hash title',
  `it's "quoted"`,
  '123',
  'true',
  'false',
  'null',
  '~',
  'yes',
  '2026-01-01',
  '  padded  ',
  '🩸 emoji task',
  'Ünïcode 日本 bug',
  'a\\b backslash',
  'a\tb tab',
  '[x] {y} brackets',
  '*alias',
  '!tag',
  '%percent',
  '@at',
  '? question',
  'end:',
  'a, b',
  '- leading dash',
  '0o17',
  '1e3',
  'needle in title',
];

const BODY_SNIPPETS = [
  '',
  'Simple body with a Needle in it.\n',
  '## Tasks\n\n- [ ] First step\n- [x] Done step\n* [X] Star done\n+ [ ] Plus open\n1. Numbered item\n',
  'Intro line.\n\n```sh\n- [ ] In backtick fence\n## Handoff\n```\n\n- [ ] Real task\n',
  'Intro.\n\n~~~\n- [ ] In tilde fence\n~~~\n\nBody end.\n',
  '- item\n  - nested\n\n    ```\n    - [ ] In indented fence\n    ```\n\n- [ ] Outside fence\n',
  '---\ntitle: not a header\n---\n\nStill body.\n',
  'Line one.\r\nLine two with Ünïcode 日本 and 🩸.\r\n\r\n- [x] Checked\r\n',
  'Bare CR line\rAfter bare CR\r\nDone.\n',
  `${'Ünïcödé 日本 🩸 '.repeat(14)}MARKER_CENTER${' 日本 🩸 tail'.repeat(14)}\n`,
  `MARKER_START ${'a-very-long-word-'.repeat(12)}end\n`,
  `${'prefix-word-'.repeat(14)}MARKER_END\n`,
  'First paragraph.\n\n   \t   \n\nsecond paragraph.\n\n## Handoff (2020-06-01T12:00:00Z)\n\n- Resume at parser.\n### Subheading stays in handoff\n\n## After\n\nTrailing text.\n',
  '## Handoff\n\n- Undated note.\n\n## After\n\nTrailing text.\n',
  '## Handoff (not-a-timestamp)\n\n- Weird heading.\n',
  'one\n\ntwo\n',
  '````\n- [ ] Unclosed fence\n```\n- [ ] Still inside\n',
  '    Four-space indented code line\n- [x] Real done\n',
  'Special chars: $1 $& [a-z] (foo).*+?^$\\bar\n',
];

const HANDOFF_NOTES = [
  '- At commit abc123, working tree clean.\n- Next: finish tests.',
  '- Checked parser edge cases.\n- Needle inside handoff note.',
  'Single line handoff note with Ünïcode 日本.',
  '- Step 1\n- Step 2\n\n```sh\necho ok\n```',
];

const INVALID_HANDOFF_NOTES = [
  '- Bad note\n## Heading inside handoff',
  '- Bad note\n# Level one heading',
  '- [ ] Task item in handoff',
  '```sh\nunclosed fence in handoff',
];

/** Seeded PRNG (mulberry32). */
function createRng(seed) {
  let state = seed >>> 0;
  const next = () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  return {
    next,
    int: (max) => Math.floor(next() * max),
    chance: (p) => next() < p,
    pick: (list) => list[Math.floor(next() * list.length)],
    shuffle: (list) => {
      const copy = [...list];
      for (let i = copy.length - 1; i > 0; i -= 1) {
        const j = Math.floor(next() * (i + 1));
        [copy[i], copy[j]] = [copy[j], copy[i]];
      }
      return copy;
    },
  };
}

/** Ensures a safe temporary parent directory outside /tmp and outside any .zban project. */
function temporaryParent() {
  const candidates = [];
  if (process.env.TMPDIR) {
    try {
      const resolved = fs.realpathSync(process.env.TMPDIR);
      if (resolved !== '/tmp' && !resolved.startsWith('/tmp/')) candidates.push(resolved);
    } catch {
      // Fall through to $HOME/.tmp.
    }
  }
  candidates.push(path.join(os.homedir(), '.tmp'));

  for (const candidate of candidates) {
    // Creates only a missing fallback, and never changes a directory that exists.
    if (!fs.existsSync(candidate)) fs.mkdirSync(candidate, { recursive: true, mode: 0o700 });
    const dir = fs.realpathSync(candidate);
    if (!fs.statSync(dir).isDirectory()) continue;
    if (/["\\]/.test(dir)) continue;
    let insideProject = false;
    for (let at = dir; ; at = path.dirname(at)) {
      if (fs.existsSync(path.join(at, '.zban'))) {
        insideProject = true;
        break;
      }
      if (at === path.dirname(at)) break;
    }
    if (insideProject) continue;
    try {
      fs.accessSync(dir, fs.constants.W_OK | fs.constants.R_OK | fs.constants.X_OK);
      return dir;
    } catch {
      // Try next candidate.
    }
  }
  throw new Error('no writable temporary directory outside /tmp and outside any zban project');
}

/** Persistent MCP client driving one long-lived `zban mcp` child process. */
class McpClient {
  constructor(executable, cwd, extraArgs = []) {
    this.executable = executable;
    this.child = spawn(executable, [...extraArgs, 'mcp'], { cwd, env: environment });
    this.child.stdout.setEncoding('utf8');
    this.child.stderr.setEncoding('utf8');
    this.buffer = '';
    this.lines = [];
    this.stderrAll = '';
    this.stderrCursor = 0;
    this.ended = false;
    this.exitStatus = null;
    this.nextId = 0;
    this.wake = () => {};

    this.child.stdout.on('data', (chunk) => {
      this.buffer += chunk;
      let nl;
      while ((nl = this.buffer.indexOf('\n')) >= 0) {
        this.lines.push(this.buffer.slice(0, nl));
        this.buffer = this.buffer.slice(nl + 1);
      }
      this.wake();
    });
    this.child.stderr.on('data', (chunk) => {
      this.stderrAll += chunk;
    });
    this.child.stdin.on('error', () => {});
    this.closed = new Promise((resolve, reject) => {
      this.child.on('error', reject);
      this.child.on('close', (code, signal) => {
        this.ended = true;
        this.exitStatus = code ?? signal;
        this.wake();
        resolve(this.exitStatus);
      });
    });
  }

  takeStderrDelta() {
    const delta = this.stderrAll.slice(this.stderrCursor);
    this.stderrCursor = this.stderrAll.length;
    return delta;
  }

  async send(message) {
    if (this.ended) {
      return {
        mcp: [],
        stray: [],
        stderr: this.takeStderrDelta(),
        failed: `mcp process already exited (${this.exitStatus})`,
      };
    }
    const { notification, tool, arguments: args, ...rest } = message;
    const body = tool
      ? { method: 'tools/call', params: { name: tool, arguments: args } }
      : rest;
    const payload = {
      jsonrpc: '2.0',
      ...(notification ? {} : { id: ++this.nextId }),
      ...body,
    };
    this.child.stdin.write(`${JSON.stringify(payload)}\n`);
    if (notification) {
      return { mcp: [], stray: [], stderr: this.takeStderrDelta() };
    }

    const deadline = Date.now() + DEADLINE;
    const stray = [];
    while (true) {
      while (this.lines.length > 0) {
        const line = this.lines.shift();
        if (!line) {
          stray.push(line);
          continue;
        }
        let parsed;
        try {
          parsed = JSON.parse(line);
        } catch (error) {
          return {
            mcp: [],
            stray: [...stray, line],
            stderr: this.takeStderrDelta(),
            failed: `invalid JSON from mcp: ${error.message}`,
          };
        }
        if (parsed.result?.content) parsed.result.isError ??= false;
        return {
          mcp: [sorted(parsed)],
          stray,
          stderr: this.takeStderrDelta(),
        };
      }
      if (this.ended) {
        return {
          mcp: [],
          stray: this.buffer ? [...stray, this.buffer] : stray,
          stderr: this.takeStderrDelta(),
          failed: `mcp process exited before answering (${this.exitStatus})`,
        };
      }
      const left = deadline - Date.now();
      if (left <= 0) {
        this.kill();
        return {
          mcp: [],
          stray,
          stderr: this.takeStderrDelta(),
          failed: `no answer to an MCP message in ${DEADLINE} ms`,
        };
      }
      await new Promise((resolve) => {
        const timer = setTimeout(resolve, left);
        this.wake = () => {
          clearTimeout(timer);
          resolve();
        };
      });
    }
  }

  async initialize() {
    const init = await this.send({
      method: 'initialize',
      params: {
        protocolVersion: '2025-06-18',
        capabilities: {},
        clientInfo: { name: 'session-check', version: '0' },
      },
    });
    if (init.failed) return init;
    await this.send({ method: 'notifications/initialized', notification: true });
    return init;
  }

  async close() {
    if (!this.ended) {
      try {
        this.child.stdin.end();
      } catch {
        // Ignore already-closed stdin.
      }
    }
    const timer = setTimeout(() => this.kill(), DEADLINE);
    const status = await this.closed;
    clearTimeout(timer);
    const stray = [...this.lines, ...(this.buffer ? [this.buffer] : [])];
    return { status, stray, stderr: this.takeStderrDelta() };
  }

  kill() {
    if (!this.ended) {
      try {
        this.child.kill('SIGKILL');
      } catch {
        // Ignore.
      }
    }
  }
}

/** Resolves logical handles (@@ID:1@@, @@ID:1:UPPER@@, @@ROOT@@) in a string for one side. */
function resolveTokens(text, generated, root) {
  return text
    .replaceAll('@@ROOT@@', root)
    .replace(/@@ID:(\d+)(:UPPER)?@@/g, (_, n, upper) => {
      const id = generated[Number(n) - 1];
      if (!id) throw new Error(`unknown handle @@ID:${n}@@`);
      return upper ? id.toUpperCase() : id;
    });
}

function resolveValue(value, generated, root) {
  if (typeof value === 'string') return resolveTokens(value, generated, root);
  if (Array.isArray(value)) return value.map((item) => resolveValue(item, generated, root));
  if (value && typeof value === 'object') {
    return Object.fromEntries(
      Object.entries(value).map(([k, v]) => [k, resolveValue(v, generated, root)]),
    );
  }
  return value;
}

/** Extracts an error code from a CLI or MCP step result for explicit checking. */
function extractErrorCode(step) {
  if (step.mcp) {
    const msg = step.mcp[0];
    if (!msg) return null;
    if (msg.error) return `jsonrpc:${msg.error.code}`;
    return msg.result?.structuredContent?.error?.code ?? null;
  }
  if (typeof step.stdout === 'string' && step.stdout.startsWith('{')) {
    try {
      return JSON.parse(step.stdout)?.error?.code ?? null;
    } catch {
      return null;
    }
  }
  return null;
}

/** Recursively normalizes all strings and keys, sorting `files` keys after normalization. */
function normalizeTree(value, normalize, isFiles = false) {
  if (typeof value === 'string') return normalize(value);
  if (Array.isArray(value)) return value.map((item) => normalizeTree(item, normalize, false));
  if (value && typeof value === 'object') {
    const entries = Object.entries(value).map(([k, v]) => [
      normalize(k),
      normalizeTree(v, normalize, k === 'files'),
    ]);
    if (isFiles) entries.sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
    return Object.fromEntries(entries);
  }
  return value;
}
/**
 * Normalizes both lowercase and uppercase generated IDs plus root path and current timestamps.
 * Only the random part of an ID goes, so that a wrong prefix still differs.
 */
function makeSessionNormalizer(root, generated, started) {
  const base = normalizer(root, generated, started, PREFIX_PATTERN);
  const idPattern = new RegExp(`\\b(${PREFIX_PATTERN})-[0-9a-hjkmnp-tv-z]{6}\\b`, 'gi');
  return (text) =>
    base(
      text.replace(idPattern, (id, prefix) => {
        const at = generated.indexOf(id.toLowerCase());
        if (at < 0) return id;
        if (id === id.toLowerCase()) return `<${prefix} new ${at + 1}>`;
        return id === id.toUpperCase() ? `<${prefix} NEW ${at + 1}>` : id;
      }),
    );
}

/** Executes a single operation on one side (Rust or Candidate) and returns normalized state. */
async function executeSide(side, op, started) {
  const { executable, root, generated } = side;
  let step;

  if (op.kind === 'mcp-start') {
    const cwd = path.join(root, op.cwd ?? '.');
    fs.mkdirSync(cwd, { recursive: true });
    const extraArgs = (op.extraArgs ?? []).map((a) => resolveTokens(a, generated, root));
    side.mcp = new McpClient(executable, cwd, extraArgs);
    step = await side.mcp.initialize();
  } else if (op.kind === 'cli') {
    const cwd = path.join(root, op.cwd ?? '.');
    fs.mkdirSync(cwd, { recursive: true });
    const args = op.args.map((a) => resolveTokens(a, generated, root));
    const stdin = op.stdinHex !== undefined
      ? Buffer.from(op.stdinHex, 'hex')
      : (op.stdin !== undefined ? resolveTokens(op.stdin, generated, root) : '');
    const result = spawnSync(executable, args, {
      cwd,
      input: stdin,
      env: environment,
      timeout: DEADLINE,
      maxBuffer: 2 ** 28,
    });
    if (result.error) {
      step = {
        args: op.args,
        status: null,
        stdout: '',
        stderr: '',
        failed: result.error.message.replaceAll(executable, 'zban'),
      };
    } else {
      const stdout = result.stdout.toString();
      const stderr = result.stderr.toString();
      const status = result.status ?? result.signal;
      if (status === 0 && op.subcommand === 'create') {
        let createdId = null;
        if (stdout.startsWith('{')) {
          try {
            createdId = JSON.parse(stdout).id ?? null;
          } catch {
            createdId = null;
          }
        } else {
          const m = stdout.match(/^Created ([a-z][a-z0-9]{0,7}-[0-9a-hjkmnp-tv-z]{6}):/);
          createdId = m ? m[1] : null;
        }
        if (createdId) generated.push(createdId);
      }
      step = { args: op.args, status, stdout, stderr };
    }
  } else if (op.kind === 'mcp') {
    const resolved = resolveValue(op.message, generated, root);
    step = await side.mcp.send(resolved);
    if (!step.failed && op.message.tool === 'create_issue') {
      const createdId = step.mcp[0]?.result?.structuredContent?.id;
      if (createdId) generated.push(createdId);
    }
  } else if (op.kind === 'hand-edit') {
    applyHandEdit(root, op, generated);
    step = { edit: op.action };
  } else {
    throw new Error(`unknown operation kind: ${op.kind}`);
  }

  const errorCode = extractErrorCode(step);
  // Loosen ONLY accepted usage error wording (status 2 on CLI, or error.code === 'usage' on MCP).
  const cloned = structuredClone(step);
  loosen(cloned);

  const normalize = makeSessionNormalizer(root, generated, started);
  const files = snapshot(root, normalize);
  // zban also names comments when it refuses a note that leaves a block open. Only that message is loosened.
  const wording = (message) =>
    errorCode === 'invalid_handoff' || step.stderr?.endsWith('[invalid_handoff]\n')
      ? message.replace('a block that it does not close, such as a fenced code block or a comment, which', 'a fenced code block that it does not close, which')
      : message;
  const normalized = { ...normalizeTree({ errorCode, files }, normalize), step: normalizeTree(cloned, (message) => normalize(wording(message))) };
  const text = JSON.stringify(normalized, null, 1);
  return op.kind === 'mcp-start' ? withoutVersion(executable, text, path.dirname(root)) : text;
}

/** Applies a deterministic filesystem hand edit on one side, resolving $N handles. */
function applyHandEdit(root, op, generated) {
  const resolveRel = (rel) => path.join(root, resolveTokens(rel, generated, root));

  const ensureWritable = (file) => {
    try {
      const st = fs.lstatSync(file);
      if (!st.isSymbolicLink() && !st.isDirectory() && !(st.mode & 0o200)) {
        fs.chmodSync(file, 0o644);
      }
    } catch {
      // Ignore missing file.
    }
  };

  for (const change of op.changes) {
    if (change.type === 'write') {
      const file = resolveRel(change.path);
      fs.mkdirSync(path.dirname(file), { recursive: true });
      ensureWritable(file);
      if (change.hex !== undefined) {
        fs.writeFileSync(file, Buffer.from(change.hex, 'hex'));
      } else {
        fs.writeFileSync(file, resolveTokens(change.content, generated, root));
      }
      if (change.mode !== undefined) fs.chmodSync(file, change.mode);
    } else if (change.type === 'mkdir') {
      fs.mkdirSync(resolveRel(change.path), { recursive: true });
    } else if (change.type === 'symlink') {
      const file = resolveRel(change.path);
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.rmSync(file, { force: true, recursive: true });
      fs.symlinkSync(resolveTokens(change.target, generated, root), file);
    } else if (change.type === 'remove') {
      const file = resolveRel(change.path);
      ensureWritable(file);
      fs.rmSync(file, { recursive: true, force: true });
    } else if (change.type === 'move') {
      const from = resolveRel(change.from);
      const to = resolveRel(change.to);
      fs.mkdirSync(path.dirname(to), { recursive: true });
      ensureWritable(from);
      ensureWritable(to);
      fs.renameSync(from, to);
    } else if (change.type === 'copy') {
      const from = resolveRel(change.from);
      const to = resolveRel(change.to);
      fs.mkdirSync(path.dirname(to), { recursive: true });
      const st = fs.lstatSync(from);
      const fromMode = st.mode & 0o777;
      if (!(fromMode & 0o400)) fs.chmodSync(from, 0o600);
      const data = fs.readFileSync(from);
      if (!(fromMode & 0o400)) fs.chmodSync(from, fromMode);
      ensureWritable(to);
      fs.writeFileSync(to, data);
    } else if (change.type === 'chmod') {
      fs.chmodSync(resolveRel(change.path), change.mode);
    } else if (change.type === 'transform') {
      const file = resolveRel(change.path);
      ensureWritable(file);
      const origMode = fs.lstatSync(file).mode & 0o777;
      const text = fs.readFileSync(file, 'utf8');
      let updated = text;
      if (change.kind === 'crlf') {
        updated = text.replace(/\r?\n/g, '\r\n');
      } else if (change.kind === 'mixed-endings') {
        const lines = text.replace(/\r\n/g, '\n').split('\n');
        updated = lines.map((l, i) => (i % 2 === 0 ? `${l}\r\n` : `${l}\n`)).join('').replace(/\r?\n$/, '\n');
      } else if (change.kind === 'add-unknown-key') {
        const extra = resolveTokens(change.lines, generated, root);
        updated = text.replace(/\r?\n---(\r?\n|$)/, `\n${extra}\n---$1`);
      } else if (change.kind === 'add-body-text') {
        const extra = resolveTokens(change.text, generated, root);
        updated = text.endsWith('\n') ? `${text}\n${extra}\n` : `${text}\n\n${extra}\n`;
      } else if (change.kind === 'flip-status') {
        const toStatus = change.status;
        updated = text.replace(/^status: .*$/m, `status: ${toStatus}`);
        if (CLOSED_STATUSES.includes(toStatus) && !/^closed_at:/m.test(updated)) {
          updated = updated.replace(/\r?\n---(\r?\n|$)/, `\nclosed_at: 2020-02-01T00:00:00Z\n---$1`);
        } else if (OPEN_STATUSES.includes(toStatus)) {
          updated = updated.replace(/^closed_at: .*\r?\n/m, '');
        }
      } else if (change.kind === 'add-related-raw') {
        const target = resolveTokens(change.target, generated, root);
        if (/^related:\r?\n/m.test(updated)) {
          updated = updated.replace(/^related:\r?\n/m, `related:\n  - ${target}\n`);
        } else {
          updated = updated.replace(/\r?\n---(\r?\n|$)/, `\nrelated:\n  - ${target}\n---$1`);
        }
      } else if (change.kind === 'add-blocked-by-raw') {
        const target = resolveTokens(change.target, generated, root);
        if (/^blocked_by:\r?\n/m.test(updated)) {
          updated = updated.replace(/^blocked_by:\r?\n/m, `blocked_by:\n  - ${target}\n`);
        } else {
          updated = updated.replace(/\r?\n---(\r?\n|$)/, `\nblocked_by:\n  - ${target}\n---$1`);
        }
      }
      fs.writeFileSync(file, updated);
      if (change.keepMode) fs.chmodSync(file, origMode);
    }
  }
}

/**
 * Inspects the reference (Rust) project state in normalized logical form so the generator
 * produces realistic, stateful, and 100%-reproducible operations without seeing random IDs.
 */
function inspectModel(root, generated, ctx) {
  const toHandle = (rawId) => {
    const low = rawId.toLowerCase();
    const idx = generated.indexOf(low);
    return idx >= 0 ? `@@ID:${idx + 1}@@` : low;
  };
  const normalizeTextIds = (text) =>
    text.replace(new RegExp(`\\b(${PREFIX_PATTERN})-[0-9a-hjkmnp-tv-z]{6}\\b`, 'gi'), (m) =>
      toHandle(m),
    );

  const zbanDir = path.join(root, '.zban');
  const configPath = path.join(zbanDir, 'config.toml');
  const initialized = fs.existsSync(configPath);
  let prefix = ctx.prefix;
  if (initialized) {
    try {
      const cfg = fs.readFileSync(configPath, 'utf8');
      const m = cfg.match(/prefix\s*=\s*["']([a-z][a-z0-9]{0,7})["']/);
      if (m) prefix = m[1];
    } catch {
      // Keep default prefix.
    }
  }

  const issues = new Map();
  const idPattern = new RegExp(`^(${prefix}-[0-9a-hjkmnp-tv-z]{6})\\.md$`);
  const dirs = [
    { rel: '.zban', archived: false },
    { rel: '.zban/archive', archived: true },
  ];
  const oddFiles = [];
  const tempFiles = [];

  for (const { rel, archived } of dirs) {
    const full = path.join(root, rel);
    if (!fs.existsSync(full)) continue;
    for (const name of fs.readdirSync(full).sort()) {
      const file = path.join(full, name);
      const stat = fs.lstatSync(file);
      if (name === 'config.toml' || name === 'archive') continue;
      if (name.startsWith('.zban-') && name.endsWith('.tmp')) {
        tempFiles.push(`${rel}/${name}`);
        continue;
      }
      const m = name.match(idPattern);
      if (!m || !stat.isFile() || stat.isSymbolicLink()) {
        oddFiles.push(`${rel}/${name}`);
        continue;
      }
      const handle = toHandle(m[1]);
      const entry = issues.get(handle) ?? {
        handle,
        isCreated: handle.startsWith('@@ID:'),
        locations: [],
        damaged: false,
        misplaced: false,
        duplicate: false,
        hasUnknownKey: false,
        status: null,
        type: null,
        priority: 'normal',
        tags: [],
        parent: null,
        blockedBy: [],
        related: [],
        discoveredFrom: null,
        extraRefs: [],
        body: '',
        hasHandoff: false,
        hasUnchecked: false,
        mode: stat.mode & 0o777,
      };
      entry.locations.push({ rel: `${rel}/${handle}.md`, archived, mode: stat.mode & 0o777 });
      if (entry.locations.length > 1) entry.duplicate = true;

      let text = null;
      if (stat.mode & 0o400) {
        const bytes = fs.readFileSync(file);
        const decoded = bytes.toString('utf8');
        if (Buffer.from(decoded).equals(bytes)) text = decoded;
        else entry.damaged = true;
      } else {
        entry.damaged = true;
      }

      if (text !== null) {
        const parsed = parseSimpleIssue(normalizeTextIds(text));
        if (!parsed) {
          if (entry.locations.length === 1) entry.damaged = true;
        } else if (entry.locations.length === 1) {
          entry.status = parsed.status;
          entry.type = parsed.type;
          entry.priority = parsed.priority;
          entry.tags = parsed.tags;
          entry.parent = parsed.parent;
          entry.blockedBy = parsed.blockedBy;
          entry.related = parsed.related;
          entry.discoveredFrom = parsed.discoveredFrom;
          entry.body = parsed.body;
          entry.hasUnknownKey = parsed.hasUnknownKey;
          entry.hasHandoff = /^## Handoff\b/m.test(parsed.body);
          entry.hasUnchecked = /^\s*[-*+]\s+\[ \]/m.test(parsed.body);
          const shouldArchive = CLOSED_STATUSES.includes(parsed.status);
          if (shouldArchive !== archived) entry.misplaced = true;
        } else {
          // Preserve references from duplicate copies too so incomingCreated stays complete.
          if (parsed.parent) entry.extraRefs.push(parsed.parent);
          entry.extraRefs.push(...parsed.blockedBy, ...parsed.related);
          if (parsed.discoveredFrom) entry.extraRefs.push(parsed.discoveredFrom);
        }
      }
      issues.set(handle, entry);
    }
  }

  // Canonical sort: fixed IDs first alphabetically, then created handles numerically.
  const sortedIssues = [...issues.values()].sort((a, b) => {
    if (a.isCreated !== b.isCreated) return a.isCreated ? 1 : -1;
    if (a.isCreated) return Number(a.handle.slice(5, -2)) - Number(b.handle.slice(5, -2));
    return a.handle.localeCompare(b.handle);
  });

  // Track invariants that prevent two created issues from ever sorting against each other by ID.
  const usedCreatedPriorities = new Set();
  const createdWithFindings = new Set();
  const incomingCreated = new Map();
  const hasCreatedInList = new Set();

  const noteIncoming = (target, from) => {
    if (!target || !from.startsWith('@@ID:')) return;
    if (!incomingCreated.has(target)) incomingCreated.set(target, new Set());
    incomingCreated.get(target).add(from);
  };

  for (const it of sortedIssues) {
    if (it.isCreated) {
      const p = it.damaged ? ctx.createdPriority.get(it.handle) : it.priority;
      if (p) {
        ctx.createdPriority.set(it.handle, p);
        usedCreatedPriorities.add(p);
      }
      if (it.damaged || it.misplaced || it.duplicate || it.hasUnknownKey) {
        createdWithFindings.add(it.handle);
      }
      noteIncoming(it.parent, it.handle);
      for (const b of it.blockedBy) noteIncoming(b, it.handle);
      for (const r of it.related) noteIncoming(r, it.handle);
      noteIncoming(it.discoveredFrom, it.handle);
      for (const r of it.extraRefs) noteIncoming(r, it.handle);
    }
    if (it.blockedBy.some((id) => id.startsWith('@@ID:')) || it.related.some((id) => id.startsWith('@@ID:'))) {
      hasCreatedInList.add(it.handle);
    }
  }

  // Also detect created issues that have open_under_closed or dangling references.
  const byHandle = new Map(sortedIssues.map((it) => [it.handle, it]));
  for (const it of sortedIssues) {
    if (!it.isCreated) continue;
    const refs = [it.parent, ...it.blockedBy, ...it.related, it.discoveredFrom].filter(Boolean);
    for (const r of refs) {
      const target = byHandle.get(r);
      if (!target || target.damaged || target.duplicate) createdWithFindings.add(it.handle);
    }
    if (it.parent && byHandle.get(it.parent) && CLOSED_STATUSES.includes(byHandle.get(it.parent).status) && OPEN_STATUSES.includes(it.status)) {
      createdWithFindings.add(it.handle);
    }
  }

  return {
    initialized,
    prefix,
    issues: sortedIssues,
    byHandle,
    oddFiles,
    tempFiles,
    usedCreatedPriorities,
    createdWithFindings,
    incomingCreated,
    hasCreatedInList,
  };
}

/** Lightweight parser only for guiding the generator (never used as oracle). */
function parseSimpleIssue(text) {
  const clean = text.startsWith('\ufeff') ? text.slice(1) : text;
  if (!clean.startsWith('---\n') && !clean.startsWith('--- ')) return null;
  const firstNl = clean.indexOf('\n');
  if (firstNl < 0 || clean[firstNl - 1] === '\r') return null;
  const rest = clean.slice(firstNl + 1);
  const endMatch = rest.match(/^---[ \t]*(\n|$)/m);
  if (!endMatch) return null;
  const header = rest.slice(0, endMatch.index);
  if (header.includes('\r')) return null;
  const body = rest.slice(endMatch.index + endMatch[0].length).replace(/^\n/, '');

  const known = new Set([
    'title', 'status', 'type', 'priority', 'tags', 'parent',
    'blocked_by', 'related', 'discovered_from', 'created_at', 'closed_at',
  ]);
  const out = {
    title: null,
    status: null,
    type: null,
    priority: 'normal',
    tags: [],
    parent: null,
    blockedBy: [],
    related: [],
    discoveredFrom: null,
    createdAt: null,
    closedAt: null,
    body,
    hasUnknownKey: false,
  };

  let currentList = null;
  for (const rawLine of header.split('\n')) {
    const trimmed = rawLine.trim();
    if (!trimmed || trimmed.startsWith('#')) continue;
    if (/^\s*-\s+/.test(rawLine) && currentList) {
      const val = rawLine.replace(/^\s*-\s+/, '').trim().replace(/^["']|["']$/g, '');
      if (val) currentList.push(val);
      continue;
    }
    if (/^\s+/.test(rawLine)) continue;
    currentList = null;
    const colon = rawLine.indexOf(':');
    if (colon < 0) continue;
    const key = rawLine.slice(0, colon).trim();
    const rawVal = rawLine.slice(colon + 1).trim();
    const val = rawVal.replace(/\s+#.*$/, '').replace(/^["']|["']$/g, '');
    if (!known.has(key)) {
      out.hasUnknownKey = true;
      continue;
    }
    if (key === 'title') {
      if (!rawVal || /^\d+$/.test(rawVal) || rawVal.startsWith('[')) return null;
      out.title = val;
    } else if (key === 'status') out.status = val;
    else if (key === 'type') out.type = val;
    else if (key === 'priority' && val) out.priority = val;
    else if (key === 'parent' && val) out.parent = val;
    else if (key === 'discovered_from' && val) out.discoveredFrom = val;
    else if (key === 'created_at') out.createdAt = val;
    else if (key === 'closed_at') out.closedAt = val;
    else if (key === 'tags' || key === 'blocked_by' || key === 'related') {
      const target = key === 'tags' ? out.tags : key === 'blocked_by' ? out.blockedBy : out.related;
      if (val.startsWith('[') && val.endsWith(']')) {
        const inner = val.slice(1, -1).trim();
        if (inner) {
          for (const part of inner.split(',')) {
            const item = part.trim().replace(/^["']|["']$/g, '');
            if (item) target.push(item);
          }
        }
      } else if (!val) {
        currentList = target;
      } else {
        return null; // scalar where list expected
      }
    }
  }
  if (!out.title || !STATUSES.includes(out.status) || !TYPES.includes(out.type)) return null;
  if (!PRIORITIES.includes(out.priority)) return null;
  if (!out.createdAt || !/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(out.createdAt)) return null;
  if (Number.isNaN(Date.parse(out.createdAt)) || out.createdAt.includes('02-30')) return null;
  const isClosed = CLOSED_STATUSES.includes(out.status);
  if (isClosed && !out.closedAt) return null;
  if (!isClosed && out.closedAt) return null;
  if (new Set(out.tags).size !== out.tags.length) return null;
  return out;
}

/** Allocates the next fixed ID (`<prefix>-000000` .. `<prefix>-00000z`) unused in the session. */
function allocateFixedId(ctx, prefix) {
  if (ctx.nextFixed >= BASE32.length) return null;
  const id = `${prefix}-00000${BASE32[ctx.nextFixed]}`;
  ctx.nextFixed += 1;
  return id;
}

/** Formats a deterministic timestamp in 2020 (with occasional intentional ties). */
function fixedTimestamp(rng, ctx) {
  if (ctx.lastFixedSec > 0 && rng.chance(0.35)) {
    return `2020-01-01T00:00:${String(ctx.lastFixedSec).padStart(2, '0')}Z`;
  }
  ctx.lastFixedSec += 1;
  return `2020-01-01T00:00:${String(ctx.lastFixedSec).padStart(2, '0')}Z`;
}

/** Checks whether `from` referencing `target` preserves created-issue ordering invariants. */
function canLink(model, fromHandle, targetHandle, listKind) {
  if (!targetHandle) return false;
  if (fromHandle?.startsWith('@@ID:')) {
    const inc = model.incomingCreated.get(targetHandle);
    if (inc && (inc.size > 1 || (inc.size === 1 && !inc.has(fromHandle)))) return false;
  }
  if (targetHandle.startsWith('@@ID:') && listKind) {
    if (fromHandle && model.hasCreatedInList.has(fromHandle)) return false;
  }
  return true;
}

/** Picks an uppercase or lowercase presentation of an ID handle. */
function maybeUpper(rng, handle) {
  if (!rng.chance(0.15)) return handle;
  return handle.startsWith('@@ID:') ? `${handle.slice(0, -2)}:UPPER@@` : handle.toUpperCase();
}

/** Builds a random hand-written fixed-ID issue file. */
function buildFixedIssueFile(rng, model, ctx, id) {
  const status = rng.pick(STATUSES);
  const type = rng.pick(TYPES);
  const priority = rng.pick(PRIORITIES);
  const title = rng.pick(TRICKY_TITLES.filter((t) => !t.startsWith('-') && !t.includes('\t')));
  const createdAt = fixedTimestamp(rng, ctx);
  const isClosed = CLOSED_STATUSES.includes(status);

  const lines = [];
  if (rng.chance(0.2)) lines.push('# hand-written issue');
  lines.push(`title: ${yamlScalar(rng, title)}`);
  lines.push(`status: ${status}`);
  lines.push(`type: ${type}`);
  if (priority !== 'normal' || rng.chance(0.2)) lines.push(`priority: ${priority}`);

  if (rng.chance(0.5)) {
    const tagStyle = rng.int(4);
    const chosen = rng.shuffle(TAGS).slice(0, 1 + rng.int(2));
    if (tagStyle === 0) {
      lines.push('tags:', ...chosen.map((t) => `  - ${t}`));
    } else if (tagStyle === 1) {
      lines.push('tags:', ...chosen.map((t) => `- ${t}`));
    } else if (tagStyle === 2) {
      lines.push('tags: []');
    } else {
      lines.push('tags:');
    }
  }

  // Relations to existing clean fixed-ID issues (safe against random ID ordering).
  const fixedClean = model.issues.filter((it) => !it.isCreated && !it.damaged && !it.duplicate);
  if (fixedClean.length > 0 && rng.chance(0.5)) {
    const epics = fixedClean.filter((it) => it.type === 'epic');
    const parentTarget = epics.length > 0 && rng.chance(0.75) ? rng.pick(epics) : rng.pick(fixedClean);
    lines.push(`parent: ${parentTarget.handle}`);
  } else if (rng.chance(0.08)) {
    // Dangling parent reference on a fixed-ID issue.
    lines.push(`parent: ${model.prefix}-999999`);
  }
  if (fixedClean.length > 0 && rng.chance(0.35)) {
    const blockers = rng.shuffle(fixedClean).slice(0, 1 + rng.int(Math.min(2, fixedClean.length)));
    lines.push('blocked_by:', ...blockers.map((b) => `  - ${b.handle}`));
  } else if (rng.chance(0.08)) {
    // Dangling blocker reference on a fixed-ID issue.
    lines.push('blocked_by:', `  - ${model.prefix}-999998`);
  }
  if (fixedClean.length > 0 && rng.chance(0.3)) {
    const rel = rng.pick(fixedClean);
    lines.push('related:', `  - ${rel.handle}`);
  }
  if (fixedClean.length > 0 && rng.chance(0.2)) {
    lines.push(`discovered_from: ${rng.pick(fixedClean).handle}`);
  }

  if (rng.chance(0.3)) {
    lines.push('estimate: 3');
    if (rng.chance(0.5)) lines.push('notes:', '  nested: keep', '  items:', '    - item');
  }

  lines.push(`created_at: ${createdAt}`);
  if (isClosed) lines.push('closed_at: 2020-01-02T00:00:00Z');

  const body = rng.pick(BODY_SNIPPETS);
  const sep = rng.chance(0.2) ? '' : (rng.chance(0.15) ? '\n\n' : '\n');
  let content = `---\n${lines.join('\n')}\n---\n${body ? `${sep}${body}` : ''}`;
  if (rng.chance(0.15)) content = `\ufeff${content}`;
  if (rng.chance(0.15)) content = content.replace(/\r?\n/g, '\r\n'); // whole-file CRLF (unparseable)
  else if (rng.chance(0.15) && body) {
    // Valid LF header + CRLF body (must preserve body bytes on metadata-only updates!).
    const bodyCrlf = body.replace(/\r?\n/g, '\r\n');
    content = `---\n${lines.join('\n')}\n---\n${sep}${bodyCrlf}`;
  } else if (rng.chance(0.1)) content = content.replace(/\n$/, '');

  const mode = rng.chance(0.1) ? rng.pick([0o664, 0o755, 0o444]) : 0o644;
  const relPath = isClosed ? `.zban/archive/${id}.md` : `.zban/${id}.md`;
  return { relPath, content, mode };
}

/** Quotes a title safely for plain YAML headers (strict subset compatible). */
function yamlScalar(rng, title) {
  if (/^[a-zA-Z0-9][a-zA-Z0-9 ._-]*$/.test(title) && !/^(true|false|null|yes|no|on|off|\d+)$/i.test(title)) {
    return title;
  }
  if (rng.chance(0.35) && !title.includes('\n') && !title.includes('\t') && !title.includes('\\')) {
    return `'${title.replaceAll("'", "''")}'`;
  }
  return JSON.stringify(title);
}

/** Generates a damaged issue file whose behavior matches identically between Rust and Blood. */
function buildDamagedContent(rng, prefix) {
  const kind = rng.int(16);
  const base = 'title: Broken\nstatus: todo\ntype: task\ncreated_at: 2020-01-01T00:00:01Z\n';
  switch (kind) {
    case 0: return { content: '' };
    case 1: return { content: 'Just markdown without frontmatter.\n' };
    case 2: return { content: `---\n${base}` };
    case 3: return { content: '---\n---\n' };
    case 4: return { content: '---\ntitle: Only title\n---\n' };
    case 5: return { content: '---\ntitle: Bad\nstatus: Todo\ntype: story\npriority: P1\ncreated_at: yesterday\n---\n' };
    case 6: return { content: '---\ntitle: Bad date\nstatus: todo\ntype: task\ncreated_at: 2026-02-30T00:00:00Z\n---\n' };
    case 7: return { content: '---\ntitle: Offset\nstatus: todo\ntype: task\ncreated_at: 2026-01-01T02:00:00+02:00\n---\n' };
    case 8: return { content: '---\ntitle: Fraction\nstatus: todo\ntype: task\ncreated_at: 2026-01-01T00:00:00.5Z\n---\n' };
    case 9: return { content: '---\ntitle: Missing closed_at\nstatus: done\ntype: task\ncreated_at: 2020-01-01T00:00:01Z\n---\n' };
    case 10: return { content: `---\n${base}closed_at: 2020-01-02T00:00:00Z\n---\n` };
    case 11: return { content: '---\ntitle:\nstatus: todo\ntype: task\ncreated_at: 2020-01-01T00:00:01Z\n---\n' };
    case 12: return { content: '---\ntitle: 123\nstatus: todo\ntype: task\ncreated_at: 2020-01-01T00:00:01Z\n---\n' };
    case 13: return { content: `---\n${base}tags: scalar-not-list\n---\n` };
    case 14: return { content: `---\n${base}tags:\n  - dup\n  - dup\n---\n` };
    default: {
      const valid = Buffer.from(`---\n${base}---\n\n`);
      return { hex: Buffer.concat([valid, Buffer.from([0xff, 0x0a])]).toString('hex') };
    }
  }
}

/** Generates a single CLI or MCP `create` operation. */
function makeCreateOp(rng, model, ctx, useMcp) {
  const freePriorities = PRIORITIES.filter((p) => !model.usedCreatedPriorities.has(p));
  const mustFail = freePriorities.length === 0;
  const wantInvalid = mustFail || rng.chance(0.15);

  const title = wantInvalid && rng.chance(0.35)
    ? rng.pick(['', 'line1\nline2'])
    : rng.pick(TRICKY_TITLES);
  const type = wantInvalid && rng.chance(0.3) ? 'story' : rng.pick(TYPES);
  const status = wantInvalid && rng.chance(0.3) ? 'open' : rng.pick(STATUSES);
  const priority = mustFail || (wantInvalid && rng.chance(0.3))
    ? 'urgent'
    : rng.pick(freePriorities);

  const tags = [];
  if (rng.chance(0.55)) {
    if (wantInvalid && rng.chance(0.25)) tags.push('Bad Tag');
    else {
      const count = 1 + rng.int(2);
      for (let i = 0; i < count; i += 1) tags.push(rng.pick(TAGS));
    }
  }

  const cleanIssues = model.issues.filter((it) => !it.damaged && !it.duplicate);
  let parent = null;
  const blockedBy = [];
  const related = [];
  let discoveredFrom = null;

  const canPoint = (target) => {
    const inc = model.incomingCreated.get(target.handle);
    return !inc || inc.size === 0;
  };
  const validTargets = cleanIssues.filter(canPoint);
  const fixedTargets = validTargets.filter((it) => !it.isCreated);

  if (wantInvalid && rng.chance(0.35)) {
    parent = rng.pick([`${model.prefix}-zzzzzz`, 'nonsense']);
  } else if (validTargets.length > 0 && rng.chance(0.4)) {
    const epics = validTargets.filter((it) => it.type === 'epic');
    const pool = epics.length > 0 && rng.chance(0.75) ? epics : validTargets;
    const chosen = rng.pick(pool);
    // Avoid creating open_under_closed on a second created issue if one already has findings.
    const wouldFind = CLOSED_STATUSES.includes(chosen.status) && OPEN_STATUSES.includes(status);
    if (!wouldFind || model.createdWithFindings.size === 0) parent = chosen.handle;
  }

  if (fixedTargets.length > 0 && rng.chance(0.35)) {
    const chosen = rng.pick(fixedTargets);
    blockedBy.push(chosen.handle);
    if (rng.chance(0.2)) blockedBy.push(chosen.handle); // duplicate value test
  }
  if (fixedTargets.length > 0 && rng.chance(0.3)) {
    const chosen = rng.pick(fixedTargets);
    related.push(chosen.handle);
  }
  if (validTargets.length > 0 && rng.chance(0.2)) {
    const chosen = rng.pick(validTargets);
    if (chosen.handle !== parent) discoveredFrom = chosen.handle;
  }

  const hasBody = rng.chance(0.65);
  let body = hasBody ? rng.pick(BODY_SNIPPETS) : null;
  if (wantInvalid && status === 'done' && rng.chance(0.5)) {
    body = '- [ ] Unchecked item blocks create -s done\n';
  }

  if (useMcp) {
    const args = { title };
    if (type !== 'task' || rng.chance(0.4)) args.type = type;
    if (status !== 'todo' || rng.chance(0.4)) args.status = status;
    if (priority !== 'normal' || rng.chance(0.4)) args.priority = priority;
    if (tags.length > 0) args.tags = tags;
    if (parent) args.parent = maybeUpper(rng, parent);
    if (blockedBy.length > 0) args.blocked_by = blockedBy.map((id) => maybeUpper(rng, id));
    if (related.length > 0) args.related = related.map((id) => maybeUpper(rng, id));
    if (discoveredFrom) args.discovered_from = maybeUpper(rng, discoveredFrom);
    if (body !== null) args.body = body;
    if (ctx.useDirectoryArg && rng.chance(0.5)) args.directory = '@@ROOT@@';
    return {
      kind: 'mcp',
      message: { tool: 'create_issue', arguments: args },
    };
  }

  const asJson = rng.chance(0.55);
  const args = [];
  if (asJson && rng.chance(0.6)) args.push('--json');
  args.push('create');
  if (asJson && !args.includes('--json')) args.push('--json');
  if (type !== 'task' || rng.chance(0.4)) {
    if (rng.chance(0.3)) args.push(`--type=${type}`);
    else args.push(rng.chance(0.5) ? '-t' : '--type', type);
  }
  if (status !== 'todo' || rng.chance(0.4)) {
    if (rng.chance(0.25)) args.push(`-s${status}`);
    else args.push(rng.chance(0.5) ? '-s' : '--status', status);
  }
  if (priority !== 'normal' || rng.chance(0.4)) {
    args.push(rng.chance(0.5) ? '-p' : '--priority', priority);
  }
  for (const t of tags) args.push('--tag', t);
  if (parent) args.push('--parent', maybeUpper(rng, parent));
  for (const b of blockedBy) args.push('--blocked-by', maybeUpper(rng, b));
  for (const r of related) args.push('--related', maybeUpper(rng, r));
  if (discoveredFrom) args.push('--discovered-from', maybeUpper(rng, discoveredFrom));

  let stdin;
  if (body !== null) {
    if (rng.chance(0.35)) {
      args.push('--body', '-');
      stdin = body;
    } else {
      args.push('--body', body);
    }
  }
  if (title.startsWith('-')) args.push('--');
  args.push(title);

  return {
    kind: 'cli',
    subcommand: 'create',
    args,
    ...(stdin !== undefined ? { stdin } : {}),
    cwd: ctx.hasSubdir && rng.chance(0.2) ? 'sub' : '.',
  };
}

/** Extracts a unique non-empty substring from `body` for `--replace-old`. */
function pickUniqueSlice(rng, body) {
  const lines = body.split(/\r?\n/).map((l) => l.trim()).filter((l) => l.length >= 3);
  const candidates = [];
  for (const line of lines) {
    const first = body.indexOf(line);
    if (first >= 0 && body.indexOf(line, first + 1) < 0) candidates.push(line);
  }
  if (candidates.length === 0) return null;
  return rng.pick(candidates);
}

/** Generates a rich `update` / `update_issue` operation with mixtures of options. */
function makeUpdateOp(rng, model, ctx, useMcp) {
  const unknownTarget = model.issues.length === 0 || rng.chance(0.08);
  const target = unknownTarget ? null : rng.pick(model.issues);
  const targetId = target
    ? maybeUpper(rng, target.handle)
    : rng.pick([`${model.prefix}-zzzzzz`, 'not-an-id']);

  const opts = {};
  let stdin = undefined;
  let usedStdin = false;

  // Occasionally test empty update or conflicting usage options.
  if (rng.chance(0.05)) {
    if (useMcp) {
      return {
        kind: 'mcp',
        message: { tool: 'update_issue', arguments: { id: targetId } },
      };
    }
    return {
      kind: 'cli',
      subcommand: 'update',
      args: rng.chance(0.5) ? ['--json', 'update', targetId] : ['update', targetId],
    };
  }

  if (rng.chance(0.05) && target) {
    const refId = `${model.prefix}-000000`;
    const conflict = rng.int(4);
    if (useMcp) {
      const conflictArgs = conflict === 0
        ? { id: targetId, parent: refId, no_parent: true }
        : conflict === 1
          ? { id: targetId, discovered_from: refId, no_discovered_from: true }
          : conflict === 2
            ? { id: targetId, handoff: '- note', no_handoff: true }
            : { id: targetId, replace_old: ['a', 'b'], replace_new: ['c'] };
      return {
        kind: 'mcp',
        message: { tool: 'update_issue', arguments: conflictArgs },
      };
    }
    const conflictFlags = conflict === 0
      ? ['--parent', refId, '--no-parent']
      : conflict === 1
        ? ['--discovered-from', refId, '--no-discovered-from']
        : conflict === 2
          ? ['--handoff', '- note', '--no-handoff']
          : ['--replace-old', 'a', '--replace-old', 'b', '--replace-new', 'c'];
    return {
      kind: 'cli',
      subcommand: 'update',
      args: [
        ...(rng.chance(0.5) ? ['--json'] : []),
        'update', targetId, ...conflictFlags,
      ],
    };
  }

  // Occasionally test reading stdin twice on CLI (`--body - --append -`).
  if (!useMcp && target && rng.chance(0.03)) {
    return {
      kind: 'cli',
      subcommand: 'update',
      args: [...(rng.chance(0.5) ? ['--json'] : []), 'update', targetId, '--body', '-', '--append', '-'],
      stdin: 'stdin text\n',
    };
  }

  // Occasionally test non-UTF-8 stdin on CLI create/update.
  if (!useMcp && target && rng.chance(0.02)) {
    const flag = rng.pick(['--body', '--append', '--handoff']);
    return {
      kind: 'cli',
      subcommand: 'update',
      args: [...(rng.chance(0.5) ? ['--json'] : []), 'update', targetId, flag, '-'],
      stdinHex: '61ff0a',
    };
  }

  // Occasionally test all four body stages combined in one command (body -> replace -> append -> handoff).
  if (target && rng.chance(0.06)) {
    const combo = {
      body: 'Stage one body.\n\n- [ ] Task A\n',
      replace_old: ['- [ ] Task A'],
      replace_new: ['- [x] Task A'],
      append: '## Summary of Changes\n\nAll done.',
      ...(rng.chance(0.5) ? { handoff: '- Combo handoff note.' } : { no_handoff: true }),
      ...(rng.chance(0.5) ? { status: 'done' } : {}),
    };
    if (useMcp) {
      const args = { id: targetId, ...combo };
      if (ctx.useDirectoryArg && rng.chance(0.5)) args.directory = '@@ROOT@@';
      return { kind: 'mcp', message: { tool: 'update_issue', arguments: args } };
    }
    const args = [
      ...(rng.chance(0.55) ? ['--json'] : []),
      'update', targetId,
      '--body', combo.body,
      '--replace-old', combo.replace_old[0], '--replace-new', combo.replace_new[0],
      '--append', combo.append,
      ...(combo.handoff ? ['--handoff', combo.handoff] : ['--no-handoff']),
      ...(combo.status ? ['-s', combo.status] : []),
    ];
    return { kind: 'cli', subcommand: 'update', args };
  }

  const actions = rng.shuffle([
    'status', 'type', 'priority', 'title', 'tags', 'parent',
    'blocked_by', 'related', 'discovered_from', 'body', 'replace', 'append', 'handoff',
  ]);
  const count = 1 + rng.int(4);
  const chosen = new Set(actions.slice(0, count));

  // If testing replace + close, check off an unchecked task and close in one shot!
  if (target && target.hasUnchecked && rng.chance(0.35)) {
    chosen.add('replace');
    chosen.add('status');
  }

  const others = model.issues.filter((it) => !target || it.handle !== target.handle);
  const cleanOthers = others.filter((it) => !it.damaged && !it.duplicate);

  if (chosen.has('title')) {
    opts.title = rng.chance(0.08) ? rng.pick(['', 'bad\nline']) : rng.pick(TRICKY_TITLES);
  }
  if (chosen.has('status')) {
    let candidateStatus = rng.chance(0.06) ? 'bogus' : rng.pick(STATUSES);
    if (target) {
      // Avoid creating open_under_closed on a second created issue.
      const parentObj = target.parent ? model.byHandle.get(target.parent) : null;
      if (
        target.isCreated &&
        OPEN_STATUSES.includes(candidateStatus) &&
        parentObj &&
        CLOSED_STATUSES.includes(parentObj.status) &&
        model.createdWithFindings.size > 0 &&
        !model.createdWithFindings.has(target.handle)
      ) {
        candidateStatus = rng.pick(CLOSED_STATUSES);
      }
      // Avoid closing an issue whose open created child would become a 2nd created issue with findings.
      if (CLOSED_STATUSES.includes(candidateStatus)) {
        const openCreatedChildren = model.issues.filter(
          (it) => it.isCreated && it.parent === target.handle && OPEN_STATUSES.includes(it.status),
        );
        const wouldAdd = openCreatedChildren.filter((c) => !model.createdWithFindings.has(c.handle)).length;
        if (model.createdWithFindings.size + wouldAdd > 1) {
          candidateStatus = rng.pick(OPEN_STATUSES);
        }
      }
    }
    opts.status = candidateStatus;
    if (CLOSED_STATUSES.includes(opts.status) && rng.chance(0.4)) {
      opts.force = true;
    }
  }
  if (chosen.has('type')) {
    opts.type = rng.chance(0.06) ? 'story' : rng.pick(TYPES);
  }
  if (chosen.has('priority')) {
    if (target?.isCreated) {
      const free = PRIORITIES.filter(
        (p) => p === target.priority || !model.usedCreatedPriorities.has(p),
      );
      if (free.length > 0) opts.priority = rng.pick(free);
    } else {
      opts.priority = rng.chance(0.06) ? 'urgent' : rng.pick(PRIORITIES);
    }
  }
  if (chosen.has('tags')) {
    if (rng.chance(0.7)) {
      opts.add_tag = rng.chance(0.08)
        ? ['Bad Tag']
        : rng.shuffle(TAGS).slice(0, 1 + rng.int(2));
    }
    if (rng.chance(0.6)) {
      const existing = target?.tags ?? [];
      opts.remove_tag = existing.length > 0 && rng.chance(0.75)
        ? [rng.pick(existing)]
        : [rng.pick(TAGS)];
      if (opts.add_tag && rng.chance(0.2)) {
        // Test adding and removing the same tag in one command.
        opts.remove_tag.push(opts.add_tag[0]);
      }
    }
  }
  if (chosen.has('parent')) {
    if (target?.parent && rng.chance(0.45)) {
      opts.no_parent = true;
    } else if (cleanOthers.length > 0) {
      const nextStatus = opts.status && STATUSES.includes(opts.status) ? opts.status : target?.status;
      const allowed = cleanOthers.filter((o) => {
        if (!canLink(model, target?.handle, o.handle, false)) return false;
        // Don't create open_under_closed on a 2nd created issue.
        if (
          target?.isCreated &&
          OPEN_STATUSES.includes(nextStatus) &&
          CLOSED_STATUSES.includes(o.status) &&
          model.createdWithFindings.size > 0 &&
          !model.createdWithFindings.has(target.handle)
        ) {
          return false;
        }
        return true;
      });
      if (allowed.length > 0) {
        const epics = allowed.filter((o) => o.type === 'epic');
        const pickFrom = epics.length > 0 && rng.chance(0.7) ? epics : allowed;
        opts.parent = maybeUpper(rng, rng.pick(pickFrom).handle);
      } else {
        opts.no_parent = true;
      }
    }
  }
  if (chosen.has('blocked_by')) {
    if (target?.blockedBy.length > 0 && rng.chance(0.5)) {
      opts.remove_blocked_by = [maybeUpper(rng, rng.pick(target.blockedBy))];
    }
    if (cleanOthers.length > 0 && rng.chance(0.7)) {
      const allowed = cleanOthers.filter((o) => canLink(model, target?.handle, o.handle, true));
      if (allowed.length > 0) {
        opts.add_blocked_by = [maybeUpper(rng, rng.pick(allowed).handle)];
      } else if (target && rng.chance(0.2)) {
        opts.add_blocked_by = [targetId]; // self-reference error
      }
    }
  }
  if (chosen.has('related')) {
    // Include reverse-side related targets to test multi-file removal!
    const reverseRelated = model.issues
      .filter((it) => target && it.related.includes(target.handle))
      .map((it) => it.handle);
    const removable = [...(target?.related ?? []), ...reverseRelated];
    if (removable.length > 0 && rng.chance(0.55)) {
      opts.remove_related = [maybeUpper(rng, rng.pick(removable))];
    }
    if (cleanOthers.length > 0 && rng.chance(0.65)) {
      const allowed = cleanOthers.filter((o) => canLink(model, target?.handle, o.handle, true));
      if (allowed.length > 0) {
        opts.add_related = [maybeUpper(rng, rng.pick(allowed).handle)];
      }
    }
  }
  if (chosen.has('discovered_from')) {
    if (target?.discoveredFrom && rng.chance(0.5)) {
      opts.no_discovered_from = true;
    } else if (cleanOthers.length > 0) {
      const allowed = cleanOthers.filter((o) => canLink(model, target?.handle, o.handle, false));
      if (allowed.length > 0) {
        opts.discovered_from = maybeUpper(rng, rng.pick(allowed).handle);
      }
    }
  }

  // Body edits: body -> replace -> append -> handoff (combined in the same command!).
  let effectiveBody = target?.body ?? '';
  if (chosen.has('body')) {
    opts.body = rng.pick(BODY_SNIPPETS);
    effectiveBody = opts.body;
  }
  if (chosen.has('replace')) {
    const olds = [];
    const news = [];
    if (rng.chance(0.12)) {
      olds.push('text-that-does-not-exist');
      news.push('replacement');
    } else if (rng.chance(0.08)) {
      olds.push('');
      news.push('x');
    } else if (rng.chance(0.12) && effectiveBody.includes(' ')) {
      // Ambiguous match (likely occurs multiple times in body).
      olds.push(' ');
      news.push('_');
    } else {
      const slice = pickUniqueSlice(rng, effectiveBody);
      if (slice) {
        const rep = slice.includes('- [ ]')
          ? slice.replace('- [ ]', '- [x]')
          : `${slice} [edited]`;
        olds.push(slice);
        news.push(rep);
        if (rng.chance(0.35)) {
          // Chained second replacement acting on the first replacement's result!
          olds.push(rep);
          news.push(`${rep} (step2)`);
        }
      } else {
        olds.push('- [');
        news.push('x');
      }
    }
    opts.replace_old = olds;
    opts.replace_new = news;
  }
  if (chosen.has('append')) {
    opts.append = rng.pick([
      'Appended note.',
      '- [ ] Appended task',
      '## Summary of Changes\n\nImplemented and verified.',
      'Needle in appended line with Ünïcode.',
    ]);
  }
  if (chosen.has('handoff')) {
    if (target?.hasHandoff && rng.chance(0.45)) {
      opts.no_handoff = true;
    } else if (rng.chance(0.18)) {
      opts.handoff = rng.pick(INVALID_HANDOFF_NOTES);
    } else {
      opts.handoff = rng.pick(HANDOFF_NOTES);
    }
  }

  // Guarantee at least one option so we test real updates.
  if (Object.keys(opts).length === 0) {
    opts.append = 'Fallback note.';
  }

  if (useMcp) {
    const args = { id: targetId, ...opts };
    if (ctx.useDirectoryArg && rng.chance(0.5)) args.directory = '@@ROOT@@';
    return {
      kind: 'mcp',
      message: { tool: 'update_issue', arguments: args },
    };
  }

  const asJson = rng.chance(0.55);
  const args = [];
  if (asJson) args.push('--json');
  args.push('update', targetId);
  if (opts.title !== undefined) args.push('--title', opts.title);
  if (opts.status !== undefined) args.push(rng.chance(0.5) ? '-s' : '--status', opts.status);
  if (opts.type !== undefined) args.push(rng.chance(0.5) ? '-t' : '--type', opts.type);
  if (opts.priority !== undefined) args.push(rng.chance(0.5) ? '-p' : '--priority', opts.priority);
  for (const t of opts.add_tag ?? []) args.push('--add-tag', t);
  for (const t of opts.remove_tag ?? []) args.push('--remove-tag', t);
  if (opts.parent !== undefined) args.push('--parent', opts.parent);
  if (opts.no_parent) args.push('--no-parent');
  for (const b of opts.add_blocked_by ?? []) args.push('--add-blocked-by', b);
  for (const b of opts.remove_blocked_by ?? []) args.push('--remove-blocked-by', b);
  for (const r of opts.add_related ?? []) args.push('--add-related', r);
  for (const r of opts.remove_related ?? []) args.push('--remove-related', r);
  if (opts.discovered_from !== undefined) args.push('--discovered-from', opts.discovered_from);
  if (opts.no_discovered_from) args.push('--no-discovered-from');
  if (opts.body !== undefined) {
    if (!usedStdin && rng.chance(0.35)) {
      args.push('--body', '-');
      stdin = opts.body;
      usedStdin = true;
    } else {
      args.push('--body', opts.body);
    }
  }
  for (let i = 0; i < (opts.replace_old?.length ?? 0); i += 1) {
    args.push('--replace-old', opts.replace_old[i], '--replace-new', opts.replace_new[i]);
  }
  if (opts.append !== undefined) {
    if (!usedStdin && rng.chance(0.35)) {
      args.push('--append', '-');
      stdin = opts.append;
      usedStdin = true;
    } else {
      args.push('--append', opts.append);
    }
  }
  if (opts.handoff !== undefined) {
    if (!usedStdin && rng.chance(0.35)) {
      args.push('--handoff', '-');
      stdin = opts.handoff;
      usedStdin = true;
    } else {
      args.push('--handoff', opts.handoff);
    }
  }
  if (opts.no_handoff) args.push('--no-handoff');
  if (opts.force) args.push('--force');

  return {
    kind: 'cli',
    subcommand: 'update',
    args,
    ...(stdin !== undefined ? { stdin } : {}),
    cwd: ctx.hasSubdir && rng.chance(0.2) ? 'sub' : '.',
  };
}

/** Generates a `list` / `list_issues` operation with realistic filter mixes (0..4 filters). */
function makeListOp(rng, model, ctx, useMcp) {
  const opts = {};
  const mode = rng.int(100);
  if (mode < 30) {
    // Broad listings that return many issues and heavily test ordering & readiness.
    const sub = rng.int(3);
    if (sub === 1) opts.all = true;
    else if (sub === 2) opts.ready = true;
  } else {
    // Pick 1..2 filters usually, or 3..4 filters occasionally.
    const filterCount = mode < 75 ? (1 + rng.int(2)) : (3 + rng.int(2));
    const pool = rng.shuffle([
      'all', 'ready', 'status', 'type', 'priority', 'tags', 'not_tags', 'parent', 'search',
    ]).slice(0, filterCount);
    const chosen = new Set(pool);
    if (chosen.has('all')) opts.all = true;
    if (chosen.has('ready')) opts.ready = true;
    if (chosen.has('status')) {
      opts.status = rng.shuffle(STATUSES).slice(0, 1 + rng.int(2));
    }
    if (chosen.has('type')) {
      opts.type = rng.shuffle(TYPES).slice(0, 1 + rng.int(2));
    }
    if (chosen.has('priority')) {
      opts.priority = rng.shuffle(PRIORITIES).slice(0, 1 + rng.int(2));
    }
    if (chosen.has('tags')) {
      opts.tags = rng.shuffle(TAGS).slice(0, 1 + rng.int(2));
    }
    if (chosen.has('not_tags')) {
      opts.not_tags = rng.shuffle(TAGS).slice(0, 1 + rng.int(2));
    }
    if (chosen.has('parent')) {
      if (model.issues.length > 0 && rng.chance(0.85)) {
        const epics = model.issues.filter((it) => it.type === 'epic');
        const picked = epics.length > 0 && rng.chance(0.7) ? rng.pick(epics) : rng.pick(model.issues);
        opts.parent = maybeUpper(rng, picked.handle);
      } else {
        opts.parent = `${model.prefix}-zzzzzz`;
      }
    }
    if (chosen.has('search')) {
      opts.search = rng.pick([
        '',
        'needle',
        'NEEDLE',
        'üNÏCODE',
        '日本',
        '🩸',
        'MARKER_CENTER',
        'MARKER_START',
        'MARKER_END',
        'resume',
        '\ntwo',
        '   \t   ',
        'First paragraph.\n\nsecond',
        '[a-z]',
        '$&',
        'step',
        'nonexistent-needle-xyz',
      ]);
    }
  }

  if (useMcp) {
    if (rng.chance(0.04)) opts.directory = 'relative/path';
    else if (ctx.nestedInited && rng.chance(0.25)) opts.directory = '@@ROOT@@/nested';
    else if (ctx.useDirectoryArg && rng.chance(0.5)) opts.directory = '@@ROOT@@';
    return {
      kind: 'mcp',
      message: { tool: 'list_issues', arguments: opts },
    };
  }

  const args = [];
  if (rng.chance(0.55)) args.push('--json');
  args.push('list');
  if (opts.all) args.push('--all');
  if (opts.ready) args.push('--ready');
  for (const s of opts.status ?? []) args.push(rng.chance(0.5) ? '-s' : '--status', s);
  for (const t of opts.type ?? []) args.push(rng.chance(0.5) ? '-t' : '--type', t);
  for (const p of opts.priority ?? []) args.push(rng.chance(0.5) ? '-p' : '--priority', p);
  for (const tag of opts.tags ?? []) args.push('--tag', tag);
  for (const tag of opts.not_tags ?? []) args.push('--not-tag', tag);
  if (opts.parent !== undefined) args.push('--parent', opts.parent);
  if (opts.search !== undefined) args.push('--search', opts.search);

  return {
    kind: 'cli',
    subcommand: 'list',
    args,
    cwd: ctx.hasSubdir && rng.chance(0.2) ? 'sub' : '.',
  };
}

/** Generates a `show` / `show_issues` operation. */
function makeShowOp(rng, model, ctx, useMcp) {
  const ids = [];
  if (model.issues.length === 0 || rng.chance(0.1)) {
    ids.push(rng.pick([`${model.prefix}-zzzzzz`, 'nonsense']));
  } else {
    const count = 1 + rng.int(Math.min(3, model.issues.length));
    for (let i = 0; i < count; i += 1) {
      ids.push(maybeUpper(rng, rng.pick(model.issues).handle));
    }
    if (rng.chance(0.1)) ids.push(`${model.prefix}-zzzzzz`);
  }

  if (useMcp) {
    const args = { ids };
    if (ctx.useDirectoryArg && rng.chance(0.5)) args.directory = '@@ROOT@@';
    return { kind: 'mcp', message: { tool: 'show_issues', arguments: args } };
  }
  return {
    kind: 'cli',
    subcommand: 'show',
    args: [...(rng.chance(0.55) ? ['--json'] : []), 'show', ...ids],
    cwd: ctx.hasSubdir && rng.chance(0.2) ? 'sub' : '.',
  };
}

/** Generates a `delete` / `delete_issue` operation. */
function makeDeleteOp(rng, model, ctx, useMcp) {
  const id = model.issues.length > 0 && rng.chance(0.88)
    ? maybeUpper(rng, rng.pick(model.issues).handle)
    : `${model.prefix}-zzzzzz`;
  if (useMcp) {
    const args = { id };
    if (ctx.useDirectoryArg && rng.chance(0.5)) args.directory = '@@ROOT@@';
    return { kind: 'mcp', message: { tool: 'delete_issue', arguments: args } };
  }
  return {
    kind: 'cli',
    subcommand: 'delete',
    args: [...(rng.chance(0.55) ? ['--json'] : []), 'delete', id],
    cwd: ctx.hasSubdir && rng.chance(0.2) ? 'sub' : '.',
  };
}

/** Generates a `check` / `check --fix` / `check_issues` operation. */
function makeCheckOp(rng, ctx, useMcp) {
  const fix = rng.chance(0.45);
  if (useMcp) {
    const args = fix ? { fix: true } : {};
    if (ctx.nestedInited && rng.chance(0.2)) args.directory = '@@ROOT@@/nested';
    else if (ctx.useDirectoryArg && rng.chance(0.5)) args.directory = '@@ROOT@@';
    return { kind: 'mcp', message: { tool: 'check_issues', arguments: args } };
  }
  const args = [];
  if (rng.chance(0.55)) args.push('--json');
  args.push('check');
  if (fix) args.push('--fix');
  return {
    kind: 'cli',
    subcommand: 'check',
    args,
    cwd: ctx.hasSubdir && rng.chance(0.2) ? 'sub' : '.',
  };
}

/** Generates a realistic hand edit between commands (damaged headers, CRLF, duplicates, etc.). */
function makeHandEditOp(rng, model, ctx) {
  if (!model.initialized) return null;

  const fixedIssues = model.issues.filter((it) => !it.isCreated);
  const singleCopyIssues = model.issues.filter((it) => !it.duplicate);
  const canHarmCreated = model.createdWithFindings.size === 0;
  // Also avoid harming/flipping an issue if doing so would trigger findings on a second created issue.
  const harmable = singleCopyIssues.filter((it) => {
    const selfCreated = it.isCreated && !model.createdWithFindings.has(it.handle);
    const deps = model.incomingCreated.get(it.handle) ?? new Set();
    const extraCreated = [...deps].filter((d) => !model.createdWithFindings.has(d)).length;
    const totalNew = (selfCreated ? 1 : 0) + extraCreated;
    return model.createdWithFindings.size + totalNew <= 1;
  });
  const cleanSingle = harmable.filter((it) => !it.damaged);

  const roll = rng.int(100);

  // 1. Add a new hand-written fixed-ID issue (often early or to grow the graph).
  if (roll < 28 || model.issues.length < 2) {
    const id = allocateFixedId(ctx, model.prefix);
    if (id) {
      const { relPath, content, mode } = buildFixedIssueFile(rng, model, ctx, id);
      return {
        kind: 'hand-edit',
        action: `add fixed issue ${relPath}`,
        changes: [{ type: 'write', path: relPath, content, mode }],
      };
    }
  }

  // 2. Transform an existing issue: CRLF, unknown keys, body edits, duplicate handoffs, cycles.
  if (roll < 50 && cleanSingle.length > 0) {
    const target = rng.pick(cleanSingle);
    const loc = target.locations[0].rel;
    const sub = rng.int(6);
    if (sub === 0) {
      return {
        kind: 'hand-edit',
        action: `convert ${loc} to CRLF`,
        changes: [{ type: 'transform', path: loc, kind: 'crlf', keepMode: true }],
      };
    }
    if (sub === 1) {
      return {
        kind: 'hand-edit',
        action: `convert ${loc} to mixed line endings`,
        changes: [{ type: 'transform', path: loc, kind: 'mixed-endings', keepMode: true }],
      };
    }
    if (sub === 2 && (!target.isCreated || canHarmCreated || model.createdWithFindings.has(target.handle))) {
      const keyNum = (ctx.nextUnknownKey += 1);
      return {
        kind: 'hand-edit',
        action: `add unknown key to ${loc}`,
        changes: [{
          type: 'transform',
          path: loc,
          kind: 'add-unknown-key',
          lines: `extra_${keyNum}: 5\ncustom_${keyNum}:\n  nested: value\n  items:\n    - item`,
          keepMode: true,
        }],
      };
    }
    if (sub === 3) {
      const extra = rng.pick([
        '- [ ] Hand-added task\n\n```sh\n- [ ] Fenced task\n```',
        '## Handoff (2020-05-01T00:00:00Z)\n\n- Hand-edited note A\n\n## Handoff (2020-05-02T00:00:00Z)\n\n- Hand-edited note B',
        '## Handoff\n\n- Undated hand-edited note.',
        '- list item\n\n  ```\n  - [ ] Indented fence task\n  ```',
      ]);
      return {
        kind: 'hand-edit',
        action: `append hand-edited body content to ${loc}`,
        changes: [{ type: 'transform', path: loc, kind: 'add-body-text', text: extra, keepMode: true }],
      };
    }
    if (sub === 4 && fixedIssues.length >= 2) {
      // Hand-create related_both_sides or cycle between two fixed-ID issues.
      const pair = rng.shuffle(fixedIssues.filter((it) => !it.damaged && !it.duplicate)).slice(0, 2);
      if (pair.length === 2) {
        const kind = rng.chance(0.5) ? 'add-related-raw' : 'add-blocked-by-raw';
        return {
          kind: 'hand-edit',
          action: `hand-link ${pair[0].handle} -> ${pair[1].handle} (${kind})`,
          changes: [{ type: 'transform', path: pair[0].locations[0].rel, kind, target: pair[1].handle }],
        };
      }
    }
    return {
      kind: 'hand-edit',
      action: `chmod ${loc}`,
      changes: [{ type: 'chmod', path: loc, mode: rng.pick([0o644, 0o664, 0o755, 0o444, 0o000]) }],
    };
  }

  // 3. Damage a header.
  if (roll < 64 && harmable.length > 0) {
    const target = rng.pick(harmable);
    const loc = target.locations[0].rel;
    const damaged = buildDamagedContent(rng, model.prefix);
    return {
      kind: 'hand-edit',
      action: `damage header of ${loc}`,
      changes: [{ type: 'write', path: loc, ...damaged, mode: 0o644 }],
    };
  }

  // 4. Misplace a file (move between .zban/ and .zban/archive/, or flip status without moving).
  if (roll < 74 && cleanSingle.length > 0) {
    const target = rng.pick(cleanSingle);
    const loc = target.locations[0];
    if (rng.chance(0.5)) {
      const dest = loc.archived ? `.zban/${target.handle}.md` : `.zban/archive/${target.handle}.md`;
      return {
        kind: 'hand-edit',
        action: `misplace ${loc.rel} -> ${dest}`,
        changes: [{ type: 'move', from: loc.rel, to: dest }],
      };
    }
    const newStatus = loc.archived ? 'todo' : 'done';
    return {
      kind: 'hand-edit',
      action: `flip status of ${loc.rel} to ${newStatus} without moving`,
      changes: [{ type: 'transform', path: loc.rel, kind: 'flip-status', status: newStatus }],
    };
  }

  // 5. Create duplicate ID in .zban/ and .zban/archive/.
  if (roll < 82 && harmable.length > 0) {
    const target = rng.pick(harmable);
    const loc = target.locations[0];
    const other = loc.archived ? `.zban/${target.handle}.md` : `.zban/archive/${target.handle}.md`;
    if (rng.chance(0.5)) {
      return {
        kind: 'hand-edit',
        action: `duplicate ${loc.rel} -> ${other}`,
        changes: [{ type: 'copy', from: loc.rel, to: other }],
      };
    }
    const dupContent = loc.archived
      ? `---\ntitle: Active copy\nstatus: todo\ntype: task\ncreated_at: 2020-01-01T00:00:01Z\n---\n`
      : `---\ntitle: Archive copy\nstatus: done\ntype: task\ncreated_at: 2020-01-01T00:00:01Z\nclosed_at: 2020-01-02T00:00:00Z\n---\n`;
    return {
      kind: 'hand-edit',
      action: `write conflicting duplicate ${other}`,
      changes: [{ type: 'write', path: other, content: dupContent, mode: 0o644 }],
    };
  }

  // 6. Leftover .zban-*.tmp files (and .other.tmp).
  if (roll < 90) {
    const hex = Array.from({ length: 16 }, () => '0123456789abcdef'[rng.int(16)]).join('');
    const dir = rng.chance(0.5) ? '.zban' : '.zban/archive';
    const name = rng.chance(0.75) ? `.zban-${hex}.tmp` : '.other.tmp';
    return {
      kind: 'hand-edit',
      action: `add leftover temp file ${dir}/${name}`,
      changes: [{ type: 'write', path: `${dir}/${name}`, content: 'partial write', mode: 0o600 }],
    };
  }

  // Occasional temporary config.toml corruption (and repair on next hand-edit).
  if (ctx.configBroken) {
    ctx.configBroken = false;
    return {
      kind: 'hand-edit',
      action: 'repair .zban/config.toml',
      changes: [{
        type: 'write',
        path: '.zban/config.toml',
        content: `format_version = 1\nprefix = "${ctx.prefix}"\n`,
        mode: 0o644,
      }],
    };
  }
  if (roll >= 97 && !ctx.configBroken) {
    ctx.configBroken = true;
    const badCfg = rng.pick([
      '',
      'format_version = 2\nprefix = "zb"\n',
      'format_version = 1\nprefix = "zb"\nextra = true\n',
      'format_version = \n',
    ]);
    return {
      kind: 'hand-edit',
      action: 'corrupt .zban/config.toml',
      changes: [{ type: 'write', path: '.zban/config.toml', content: badCfg, mode: 0o644 }],
    };
  }

  // 7. Odd files, symlinks, or repair existing damage/duplicates.
  const broken = model.issues.filter((it) => it.damaged || it.duplicate);
  if (broken.length > 0 && rng.chance(0.6)) {
    const target = rng.pick(broken);
    if (target.duplicate) {
      const removeLoc = rng.pick(target.locations).rel;
      return {
        kind: 'hand-edit',
        action: `remove duplicate copy ${removeLoc}`,
        changes: [{ type: 'remove', path: removeLoc }],
      };
    }
    const loc = target.locations[0];
    const fixedStatus = loc.archived ? 'done' : 'todo';
    const closedLine = loc.archived ? 'closed_at: 2020-01-02T00:00:00Z\n' : '';
    const priorityLine = target.isCreated && ctx.createdPriority.get(target.handle)
      ? `priority: ${ctx.createdPriority.get(target.handle)}\n`
      : '';
    return {
      kind: 'hand-edit',
      action: `repair damaged issue ${loc.rel}`,
      changes: [{
        type: 'write',
        path: loc.rel,
        content: `---\ntitle: Repaired\nstatus: ${fixedStatus}\ntype: task\n${priorityLine}created_at: 2020-01-01T00:00:01Z\n${closedLine}---\n\nRepaired body.\n`,
        mode: 0o644,
      }],
    };
  }

  if (model.oddFiles.length > 0 && rng.chance(0.5)) {
    const rm = rng.pick(model.oddFiles);
    return {
      kind: 'hand-edit',
      action: `remove odd entry ${rm}`,
      changes: [{ type: 'remove', path: rm }],
    };
  }

  const oddKind = rng.int(5);
  if (oddKind === 0) {
    return {
      kind: 'hand-edit',
      action: 'add .zban/README.md',
      changes: [{ type: 'write', path: '.zban/README.md', content: '# notes\n', mode: 0o644 }],
    };
  }
  if (oddKind === 1) {
    return {
      kind: 'hand-edit',
      action: 'add .zban/note.txt',
      changes: [{ type: 'write', path: '.zban/note.txt', content: 'ignored\n', mode: 0o644 }],
    };
  }
  if (oddKind === 2) {
    return {
      kind: 'hand-edit',
      action: 'add dangling symlink in .zban/',
      changes: [{ type: 'symlink', path: `.zban/${model.prefix}-00000z.md`, target: 'nonexistent.md' }],
    };
  }
  if (oddKind === 3) {
    return {
      kind: 'hand-edit',
      action: 'add directory named like an issue',
      changes: [{ type: 'mkdir', path: `.zban/${model.prefix}-00000y.md` }],
    };
  }
  return {
    kind: 'hand-edit',
    action: 'add nested file .zban/sub/ignored.md',
    changes: [{ type: 'write', path: '.zban/sub/ignored.md', content: 'ignored\n', mode: 0o644 }],
  };
}

/** Chooses the next logical operation for the session. */
function chooseOperation(rng, model, ctx, stepIndex, totalSteps) {
  // Start long MCP server before init in ~20% of sessions, or right after init otherwise.
  if (stepIndex === 0 && ctx.startMcpBeforeInit && !ctx.mcpStarted) {
    ctx.mcpStarted = true;
    return { kind: 'mcp-start', cwd: '.', extraArgs: [] };
  }

  // Run init early unless we want 1-2 pre-init commands first.
  if (!model.initialized && stepIndex >= ctx.preInitOps) {
    const args = [];
    if (rng.chance(0.5)) args.push('--json');
    args.push('init');
    if (ctx.prefix !== 'zb') args.push('--prefix', ctx.prefix);
    return { kind: 'cli', subcommand: 'init', args, cwd: '.' };
  }

  // Start the long-lived MCP session once initialized (if not already running).
  if (model.initialized && !ctx.mcpStarted) {
    ctx.mcpStarted = true;
    const useC = ctx.hasSubdir && rng.chance(0.25);
    return {
      kind: 'mcp-start',
      cwd: useC ? 'sub' : '.',
      extraArgs: useC ? ['-C', '@@ROOT@@'] : [],
    };
  }

  const useMcp = ctx.mcpStarted && rng.chance(0.38);

  // Pre-init operations test project_not_found and outside-project prime.
  if (!model.initialized) {
    if (rng.chance(0.3)) {
      return { kind: 'cli', subcommand: 'prime', args: rng.chance(0.5) ? ['--json', 'prime'] : ['prime'] };
    }
    return makeListOp(rng, model, ctx, useMcp);
  }

  // Occasional repeated init or invalid prefix init or nested init.
  if (stepIndex > 2 && rng.chance(0.03)) {
    const variant = rng.int(3);
    if (variant === 0) {
      return { kind: 'cli', subcommand: 'init', args: [...(rng.chance(0.5) ? ['--json'] : []), 'init'] };
    }
    if (variant === 1) {
      return { kind: 'cli', subcommand: 'init', args: [...(rng.chance(0.5) ? ['--json'] : []), 'init', '--prefix', 'Bad-Prefix!'] };
    }
    if (!ctx.nestedInited) {
      ctx.nestedInited = true;
      return { kind: 'cli', subcommand: 'init', args: [...(rng.chance(0.5) ? ['--json'] : []), 'init'], cwd: 'nested' };
    }
  }

  // Occasional MCP ping / tools/list or CLI prime.
  if (useMcp && rng.chance(0.06)) {
    return {
      kind: 'mcp',
      message: rng.chance(0.5) ? { method: 'ping' } : { method: 'tools/list', params: {} },
    };
  }
  if (!useMcp && rng.chance(0.04)) {
    return {
      kind: 'cli',
      subcommand: 'prime',
      args: rng.chance(0.5) ? ['--json', 'prime'] : ['prime'],
      cwd: ctx.hasSubdir && rng.chance(0.4) ? 'sub' : '.',
    };
  }

  // Ensure the project quickly gets a mix of created and fixed issues.
  if (model.issues.length < 2 && stepIndex < totalSteps - 5) {
    return rng.chance(0.55)
      ? makeCreateOp(rng, model, ctx, useMcp)
      : (makeHandEditOp(rng, model, ctx) ?? makeCreateOp(rng, model, ctx, useMcp));
  }

  const r = rng.int(100);
  if (r < 16) return makeCreateOp(rng, model, ctx, useMcp);
  if (r < 46) return makeUpdateOp(rng, model, ctx, useMcp);
  if (r < 54) return makeDeleteOp(rng, model, ctx, useMcp);
  if (r < 68) return makeListOp(rng, model, ctx, useMcp);
  if (r < 78) return makeShowOp(rng, model, ctx, useMcp);
  if (r < 88) return makeCheckOp(rng, ctx, useMcp);
  return makeHandEditOp(rng, model, ctx) ?? makeListOp(rng, model, ctx, useMcp);
}

/** Finds the first differing line between two formatted JSON snapshots. */
function firstDiff(expected, actual) {
  const a = expected.split('\n');
  const b = actual.split('\n');
  const at = a.findIndex((line, i) => line !== b[i]);
  const index = at < 0 ? Math.min(a.length, b.length) : at;
  return {
    line: index + 1,
    expected: (a[index] ?? '<end>').trim().slice(0, 400),
    actual: (b[index] ?? '<end>').trim().slice(0, 400),
  };
}

/** Formats an operation concisely for failure reports. */
function formatOp(op, index) {
  const pretty = (s) =>
    s
      .replaceAll('@@ROOT@@', '$ROOT')
      .replace(/@@ID:(\d+)(:UPPER)?@@/g, (_, n, u) => `$${n}${u ?? ''}`);
  const num = String(index + 1).padStart(2, ' ');
  if (op.kind === 'mcp-start') {
    const extra = op.extraArgs?.length ? ` ${op.extraArgs.map(pretty).join(' ')}` : '';
    return `  ${num}. [mcp-start] zban${extra} mcp (cwd: ${op.cwd ?? '.'})`;
  }
  if (op.kind === 'cli') {
    const stdinNote = op.stdinHex !== undefined
      ? ` stdin=hex:${op.stdinHex}`
      : (op.stdin !== undefined ? ` stdin=${JSON.stringify(pretty(op.stdin))}` : '');
    const cwdNote = op.cwd && op.cwd !== '.' ? ` (cwd: ${op.cwd})` : '';
    return `  ${num}. [cli] zban ${op.args.map((a) => JSON.stringify(pretty(a))).join(' ')}${stdinNote}${cwdNote}`;
  }
  if (op.kind === 'mcp') {
    return `  ${num}. [mcp] ${pretty(JSON.stringify(op.message))}`;
  }
  return `  ${num}. [hand-edit] ${pretty(op.action)}: ${pretty(JSON.stringify(op.changes))}`;
}

/** Runs one complete randomized session for `seed`, comparing after every single operation. */
async function runOneSession(seed, executables, base) {
  const rng = createRng(seed);
  const totalSteps = 25 + rng.int(11); // 25..35 operations (~30)
  const sessionDir = fs.mkdtempSync(path.join(base, `seed-${seed}-`));
  const rustRoot = path.join(sessionDir, 'rust');
  const candRoot = path.join(sessionDir, 'cand');
  fs.mkdirSync(rustRoot);
  fs.mkdirSync(candRoot);

  const hasSubdir = rng.chance(0.5);
  if (hasSubdir) {
    fs.mkdirSync(path.join(rustRoot, 'sub'));
    fs.mkdirSync(path.join(candRoot, 'sub'));
  }

  const ctx = {
    prefix: rng.chance(0.7) ? 'zb' : rng.pick(PREFIXES),
    startMcpBeforeInit: rng.chance(0.2),
    preInitOps: rng.chance(0.12) ? 1 + rng.int(2) : 0,
    useDirectoryArg: rng.chance(0.45),
    hasSubdir,
    mcpStarted: false,
    nestedInited: false,
    configBroken: false,
    nextFixed: 0,
    lastFixedSec: 0,
    nextUnknownKey: 0,
    createdPriority: new Map(),
  };

  const rustSide = { executable: executables.rust, root: rustRoot, generated: [], mcp: null };
  const candSide = { executable: executables.candidate, root: candRoot, generated: [], mcp: null };
  const started = Date.now();
  const prefixOps = [];

  try {
    for (let i = 0; i < totalSteps; i += 1) {
      const model = inspectModel(rustRoot, rustSide.generated, ctx);
      const op = chooseOperation(rng, model, ctx, i, totalSteps);
      prefixOps.push(op);

      const expected = await executeSide(rustSide, op, started);
      const actual = await executeSide(candSide, op, started);

      if (expected !== actual) {
        return {
          ok: false,
          seed,
          opsRun: i + 1,
          totalSteps,
          prefix: prefixOps,
          phase: `operation ${i + 1}`,
          expected,
          actual,
          diff: firstDiff(expected, actual),
        };
      }
    }

    // Close the long-lived MCP servers and compare exit status, stderr, stray output, and files.
    if (rustSide.mcp && candSide.mcp) {
      const [rustClose, candClose] = await Promise.all([rustSide.mcp.close(), candSide.mcp.close()]);
      const normRust = makeSessionNormalizer(rustRoot, rustSide.generated, started);
      const normCand = makeSessionNormalizer(candRoot, candSide.generated, started);
      const expected = JSON.stringify(
        normalizeTree({ close: rustClose, files: snapshot(rustRoot, normRust) }, normRust),
        null,
        1,
      );
      const actual = JSON.stringify(
        normalizeTree({ close: candClose, files: snapshot(candRoot, normCand) }, normCand),
        null,
        1,
      );
      if (expected !== actual) {
        return {
          ok: false,
          seed,
          opsRun: totalSteps,
          totalSteps,
          prefix: prefixOps,
          phase: 'mcp close',
          expected,
          actual,
          diff: firstDiff(expected, actual),
        };
      }
    }

    return { ok: true, seed, opsRun: totalSteps, totalSteps };
  } finally {
    rustSide.mcp?.kill();
    candSide.mcp?.kill();
    fs.rmSync(sessionDir, { recursive: true, force: true });
  }
}

function parseNonNegInt(text, name) {
  if (!/^\d+$/.test(text)) throw new Error(`${name} must be a non-negative integer, got ${JSON.stringify(text)}`);
  const n = Number(text);
  if (!Number.isSafeInteger(n)) throw new Error(`${name} is out of range`);
  return n;
}

async function main() {
  process.umask(0o022);
  const args = process.argv.slice(2);
  if (args.length < 1 || args.length > 3) {
    throw new Error('usage: node reference/sessions.mjs CANDIDATE [SEED] [COUNT]');
  }
  const given = path.resolve(process.env.INIT_CWD ?? '.', args[0]);
  fs.accessSync(given, fs.constants.X_OK);
  if (process.getuid() === 0) throw new Error('root can read every file, so run this as a user');

  const startSeed = args.length >= 2 ? parseNonNegInt(args[1], 'SEED') : 1;
  const count = args.length >= 3
    ? parseNonNegInt(args[2], 'COUNT')
    : (args.length === 2 ? 1 : 100);
  if (count < 1) throw new Error('COUNT must be at least 1');

  const built = buildReference();
  const tmpParent = temporaryParent();
  const base = fs.mkdtempSync(path.join(tmpParent, 'agent.'));

  const cleanup = () => {
    try {
      fs.rmSync(base, { recursive: true, force: true });
    } catch {
      // Ignore cleanup errors on exit.
    }
  };
  process.on('SIGINT', () => { cleanup(); process.exit(130); });
  process.on('SIGTERM', () => { cleanup(); process.exit(143); });

  try {
    // Symlink both executables under the same name `zban` so usage/argv0 messages match.
    const [rust, candidate] = [built, given].map((file, index) => {
      const link = path.join(base, `${index}`, 'zban');
      fs.mkdirSync(path.dirname(link));
      fs.symlinkSync(file, link);
      return link;
    });

    const seeds = Array.from({ length: count }, (_, i) => startSeed + i);
    const results = new Array(count);
    let next = 0;
    const t0 = Date.now();

    const worker = async () => {
      while (next < seeds.length) {
        const idx = next;
        next += 1;
        results[idx] = await runOneSession(seeds[idx], { rust, candidate }, base);
      }
    };

    const workers = Array.from({ length: Math.min(CONCURRENCY, count) }, () => worker());
    await Promise.all(workers);

    const elapsedMs = Date.now() - t0;
    const failures = results.filter((r) => !r.ok);
    const totalOps = results.reduce((sum, r) => sum + r.opsRun, 0);

    for (const fail of failures) {
      console.log(`DIFFERENCE in seed ${fail.seed} at ${fail.phase} (shortest prefix: ${fail.prefix.length} of ${fail.totalSteps} operations)`);
      console.log('Shortest failing prefix:');
      for (let i = 0; i < fail.prefix.length; i += 1) {
        console.log(formatOp(fail.prefix[i], i));
      }
      console.log(`First difference at line ${fail.diff.line}:`);
      console.log(`  expected (Rust):      ${fail.diff.expected}`);
      console.log(`  actual   (Candidate): ${fail.diff.actual}`);
      console.log('--- expected (Rust) ---');
      console.log(fail.expected);
      console.log('--- actual (Candidate) ---');
      console.log(fail.actual);
      console.log('');
    }

    const summary = {
      seeds: `${startSeed}..${startSeed + count - 1}`,
      sessions: count,
      passed: count - failures.length,
      failed: failures.length,
      operations: totalOps,
      elapsed_ms: elapsedMs,
    };
    console.log(JSON.stringify(summary));
    if (failures.length > 0) process.exitCode = 1;
  } finally {
    cleanup();
  }
}

if (import.meta.main) {
  main().catch((error) => {
    console.error(`broken setup: ${error.message}`);
    process.exitCode = 2;
  });
}
