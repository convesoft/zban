// Times the zban command line as whole processes, for this checkout's release build and any
// other executable that implements the same commands, in any language (ADR-BENCHMARK-CLI).
//
//   pnpm run benchmark:cli [NAME=PATH...]
//
// Every executable must give the expected output before any of them is timed.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const SIZES = [100, 1000, 10000];
const ROUNDS = 5;
const RUNS = 10; // per round
const GROUP = 20; // one epic and its children; 80% of every size is a whole number of groups
const NOTE = 'Benchmark note.';

const executables = [
  { name: 'rust', file: path.resolve(import.meta.dirname, '../target/release/zban') },
  ...process.argv.slice(2).map((arg) => {
    const [, name, file] = arg.match(/^([^=]+)=(.+)$/) ?? [];
    if (!name) throw new Error(`expected NAME=PATH, got ${arg}`);
    return { name, file: path.resolve(process.env.INIT_CWD ?? '.', file) };
  }),
];
assert.equal(new Set(executables.map((e) => e.name)).size, executables.length, 'names must differ');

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
 */
function generate(root, size) {
  const archive = path.join(root, '.zban/archive');
  fs.mkdirSync(archive, { recursive: true });
  fs.writeFileSync(path.join(root, '.zban/config.toml'), 'format_version = 1\nprefix = "zb"\n');
  const time = (minutes) =>
    new Date(Date.UTC(2026, 0, 1) + minutes * 60_000).toISOString().replace('.000Z', 'Z');
  const project = { root, all: [], open: [], ready: [], matching: [] };

  for (let index = 0; index < size; index++) {
    const step = index % GROUP;
    const closed = index < size * 0.8;
    const blocked = step > 1 && step % 3 === 0;
    const id = issueId(index);
    const search = index % 50 === 7;
    const header = [
      `title: Benchmark issue ${index}`,
      `status: ${closed ? 'done' : 'todo'}`,
      `type: ${step === 0 ? 'epic' : ['task', 'bug', 'feature'][index % 3]}`,
      ...(index % 4 === 0 ? ['priority: high'] : []),
      ...(index % 5 === 0 ? ['tags:', '  - storage', '  - cli'] : []),
      ...(step > 0 ? [`parent: ${issueId(index - step)}`] : []),
      ...(blocked ? ['blocked_by:', `  - ${issueId(index - 1)}`] : []),
      `created_at: ${time(index)}`,
      ...(closed ? [`closed_at: ${time(index + size)}`] : []),
    ];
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
      paragraph.repeat(4) + (search ? '\nThe Needle is here.\n' : ''),
    ];
    const text = `---\n${header.join('\n')}\n---\n\n${body.join('\n')}`;
    fs.writeFileSync(path.join(closed ? archive : path.join(root, '.zban'), `${id}.md`), text);

    project.all.push(id);
    if (!closed) project.open.push(id);
    if (!closed && step > 0 && !blocked) project.ready.push(id);
    if (search) project.matching.push(id);
  }
  return project;
}

/** The timed commands, each with a check of its output against the generated project. */
function cases(project) {
  const target = project.open[1];
  const file = path.join(project.root, `.zban/${target}.md`);
  const original = fs.readFileSync(file, 'utf8');
  const pristine = path.join(project.root, 'pristine.md');
  fs.writeFileSync(pristine, original);

  const lists = (ids) => (output) => {
    assert.deepEqual(output.warnings, []);
    assert.deepEqual(output.issues.map((issue) => issue.id).sort(), [...ids].sort());
  };
  return [
    { args: ['--version'], text: true, check: (output) => assert.match(output, /\d+\.\d+\.\d+/) },
    { args: ['list', '--json'], check: lists(project.open) },
    { args: ['list', '--ready', '--json'], check: lists(project.ready) },
    { args: ['list', '--all', '--search', 'needle', '--json'], check: lists(project.matching) },
    { args: ['show', target, '--json'], check: lists([target]) },
    { args: ['check', '--json'], check: (output) => assert.deepEqual(output, { findings: [] }) },
    {
      args: ['update', target, '--append', NOTE, '--json'],
      restore: () => fs.copyFileSync(pristine, file),
      prepare: `cp ${quote(pristine)} ${quote(file)}`,
      check: (output) => {
        assert.equal(output.id, target);
        assert.equal(fs.readFileSync(file, 'utf8'), `${original}\n${NOTE}\n`);
      },
    },
  ];
}

/** Fails unless every executable gives the expected output, equal to that of the first. */
function verify(project, benchmark) {
  let reference;
  for (const { name, file } of executables) {
    try {
      const stdout = execFileSync(file, benchmark.args, {
        cwd: project.root,
        encoding: 'utf8',
        maxBuffer: 2 ** 30,
      });
      const output = benchmark.text ? stdout : JSON.parse(stdout);
      benchmark.check(output);
      reference ??= output;
      // Order matters within lists. Key order in JSON does not.
      if (!benchmark.text) assert.deepEqual(output, reference);
    } catch (error) {
      throw new Error(`${name}: wrong result of \`zban ${benchmark.args.join(' ')}\``, { cause: error });
    } finally {
      benchmark.restore?.();
    }
  }
}

function quote(word) {
  return `'${word.replaceAll("'", "'\\''")}'`;
}

/** Returns the measurements per executable. The order rotates with `round` to share out drift. */
function time(project, benchmark, round, report) {
  const order = executables.map((_, i) => executables[(i + round) % executables.length]);
  const args = ['--style', 'none', '--output', 'pipe', '--warmup', '1', '--runs', `${RUNS}`];
  if (benchmark.prepare) args.push('--prepare', benchmark.prepare);
  for (const { name, file } of order) {
    args.push('--command-name', name, [file, ...benchmark.args].map(quote).join(' '));
  }
  // Hyperfine stops at the first run that fails. The error then includes what it printed.
  execFileSync('hyperfine', [...args, '--export-json', report], {
    cwd: project.root,
    stdio: ['ignore', 'ignore', 'pipe'],
  });
  const { results } = JSON.parse(fs.readFileSync(report, 'utf8'));
  return order.map(({ name }, i) => {
    assert.equal(results[i].measurements.length, RUNS);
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

const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'zban-bench.'));
try {
  const plans = SIZES.map((size) => {
    const root = path.join(scratch, `${size}`);
    const project = generate(root, size);
    return { size, project, benchmarks: cases(project) };
  });
  for (const { project, benchmarks } of plans) {
    for (const benchmark of benchmarks) verify(project, benchmark);
  }

  console.log(`${hyperfine}, ${os.cpus()[0].model}, load ${os.loadavg()[0].toFixed(2)}`);
  console.log(`${ROUNDS * RUNS} runs per row, warm file cache, times in ms, peak memory in MiB`);
  for (const { name, file } of executables) console.log(`${name}: ${file}`);
  for (const { size, project, benchmarks } of plans) {
    console.log(`\n${size} issues\n`);
    console.log('| Command | Executable | Median | Range | CPU | Memory | Time against rust |');
    console.log('| --- | --- | --- | --- | --- | --- | --- |');
    for (const benchmark of benchmarks) {
      const samples = new Map(executables.map(({ name }) => [name, []]));
      for (let round = 0; round < ROUNDS; round++) {
        for (const [name, measured] of time(project, benchmark, round, path.join(scratch, 'report.json'))) {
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
