// Compares a zban executable with the pinned Rust version, on the same disposable projects.
//
//   pnpm run verify:cli [CANDIDATE] [--only PREFIX]...
//
// Without a candidate it builds and compares this checkout's Rust version.
// Every expected value comes from the executable built from REFERENCE, never from the candidate.
// It prints one JSON array with a row {id, expected, actual} per case, explains each mismatch on
// stderr, and exits with 0 only when every row matches, 1 on a mismatch and 2 on broken setup.

import { spawn, spawnSync, execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseArgs } from 'node:util';
import { cases as defined } from './cases.mjs';

const REFERENCE = '9a6cbc79bd7e46907422b4ebdbb728657a1f0664';
const DEADLINE = 20_000;
const cases = defined.flatMap((test) =>
  test.loose ? [test, { ...test, id: `wording/${test.id}`, loose: false }] : [test],
);
const checkout = path.resolve(import.meta.dirname, '..');

/** Builds the pinned Rust version once, in the ignored build directory. */
function buildReference() {
  const git = (...args) => execFileSync('git', args, { cwd: checkout, maxBuffer: 2 ** 28 });
  const commit = git('rev-parse', '--verify', `${REFERENCE}^{commit}`).toString().trim();
  const root = path.join(checkout, 'target/reference', commit);
  const file = path.join(root, 'build/debug/zban');
  if (fs.existsSync(file)) return file;
  const source = path.join(root, 'source');
  fs.mkdirSync(source, { recursive: true });
  execFileSync('tar', ['-x', '-C', source], { input: git('archive', commit) });
  execFileSync('cargo', ['build', '--locked', '--jobs', '2'], {
    cwd: source,
    env: { ...process.env, CARGO_TARGET_DIR: path.join(root, 'build') },
    stdio: ['ignore', 'inherit', 'inherit'],
  });
  return file;
}

function buildCheckout() {
  execFileSync('cargo', ['build', '--locked'], {
    cwd: checkout,
    env: { ...process.env, CARGO_TARGET_DIR: path.join(checkout, 'target') },
    stdio: ['ignore', 'inherit', 'inherit'],
  });
  return path.join(checkout, 'target/debug/zban');
}

/** Everything below `root`: type, mode and content. Bytes that are not UTF-8 are kept as hex. */
function snapshot(root) {
  const files = {};
  const visit = (directory) => {
    for (const name of fs.readdirSync(directory).sort()) {
      const file = path.join(directory, name);
      const stat = fs.lstatSync(file);
      const mode = (stat.mode & 0o777).toString(8);
      const key = path.relative(root, file);
      if (stat.isSymbolicLink()) files[key] = `link to ${fs.readlinkSync(file)}`;
      else if (stat.isDirectory()) {
        files[`${key}/`] = mode;
        visit(file);
      } else {
        if (!(stat.mode & 0o400)) fs.chmodSync(file, 0o600);
        const bytes = fs.readFileSync(file);
        if (!(stat.mode & 0o400)) fs.chmodSync(file, stat.mode & 0o777);
        const text = bytes.toString('utf8');
        files[key] = [mode, Buffer.from(text).equals(bytes) ? text : { hex: bytes.toString('hex') }];
      }
    }
  };
  visit(root);
  return files;
}

function write(root, files) {
  for (const [name, content] of Object.entries(files)) {
    const file = path.join(root, name);
    if (name.endsWith('/')) {
      fs.mkdirSync(file, { recursive: true });
      continue;
    }
    fs.mkdirSync(path.dirname(file), { recursive: true });
    if (typeof content?.link === 'string') fs.symlinkSync(content.link, file);
    else fs.writeFileSync(file, content?.bytes ?? content);
    if (content?.mode !== undefined) fs.chmodSync(file, content.mode);
  }
}

/**
 * Replaces what may differ between two correct runs: the project's path, the IDs that zban
 * generated and the times it took from the clock. Anything malformed stays, and so mismatches.
 */
function normalizer(root, known, started) {
  const generated = new Map();
  return (text) =>
    text
      .replaceAll(root, '<root>')
      .replace(/\b(zb|app)-[0-9a-hjkmnp-tv-z]{6}\b/g, (id) => {
        if (known.has(id)) return id;
        if (!generated.has(id)) generated.set(id, `<new ${generated.size + 1}>`);
        return generated.get(id);
      })
      .replace(/\b\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ/g, (time) => {
        const at = Date.parse(time);
        return at >= started - 1000 && at <= Date.now() + 1000 ? '<now>' : time;
      });
}

const environment = { PATH: '/usr/bin:/bin', HOME: '/nonexistent', LANG: 'C.UTF-8' };

function runCommand(file, cwd, step, generated) {
  const args = step.args.map((arg) => arg.replace(/^\$(\d)$/, (_, n) => generated[n - 1]));
  const result = spawnSync(file, args, {
    cwd,
    input: step.stdin ?? '',
    env: environment,
    timeout: DEADLINE,
    maxBuffer: 2 ** 28,
  });
  if (result.error) throw new Error(`${file} ${args.join(' ')}: ${result.error.message}`);
  const stdout = result.stdout.toString();
  const created = args.includes('create') && result.status === 0 && stdout.match(/\b(zb|app)-\w{6}\b/);
  if (created) generated.push(created[0]);
  return { args: step.args, status: result.status ?? result.signal, stdout, stderr: result.stderr.toString() };
}

/** Sends every line at once per message, waiting for the answer to each request. */
async function runSession(file, cwd, step, generated) {
  const child = spawn(file, [...(step.args ?? []), 'mcp'], { cwd, env: environment });
  const timer = setTimeout(() => child.kill('SIGKILL'), DEADLINE);
  let output = '';
  let errors = '';
  let wake = () => {};
  let ended = false;
  child.stdout.on('data', (data) => ((output += data), wake()));
  child.stderr.on('data', (data) => (errors += data));
  child.stdin.on('error', () => {});
  const closed = new Promise((resolve, reject) => {
    child.on('error', reject);
    child.on('close', (code, signal) => ((ended = true), wake(), resolve(code ?? signal)));
  });
  const answers = () => output.split('\n').slice(0, -1).filter(Boolean);
  let expected = 0;
  const initialize = {
    method: 'initialize',
    params: {
      protocolVersion: '2025-06-18',
      capabilities: {},
      clientInfo: { name: 'reference-check', version: '0' },
    },
  };
  const messages = step.raw
    ? step.mcp
    : [initialize, { method: 'notifications/initialized', notification: true }, ...step.mcp];
  let id = 0;
  for (const message of messages) {
    if (typeof message === 'string') child.stdin.write(`${message}\n`);
    else {
      const { notification, tool, arguments: values, ...rest } = message;
      const body = tool
        ? { method: 'tools/call', params: { name: tool, arguments: values } }
        : rest;
      let line = JSON.stringify({ jsonrpc: '2.0', ...(notification ? {} : { id: ++id }), ...body });
      line = line.replace(/"\$(\d)"/g, (_, n) => `"${generated[n - 1]}"`);
      child.stdin.write(`${line}\n`);
      if (notification) continue;
    }
    expected += 1;
    while (answers().length < expected && !ended) await new Promise((resolve) => (wake = resolve));
    if (ended) break;
    const last = answers().at(-1);
    if (message.tool === 'create_issue') {
      const created = JSON.parse(last).result?.structuredContent?.id;
      if (created) generated.push(created);
    }
  }
  child.stdin.end();
  const status = await closed;
  clearTimeout(timer);
  if (status === 'SIGKILL') throw new Error(`${file}: no answer to an MCP message in ${DEADLINE} ms`);
  // The order of the keys means nothing in a message. In the text content it is kept, so
  // that it equals the document that the command line prints.
  const parsed = answers().map((line) => sorted(JSON.parse(line)));
  return { mcp: parsed, status, stderr: errors };
}

function sorted(value) {
  if (Array.isArray(value)) return value.map(sorted);
  if (value === null || typeof value !== 'object') return value;
  return Object.fromEntries(Object.keys(value).sort().map((key) => [key, sorted(value[key])]));
}

const YAML_REASON = /(invalid YAML on line \d+: )(?:(?!\\+"|\\+n| \[).)*/g;

/**
 * Hides the wording that a parser library chose: of clap and serde for arguments, and of saphyr
 * for YAML. The error code, the exit status, the line and the files must still match. Each loose
 * case also runs with its exact text, as `wording/ID`.
 */
function loosen(step) {
  const usage = (document) => {
    if (document?.error?.code !== 'usage') return false;
    document.error.message = '<wording>';
    return true;
  };
  for (const message of step.mcp ?? []) {
    const { structuredContent, content } = message.result ?? {};
    if (usage(structuredContent)) {
      const text = JSON.parse(content[0].text);
      usage(text);
      content[0].text = JSON.stringify(text);
    }
    if (message.error) message.error = { code: message.error.code };
  }
  if (step.status !== 2) return;
  if (step.stdout.startsWith('{')) {
    const document = JSON.parse(step.stdout);
    usage(document);
    step.stdout = JSON.stringify(document);
  }
  if (step.stderr) step.stderr = '<wording>';
}

/** Runs all steps of `test` with one executable, in a project of its own. */
async function observe(file, base, test) {
  const root = fs.mkdtempSync(path.join(base, 'case-'));
  write(root, test.files);
  const known = new Set(JSON.stringify([test.files, test.steps]).match(/\b(zb|app)-\w{6}\b/g));
  const normalize = normalizer(root, known, Date.now());
  const generated = [];
  const steps = [];
  for (const step of test.steps) {
    const cwd = path.join(root, step.cwd ?? '.');
    steps.push(
      step.mcp
        ? await runSession(file, cwd, step, generated)
        : runCommand(file, cwd, step, generated),
    );
    // Generated IDs decide the names, and so the order, of the files.
    steps.push({ files: snapshot(root) });
  }
  if (test.loose) steps.forEach(loosen);
  let text = normalize(JSON.stringify(steps));
  if (test.loose) text = text.replace(YAML_REASON, '$1<wording>');
  const files = (key, value) =>
    key === 'files' && value ? sorted(value) : value;
  fs.rmSync(root, { recursive: true });
  return JSON.stringify(JSON.parse(text, files), null, 1);
}

function explain({ id, expected, actual }) {
  const a = expected.split('\n');
  const b = actual.split('\n');
  const first = a.findIndex((line, i) => line !== b[i]);
  const at = first < 0 ? a.length : first;
  const cut = (line) => (line ?? '<end>').trim().slice(0, 600);
  console.error(`${id}\n  expected: ${cut(a[at])}\n  actual:   ${cut(b[at])}`);
}

async function main() {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { only: { type: 'string', multiple: true } },
  });
  if (positionals.length > 1) throw new Error('name one candidate');
  const given = positionals.length
    ? path.resolve(process.env.INIT_CWD ?? '.', positionals[0])
    : buildCheckout();
  fs.accessSync(given, fs.constants.X_OK);
  if (process.getuid() === 0) throw new Error('root can read every file, so run this as a user');

  const selected = cases.filter(({ id }) => !values.only || values.only.some((prefix) => id.startsWith(prefix)));
  if (!selected.length) throw new Error('no case matches');
  if (new Set(cases.map(({ id }) => id)).size !== cases.length) throw new Error('case IDs repeat');

  const built = buildReference();
  const base = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), 'zban-reference-'));
  try {
    // Usage messages name the executable, so both run under the same name.
    const [reference, candidate] = [built, given].map((file, index) => {
      const link = path.join(base, `${index}`, 'zban');
      fs.mkdirSync(path.dirname(link));
      fs.symlinkSync(file, link);
      return link;
    });
    const rows = new Array(selected.length);
    let next = 0;
    const worker = async () => {
      while (next < selected.length) {
        const index = next++;
        const test = selected[index];
        const expected = await observe(reference, base, test);
        const actual = await observe(candidate, base, test).catch((error) => `failed: ${error.message}`);
        rows[index] = { id: test.id, expected, actual };
      }
    };
    await Promise.all([worker(), worker()]);
    process.stdout.write(`${JSON.stringify(rows)}\n`);
    const wrong = rows.filter((row) => row.expected !== row.actual);
    wrong.forEach(explain);
    console.error(`${rows.length - wrong.length} of ${rows.length} cases match`);
    if (wrong.length) process.exitCode = 1;
  } finally {
    fs.rmSync(base, { recursive: true, force: true });
  }
}

main().catch((error) => {
  console.error(`broken setup: ${error.message}`);
  process.exitCode = 2;
});
