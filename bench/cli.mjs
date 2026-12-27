// Times the zban command line as whole processes, for this checkout's release build and any
// other executable that implements the same commands, in any language (ADR-BENCHMARK-CLI).
//
//   pnpm run benchmark:cli [--only COMMAND]... [NAME=PATH...]
//
// `--only` limits the run to the commands that an unfinished port has.
// Every executable must give the output that the generated project requires, and change no
// other file, before any of them is timed.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseArgs } from 'node:util';

// Issues per project and runs per round. Runs on the largest project are slow and vary little.
const SIZES = [
  { size: 100, runs: 10 },
  { size: 1000, runs: 10 },
  { size: 10000, runs: 4 },
];
const MIN_ROUNDS = 5;
const GROUP = 20; // one epic and its children; 80% of every size is a whole number of groups
const NOTE = 'Benchmark note.';
const NEEDLE = 'The Needle is here.'; // The body line that the search finds.

const { values: options, positionals } = parseArgs({
  allowPositionals: true,
  options: { only: { type: 'string', multiple: true } },
});
const checkout = path.resolve(import.meta.dirname, '..');
const executables = [
  { name: 'rust', file: buildRelease() },
  ...positionals.map((arg) => {
    const [, name, file] = arg.match(/^([^=]+)=(.+)$/) ?? [];
    if (!name) throw new Error(`expected NAME=PATH, got ${arg}`);
    return { name, file: path.resolve(process.env.INIT_CWD ?? '.', file) };
  }),
];
assert.equal(new Set(executables.map((e) => e.name)).size, executables.length, 'names must differ');

// Whole rotations, so that each executable runs equally often in each position.
const ROUNDS = Math.ceil(MIN_ROUNDS / executables.length) * executables.length;

/** Builds this checkout and returns the executable that Cargo reports. */
function buildRelease() {
  const messages = execFileSync(
    'cargo',
    ['build', '--release', '--locked', '--message-format=json-render-diagnostics'],
    { cwd: checkout, encoding: 'utf8', maxBuffer: 2 ** 30, stdio: ['ignore', 'pipe', 'inherit'] },
  );
  const artifacts = messages.trim().split('\n').map((line) => JSON.parse(line));
  return artifacts.find((artifact) => artifact.executable && artifact.target.name === 'zban').executable;
}

/** A valid ID that looks random but depends only on `index`. */
function issueId(index) {
  const alphabet = '0123456789abcdefghjkmnpqrstvwxyz';
  let bits = Number((BigInt(index + 1) * 0x2545f491n) % (1n << 30n));
  let id = '';
  for (let i = 0; i < 6; i++, bits = Math.floor(bits / 32)) id += alphabet[bits % 32];
  return `zb-${id}`;
}

/**
 * Writes a project of `size` issues in groups of one epic and its children. The first 80% of
 * the groups are closed and archived. Bodies are about as long as this repository's own.
 * Returns each issue as `show --json` must print it, in listing order.
 */
function generate(root, size) {
  const archive = path.join(root, '.zban/archive');
  fs.mkdirSync(archive, { recursive: true });
  fs.writeFileSync(path.join(root, '.zban/config.toml'), 'format_version = 1\nprefix = "zb"\n');
  const time = (minutes) =>
    new Date(Date.UTC(2026, 0, 1) + minutes * 60_000).toISOString().replace('.000Z', 'Z');

  const issues = Array.from({ length: size }, (_, index) => {
    const step = index % GROUP;
    const epic = step === 0;
    const closed = index < size * 0.8;
    const isBlocked = (step) => step > 1 && step % 3 === 0;
    const blocker = isBlocked(step) ? issueId(index - 1) : null;
    const paragraph =
      `Issue ${index} changes how the reader handles a file that another process replaced. ` +
      'Keep the original text, report the path and leave every other file as it is.\n';
    const body = [
      '## Goal\n',
      paragraph.repeat(6),
      '## Tasks\n',
      ...Array.from({ length: 6 }, (_, i) => `- [${closed ? 'x' : ' '}] Step ${i} of \`issue ${index}\``),
      '',
      '```sh\nzban list --ready\n- [ ] not a task\n```\n',
      paragraph.repeat(4) + (index % 50 === 7 ? `\n${NEEDLE}\n` : ''),
    ].join('\n');
    const notReady = [];
    if (closed) notReady.push('status');
    if (epic) notReady.push('epic');
    if (blocker && !closed) notReady.push(`blocked_by:${blocker}`);
    if (!epic && closed) notReady.push(`ancestor_closed:${issueId(index - step)}`);
    return {
      id: issueId(index),
      title: `Benchmark issue ${index}`,
      status: closed ? 'done' : 'todo',
      type: epic ? 'epic' : ['task', 'bug', 'feature'][index % 3],
      priority: index % 4 === 0 ? 'high' : 'normal',
      tags: index % 5 === 0 ? ['storage', 'cli'] : [],
      parent: epic ? null : issueId(index - step),
      blocked_by: blocker ? [blocker] : [],
      related: [],
      discovered_from: null,
      created_at: time(index),
      closed_at: closed ? time(index + size) : null,
      path: path.join(closed ? archive : path.join(root, '.zban'), `${issueId(index)}.md`),
      checklist: { checked: closed ? 6 : 0, total: 6 },
      child_counts: { closed: epic && closed ? GROUP - 1 : 0, total: epic ? GROUP - 1 : 0 },
      ready: notReady.length === 0,
      not_ready: notReady,
      body,
      handoff: null,
      children: epic ? Array.from({ length: GROUP - 1 }, (_, i) => issueId(index + 1 + i)) : [],
      blocks: step + 1 < GROUP && isBlocked(step + 1) ? [issueId(index + 1)] : [],
      related_from: [],
      discovered: [],
    };
  });
  for (const issue of issues) fs.writeFileSync(issue.path, issueFile(issue));
  // Listing order is priority, then age. No two issues have the same age.
  const rank = (issue) => (issue.priority === 'high' ? 0 : 1);
  return issues.sort((a, b) => rank(a) - rank(b) || a.created_at.localeCompare(b.created_at));
}

function issueFile(issue) {
  const list = (key) => (issue[key].length ? [`${key}:`, ...issue[key].map((v) => `  - ${v}`)] : []);
  const header = [
    `title: ${issue.title}`,
    `status: ${issue.status}`,
    `type: ${issue.type}`,
    ...(issue.priority === 'normal' ? [] : [`priority: ${issue.priority}`]),
    ...list('tags'),
    ...(issue.parent ? [`parent: ${issue.parent}`] : []),
    ...list('blocked_by'),
    `created_at: ${issue.created_at}`,
    ...(issue.closed_at ? [`closed_at: ${issue.closed_at}`] : []),
  ];
  return `---\n${header.join('\n')}\n---\n\n${issue.body}`;
}

/** The timed commands. Each has its exact JSON output and, for `update`, the changed file. */
function cases(root, issues) {
  const target = issues.find((issue) => issue.ready);
  const pristine = path.join(root, 'pristine.md');
  fs.copyFileSync(target.path, pristine);

  const header = ({ body, handoff, children, blocks, related_from, discovered, ...rest }) => rest;
  const list = (included) => ({
    // Only `list` reports when a handoff note was written.
    issues: issues.filter(included).map((issue) => ({ ...header(issue), handoff_at: null })),
    warnings: [],
  });
  const open = (issue) => issue.status === 'todo';
  const found = list((issue) => issue.body.includes(NEEDLE));
  for (const issue of found.issues) {
    const lines = issues.find(({ id }) => id === issue.id).body.split('\n');
    issue.excerpt = { field: 'body', line: lines.indexOf(NEEDLE) + 1, text: NEEDLE };
  }
  return [
    { args: ['--version'] },
    { args: ['list', '--json'], output: list(open) },
    { args: ['list', '--ready', '--json'], output: list((issue) => issue.ready) },
    { args: ['list', '--all', '--search', 'needle', '--json'], output: found },
    { args: ['show', target.id, '--json'], output: { issues: [target], warnings: [] } },
    { args: ['check', '--json'], output: { findings: [] } },
    {
      args: ['update', target.id, '--append', NOTE, '--json'],
      output: header(target),
      changed: { path: target.path, text: `${issueFile(target)}\n${NOTE}\n` },
      prepare: `cp ${quote(pristine)} ${quote(target.path)}`,
      restore: () => fs.copyFileSync(pristine, target.path),
    },
  ];
}

function selected(benchmarks) {
  const chosen = benchmarks.filter(({ args }) => !options.only || options.only.includes(args[0]));
  assert.ok(chosen.length, 'no such command');
  return chosen;
}

/** The path and text of every file below `root`. */
function snapshot(root) {
  const entries = fs.readdirSync(root, { recursive: true, withFileTypes: true });
  const files = entries.filter((entry) => !entry.isDirectory());
  return new Map(
    files.map((entry) => {
      const file = path.join(entry.parentPath, entry.name);
      return [file, fs.readFileSync(file, 'utf8')];
    }),
  );
}

/** Fails unless every executable gives the required output and changes only the required file. */
function verify(root, benchmarks) {
  const before = snapshot(root);
  for (const { args, output, changed, restore } of benchmarks) {
    for (const { name, file } of executables) {
      try {
        const stdout = execFileSync(file, args, { cwd: root, encoding: 'utf8', maxBuffer: 2 ** 30 });
        if (output) assert.deepEqual(JSON.parse(stdout), output);
        else assert.match(stdout, /^zban \d+\.\d+\.\d+(-\S+)?\n$/);
        const expected = new Map(before);
        if (changed) expected.set(changed.path, changed.text);
        assert.deepEqual(snapshot(root), expected);
      } catch (error) {
        throw new Error(`${name}: wrong result of \`zban ${args.join(' ')}\``, { cause: error });
      }
      restore?.();
    }
  }
}

function quote(word) {
  return `'${word.replaceAll("'", "'\\''")}'`;
}

/** Returns the measurements per executable. The order rotates with `round` to share out drift. */
function time(root, benchmark, round, runs, report) {
  const order = executables.map((_, i) => executables[(i + round) % executables.length]);
  const args = ['--style', 'none', '--output', 'pipe', '--warmup', '1', '--runs', `${runs}`];
  if (benchmark.prepare) args.push('--prepare', benchmark.prepare);
  for (const { name, file } of order) {
    args.push('--command-name', name, [file, ...benchmark.args].map(quote).join(' '));
  }
  // Hyperfine stops at the first run that fails. The error then includes what it printed.
  execFileSync('hyperfine', [...args, '--export-json', report], {
    cwd: root,
    stdio: ['ignore', 'ignore', 'pipe'],
  });
  const { results } = JSON.parse(fs.readFileSync(report, 'utf8'));
  return order.map(({ name }, i) => {
    assert.equal(results[i].measurements.length, runs);
    return [name, results[i].measurements];
  });
}

function median(values) {
  const sorted = values.toSorted((a, b) => a - b);
  return (sorted[(sorted.length - 1) >> 1] + sorted[sorted.length >> 1]) / 2;
}

function wallTime(samples) {
  return median(samples.map((sample) => sample.time_wall_clock.value * 1000));
}

function row(label, name, samples, reference) {
  const values = (metric) => samples.map((sample) => sample[metric].value);
  const wall = values('time_wall_clock').map((seconds) => seconds * 1000);
  const cells = [
    `\`${label}\``,
    name,
    median(wall).toFixed(2),
    `${Math.min(...wall).toFixed(2)} to ${Math.max(...wall).toFixed(2)}`,
    (median(values('time_cpu')) * 1000).toFixed(2),
    (median(values('memory_peak_resident')) / 2 ** 20).toFixed(1),
    `${(median(wall) / reference).toFixed(2)}×`,
  ];
  return `| ${cells.join(' | ')} |`;
}

const hyperfine = execFileSync('hyperfine', ['--version'], { encoding: 'utf8' }).trim();
assert.match(hyperfine, /^hyperfine 2\./, 'needs Hyperfine 2');

// On the disk of the checkout, like a real project. The system's temporary directory and
// Cargo's target directory may be in memory.
const ignored = path.join(checkout, 'target');
fs.mkdirSync(ignored, { recursive: true });
const scratch = fs.mkdtempSync(path.join(fs.realpathSync(ignored), 'zban-bench.'));
try {
  const plans = SIZES.map(({ size, runs }) => {
    const root = path.join(scratch, `${size}`);
    return { size, runs, root, benchmarks: selected(cases(root, generate(root, size))) };
  });
  for (const { root, benchmarks } of plans) verify(root, benchmarks);

  console.log(`${hyperfine}, ${os.cpus()[0].model}, load ${os.loadavg()[0].toFixed(2)}`);
  console.log('Warm file cache, times in ms, peak memory in MiB');
  for (const { name, file } of executables) console.log(`${name}: ${file}`);
  for (const { size, runs, root, benchmarks } of plans) {
    console.log(`\n${size} issues, ${ROUNDS * runs} runs per row\n`);
    console.log('| Command | Executable | Median | Range | CPU | Memory | Time against rust |');
    console.log('| --- | --- | --- | --- | --- | --- | --- |');
    for (const benchmark of benchmarks) {
      const samples = new Map(executables.map(({ name }) => [name, []]));
      for (let round = 0; round < ROUNDS; round++) {
        const report = path.join(scratch, 'report.json');
        for (const [name, measured] of time(root, benchmark, round, runs, report)) {
          samples.get(name).push(...measured);
        }
      }
      const reference = wallTime(samples.get('rust'));
      for (const [name, measured] of samples) {
        console.log(row(benchmark.args.join(' '), name, measured, reference));
      }
    }
  }
} finally {
  fs.rmSync(scratch, { recursive: true });
}
