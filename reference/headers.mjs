// Compares how the Blood port and the pinned Rust version read generated issue headers.
//
//   node reference/headers.mjs CANDIDATE
//
// Every header combines two pieces of YAML in one place of a header, about 40,000 in all, in
// disposable projects. The port reads a strict subset, so it may refuse what Rust reads. But
// whatever it does read must be the same issue. Text below an unknown key is not checked, so there
// it may read an issue that Rust refuses, with the other keys as written.
// It prints up to 20 faults and the counts, and exits with 1 on any fault.

import { execFile } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';
import { buildReference } from './cli.mjs';

const run = promisify(execFile);
const pieces = [
  '', 'a', ' ', '  ', '\t', '#', ' #', '-', '- ', '-\t', ':', ': ', ',', ', ', '[', ']', '{', '}', '"', "'", "''",
  '\\n', '\\', '?', '? ', '&b', '*b', '!', '|', '>', '%', '@', '`', '~', '1', '\u00a0', '\u2028', '\n', '\n  ',
  '\n    ', '\n- ', '\n  - b', '\n    - c', '\n# c', '\nstatus: x', '\0', '\ufeff', '\u0085', '\r', '\r\n',
  '\n \t- d', '\n]', '\n}',
];
const REST = 'type: task\ncreated_at: 2026-01-01T00:00:00Z\npriority: low\n';
const known = [
  ['title: ', ''], ['title: x', 'y'], ['title: "', '"'], ["title: '", "'"], ['tags: [', ']'], ['tags: [x', ', z]'],
  ['tags:', ''], ['tags:\n  - x', ''], ['tags:\n- ', '\n- z'],
];
const unknown = [
  ['notes: ', ''], ['notes: x', 'y'], ['notes: |\n  x', '\n  y'], ['notes: [\n  x', '\n  ]'], ['notes: "x', '\n  y"'],
];
const shapes = [
  ...known.map(([before, after]) => ({ before, after, isKnown: true })),
  ...unknown.map(([before, after]) => ({ before, after, isKnown: false })),
];

/** The ID of the file with this number. */
function idOf(number) {
  const digits = '0123456789abcdefghjkmnpqrstvwxyz';
  let id = '';
  for (let left = number, i = 0; i < 6; i += 1, left = Math.floor(left / 32)) id = digits[left % 32] + id;
  return `zb-${id}`;
}

/** What `file` makes of every issue: the listed issue, or `refused`, with its findings. */
async function read(file, root) {
  const options = { cwd: root, maxBuffer: 2 ** 28 };
  const list = JSON.parse((await run(file, ['--json', 'list', '--all'], options)).stdout);
  // `check` exits with 1 when it finds errors.
  const checked = JSON.parse((await run(file, ['--json', 'check'], options).catch((error) => error)).stdout);
  const results = new Map();
  for (const issue of list.issues) results.set(issue.id, { issue, findings: [] });
  for (const { path: name, ...finding } of checked.findings) {
    const id = path.basename(name, '.md');
    if (!results.has(id)) results.set(id, { findings: [] });
    results.get(id).findings.push(finding);
  }
  return results;
}

async function compareShape({ before, after, isKnown }, executables, base) {
  const root = fs.mkdtempSync(path.join(base, 'shape-'));
  fs.mkdirSync(path.join(root, '.zban'));
  fs.writeFileSync(path.join(root, '.zban/config.toml'), 'format_version = 1\nprefix = "zb"\n');
  const texts = new Map();
  for (const one of pieces) {
    for (const two of pieces) {
      const id = idOf(texts.size);
      const title = before.startsWith('title') ? '' : 'title: T\n';
      const text = `---\nstatus: todo\n${title}${before}${one}${two}${after}\n${REST}---\n`;
      texts.set(id, text);
      fs.writeFileSync(path.join(root, `.zban/${id}.md`), text);
    }
  }
  const [reference, candidate] = await Promise.all(executables.map((file) => read(file, root)));
  fs.rmSync(root, { recursive: true });
  const counts = { same: 0, stricter: 0, unread: 0, refused: 0 };
  const faults = [];
  for (const [id, text] of texts) {
    const theirs = reference.get(id);
    const ours = candidate.get(id);
    if (!ours?.issue) counts[theirs?.issue ? 'stricter' : 'refused'] += 1;
    else if (theirs?.issue) {
      if (JSON.stringify(ours) === JSON.stringify(theirs)) counts.same += 1;
      else faults.push({ text, theirs, ours });
    } else {
      const { title, status, priority, tags } = ours.issue;
      const isWhole = title === 'T' && status === 'todo' && priority === 'low' && !tags.length;
      if (!isKnown && isWhole) counts.unread += 1;
      else faults.push({ text, theirs, ours });
    }
  }
  return { counts, faults };
}

if (process.argv.length !== 3) throw new Error('name one candidate');
const executables = [buildReference(), path.resolve(process.argv[2])];
const base = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), 'zban-headers-'));
const totals = { same: 0, stricter: 0, unread: 0, refused: 0 };
const faults = [];
try {
  const left = [...shapes];
  const worker = async () => {
    while (left.length) {
      const result = await compareShape(left.shift(), executables, base);
      for (const key of Object.keys(totals)) totals[key] += result.counts[key];
      faults.push(...result.faults);
    }
  };
  await Promise.all([worker(), worker()]);
} finally {
  fs.rmSync(base, { recursive: true, force: true });
}
for (const { text, theirs, ours } of faults.slice(0, 20)) {
  console.log(`${JSON.stringify(text)}\n  rust: ${JSON.stringify(theirs)}\n  port: ${JSON.stringify(ours)}`);
}
console.log(JSON.stringify({ ...totals, faults: faults.length }));
// Fewer would mean that the generator no longer makes headers that both read.
if (faults.length || totals.same < 5000) process.exitCode = 1;
