// Compares a zban executable with the pinned Rust version, on the same disposable projects.
//
//   pnpm run verify:cli [CANDIDATE] [--only PREFIX]... [--accepted FILE [--accept REASON]]
//
// Without a candidate it builds and compares this checkout's program.
// Every expected value comes from the executable built from REFERENCE, never from the candidate.
// It prints one JSON array with a row {id, expected, actual} per case, explains each mismatch on
// stderr, and exits with 0 only when every row matches, 1 on a mismatch and 2 on broken setup.
// FILE lists the cases in which a candidate differs on purpose. For this checkout's program it is
// accepted.json unless named. Each still fails when its output changes or matches again. With REASON, the
// mismatches of this run are added to FILE.

import { spawn, spawnSync, execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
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
export function buildReference() {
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
  const file = path.join(checkout, 'target/verify/zban');
  fs.mkdirSync(path.dirname(file), { recursive: true });
  execFileSync(path.join(checkout, 'scripts/blood'), ['build', '-o', file], {
    // The array of rows is all that may go to stdout.
    stdio: ['ignore', 2, 'inherit'],
  });
  return file;
}

/**
 * Everything below `root`: type, mode and content. Bytes that are not UTF-8 are kept as hex. A
 * large file is kept as its hash, taken after `normalize`, which cannot reach into a hash later.
 */
export function snapshot(root, normalize) {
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
        const isText = Buffer.from(text).equals(bytes);
        if (bytes.length > 2 ** 16) {
          const sha256 = createHash('sha256').update(isText ? normalize(text) : bytes).digest('hex');
          files[key] = [mode, { bytes: bytes.length, sha256 }];
          continue;
        }
        files[key] = [mode, isText ? text : { hex: bytes.toString('hex') }];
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
 * Replaces what may differ between two correct runs: the project's path, the IDs that successful
 * creates returned, in order, and the times taken from the clock. Anything malformed stays, and a
 * repeated ID keeps its first number, so both mismatch.
 * Any time during the run counts as equal, so a clock that is off by a second goes unnoticed.
 */
export function normalizer(root, generated, started, prefixes = 'zb|app') {
  const idPattern = new RegExp(`\\b(${prefixes})-[0-9a-hjkmnp-tv-z]{6}\\b`, 'g');
  return (text) =>
    text
      .replaceAll(root, '<root>')
      .replace(idPattern, (id) => {
        const at = generated.indexOf(id);
        return at < 0 ? id : `<new ${at + 1}>`;
      })
      .replace(/\b\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ/g, (time) => {
        const at = Date.parse(time);
        return at >= started - 1000 && at <= Date.now() + 1000 ? '<now>' : time;
      });
}

/**
 * Replaces the version that `file` prints in its output `text`: a release changes nothing else.
 * scripts/version.mjs and targets.yml check that the version is right. `scratch` is a disposable
 * directory outside any zban project.
 */
export function withoutVersion(file, text, scratch) {
  if (!versions.has(file)) versions.set(file, printedVersion(file, scratch));
  const version = versions.get(file);
  // A program that prints the placeholder itself must not match.
  const plain = text.replaceAll('<version>', '<literal version>');
  // The comparison of `--version` itself then fails.
  if (!version) return plain;
  return plain
    .replaceAll(`"stdout":"zban ${version}\\n"`, '"stdout":"zban <version>\\n"')
    .replace(/("version": ?)"([^"]+)"/g, (all, key, found) => (found === version ? `${key}"<version>"` : all));
}

const versions = new Map();

/** The version that `file` prints, run in an empty directory like every other run. */
function printedVersion(file, scratch) {
  const cwd = fs.mkdtempSync(path.join(scratch, 'version-'));
  try {
    const { stdout } = spawnSync(file, ['--version'], { cwd, encoding: 'utf8', env: environment, timeout: DEADLINE });
    return stdout?.match(/^zban (\d+\.\d+\.\d+\S*)\n$/)?.[1];
  } finally {
    fs.rmSync(cwd, { recursive: true, force: true });
  }
}

export const environment = { PATH: '/usr/bin:/bin', HOME: '/nonexistent', LANG: 'C.UTF-8' };

function created(generated, number) {
  const id = generated[number - 1];
  if (!id) throw new Error(`the case names $${number}, but fewer issues were created`);
  return id;
}

function runCommand(file, cwd, step, generated) {
  const args = step.args.map((arg) => arg.replace(/^\$(\d)$/, (_, n) => created(generated, n)));
  const result = spawnSync(file, args, {
    cwd,
    input: step.stdin ?? '',
    env: environment,
    timeout: DEADLINE,
    maxBuffer: 2 ** 28,
  });
  if (result.error) throw new Error(`${file} ${args.join(' ')}: ${result.error.message}`);
  const stdout = result.stdout.toString();
  const id = args.includes('create') && result.status === 0 && stdout.match(/\b(zb|app)-\w{6}\b/);
  if (id) generated.push(id[0]);
  return { args: step.args, status: result.status ?? result.signal, stdout, stderr: result.stderr.toString() };
}

/** Sends every line at once per message, waiting for the answer to each request. */
async function runSession(file, cwd, step, generated, mayFail) {
  const child = spawn(file, [...(step.args ?? []), 'mcp'], { cwd, env: environment });
  const timer = setTimeout(() => child.kill('SIGKILL'), DEADLINE);
  child.stdout.setEncoding('utf8');
  child.stderr.setEncoding('utf8');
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
  let failed;
  for (const message of messages) {
    if (typeof message === 'string') {
      // A line as written, which may get no answer.
      child.stdin.write(`${message}\n`);
      continue;
    } else if (message.line) {
      child.stdin.write(`${message.line}\n`);
    } else {
      const { notification, tool, arguments: values, ...rest } = message;
      const body = tool
        ? { method: 'tools/call', params: { name: tool, arguments: values } }
        : rest;
      let line = JSON.stringify({ jsonrpc: '2.0', ...(notification ? {} : { id: ++id }), ...body });
      try {
        line = line.replace(/"\$(\d)"/g, (_, n) => `"${created(generated, n)}"`);
      } catch (error) {
        failed = error.message;
        break;
      }
      child.stdin.write(`${line.replaceAll('$ROOT', cwd)}\n`);
      if (notification) continue;
    }
    expected += 1;
    while (answers().length < expected && !ended) await new Promise((resolve) => (wake = resolve));
    if (ended) break;
    const last = answers().at(-1);
    if (message.tool === 'create_issue') {
      const id = JSON.parse(last).result?.structuredContent?.id;
      if (id) generated.push(id);
    }
  }
  child.stdin.end();
  const status = await closed;
  clearTimeout(timer);
  if (status === 'SIGKILL') throw new Error(`${file}: no answer to an MCP message in ${DEADLINE} ms`);
  // The order of the keys means nothing in a message. In the text content it is kept, so
  // that it equals the document that the command line prints.
  const parsed = answers().map((line) => {
    const message = JSON.parse(line);
    // MCP reads a tool result without `isError` as a success, so both forms mean the same.
    if (message.result?.content) message.result.isError ??= false;
    return sorted(message);
  });
  // Everything that is not a line with a message: empty lines and an unfinished last line.
  const lines = output.split('\n');
  const stray = [...lines.slice(0, -1).filter((line) => !line), ...lines.slice(-1).filter(Boolean)];
  if (failed && !mayFail) throw new Error(failed);
  return { mcp: parsed, stray, status, stderr: errors, failed };
}

export function sorted(value) {
  if (Array.isArray(value)) return value.map(sorted);
  if (value === null || typeof value !== 'object') return value;
  return Object.fromEntries(Object.keys(value).sort().map((key) => [key, sorted(value[key])]));
}

const YAML_REASON = /(invalid YAML on line \d+: )(?:(?!\\+"|\\+n| \[|; fix it by hand).)*/g;

/**
 * Hides the wording that a parser library chose: of clap and serde for arguments, and of saphyr
 * for YAML. The error code, the exit status, the line and the files must still match. Each loose
 * case also runs with its exact text, as `wording/ID`.
 */
export function loosen(step) {
  const usage = (document) => {
    if (document?.error?.code !== 'usage' || !document.error.message) return false;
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
    if (message.error) message.error.message = message.error.message ? '<wording>' : message.error.message;
  }
  if (step.status !== 2) return;
  if (step.stdout.startsWith('{')) {
    const document = JSON.parse(step.stdout);
    usage(document);
    step.stdout = JSON.stringify(document);
  }
  if (step.stderr) step.stderr = '<wording>';
}

/**
 * Runs all steps of `test` with one executable, in a project of its own. With `mayFail`, a step
 * that cannot run ends the case, and what came before it still counts.
 */
async function observe(file, base, test, mayFail) {
  const root = fs.mkdtempSync(path.join(base, 'case-'));
  write(root, test.files);
  const generated = [];
  const normalize = normalizer(root, generated, Date.now());
  const steps = [];
  for (const step of test.steps) {
    const cwd = path.join(root, step.cwd ?? '.');
    try {
      steps.push(
        step.mcp
          ? await runSession(file, cwd, step, generated, mayFail)
          : runCommand(file, cwd, step, generated),
      );
    } catch (error) {
      if (!mayFail) throw error;
      steps.push({ failed: error.message.replaceAll(file, 'zban') });
    }
    if (steps.at(-1).failed) break;
    // Generated IDs decide the names, and so the order, of the files.
    steps.push({ files: snapshot(root, normalize) });
  }
  if (test.loose) steps.forEach(loosen);
  let text = withoutVersion(file, normalize(JSON.stringify(steps)), base);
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
  // The modes of files are part of the results.
  process.umask(0o022);
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      only: { type: 'string', multiple: true },
      accepted: { type: 'string' },
      accept: { type: 'string' },
    },
  });
  if (positionals.length > 1) throw new Error('name one candidate');
  const given = positionals.length
    ? path.resolve(process.env.INIT_CWD ?? '.', positionals[0])
    : buildCheckout();
  fs.accessSync(given, fs.constants.X_OK);
  if (process.getuid() === 0) throw new Error('root can read every file, so run this as a user');

  if (values.accept && !values.accepted) throw new Error('--accept needs --accepted');
  const list = values.accepted
    ? path.resolve(process.env.INIT_CWD ?? '.', values.accepted)
    : positionals.length ? null : path.join(import.meta.dirname, 'accepted.json');
  const accepted = list ? JSON.parse(fs.readFileSync(list, 'utf8')) : {};

  const selected = cases.filter(({ id }) => !values.only || values.only.some((prefix) => id.startsWith(prefix)));
  if (!selected.length) throw new Error('no case matches');
  if (new Set(cases.map(({ id }) => id)).size !== cases.length) throw new Error('case IDs repeat');

  const temporary = fs.realpathSync(os.tmpdir());
  // Cases without a project would find, and change, one that encloses them.
  for (let at = temporary; ; at = path.dirname(at)) {
    if (fs.existsSync(path.join(at, '.zban'))) throw new Error(`${at} is a zban project; set TMPDIR to a directory outside it`);
    if (at === path.dirname(at)) break;
  }
  if (/["\\]/.test(temporary)) throw new Error('the temporary directory has a quote or a backslash in its path');
  const built = buildReference();
  const base = fs.mkdtempSync(path.join(temporary, 'zban-reference-'));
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
        const actual = await observe(candidate, base, test, true).catch((error) => `failed: ${error.message}`);
        rows[index] = { id: test.id, expected, actual };
      }
    };
    await Promise.all([worker(), worker()]);
    process.stdout.write(`${JSON.stringify(rows)}\n`);
    const digest = (row) => createHash('sha256').update(row.actual).digest('hex').slice(0, 16);
    const differs = (row) => row.expected !== row.actual;
    if (values.accept) {
      for (const row of rows.filter(differs)) {
        if (accepted[row.id]?.actual !== digest(row)) accepted[row.id] = { reason: values.accept, actual: digest(row) };
      }
      fs.writeFileSync(list, `${JSON.stringify(sorted(accepted), null, 2)}\n`);
    }
    const isAccepted = (row) => differs(row) && accepted[row.id]?.actual === digest(row);
    const stale = rows.filter((row) => accepted[row.id] && !differs(row));
    stale.forEach(({ id }) => console.error(`${id}\n  matches again: remove it from the accepted differences`));
    const wrong = [...rows.filter((row) => differs(row) && !isAccepted(row)), ...stale];
    wrong.filter(differs).forEach(explain);
    const known = rows.filter(isAccepted).length;
    const note = known ? `, and ${known} differ as accepted` : '';
    console.error(`${rows.filter((row) => !differs(row)).length} of ${rows.length} cases match${note}`);
    if (wrong.length) process.exitCode = 1;
  } finally {
    fs.rmSync(base, { recursive: true, force: true });
  }
}

if (import.meta.main) {
  main().catch((error) => {
    console.error(`broken setup: ${error.message}`);
    process.exitCode = 2;
  });
}
