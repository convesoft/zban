// Times the test run after the same edit in the Rust version and in the Blood port, and counts
// the tests that ran. For the trial port only (.audit/blood-port.tsv).
//
//   node bench/edits.mjs [ROUNDS]
//
// It works in copies of HEAD. Every edit holds a new value, because Blood answers from its cache
// when the code returns to an earlier state. Both languages get all threads: by itself Blood
// lowers its number of threads to fit the memory of the machine. A systemd scope per command counts the CPU time and
// peak memory of all its processes together. Peak memory includes the file cache.

import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const rounds = Number(process.argv[2] ?? 5);
const checkout = path.resolve(import.meta.dirname, '..');
fs.mkdirSync(path.join(checkout, 'target'), { recursive: true });
const scratch = fs.mkdtempSync(path.join(checkout, 'target/zban-edits.'));

// Per edit: the file, the text to find, and the replacement for the value N, for each language.
// No edit changes a result, and all but the first change compiled code.
const EDITS = {
  'comment in the Markdown code': {
    rust: ['src/markdown.rs', 'pub(crate) fn joined(', (n) => `// ${n}\npub(crate) fn joined(`],
    blood: ['markdown.blood', 'pub fn joined(', (n) => `// ${n}\npub fn joined(`],
  },
  'new Markdown test': {
    rust: ['src/markdown.rs', '    #[test]\n', (n) => `    #[test]\n    fn added_line_feed() {\n        assert_eq!(stored("${n}"), "${n}\\n");\n    }\n\n    #[test]\n`],
    blood: ['markdown_tests.blood', 'test "', (n) => `test "an added line feed" { assert stored("${n}") == "${n}\\n" }\n\ntest "`],
  },
  'inside a Markdown test': {
    rust: ['src/markdown.rs', 'assert_eq!(stored("a"), "a\\n");', (n) => `assert_eq!(stored("a"), "a\\n");\n        assert_eq!(stored("${n}"), "${n}\\n");`],
    blood: ['markdown_tests.blood', 'test "checklists and stored text follow the Rust version" {\n', (n) => `test "checklists and stored text follow the Rust version" {\n    assert stored("${n}") == "${n}\\n"\n`],
  },
  'joining body text': {
    rust: ['src/markdown.rs', '    let kept = body.trim_end();', (n) => `    if body == "${n}" {\n        return text;\n    }\n    let kept = body.trim_end();`],
    blood: ['markdown.blood', '    if added.is_empty() { return body.clone() }', (n) => `    if body == "${n}" { return added }\n    if added.is_empty() { return body.clone() }`],
  },
  'readiness rule': {
    rust: ['src/relations.rs', '        if issue.status != Status::Todo {\n            reasons.push', (n) => `        if issue.title == "${n}" {\n            return reasons;\n        }\n        if issue.status != Status::Todo {\n            reasons.push`],
    blood: ['relations.blood', '    if issue.status != Status.Todo { reasons', (n) => `    if issue.title == "${n}" { return reasons }\n    if issue.status != Status.Todo { reasons`],
  },
  'YAML parser': {
    rust: ['src/yaml.rs', '    let line_offset = first_line - 1;', (n) => `    if text == "${n}" {\n        return Ok(Vec::new());\n    }\n    let line_offset = first_line - 1;`],
    blood: ['header.blood', '    let line_offset = first_line - 1\n', (n) => `    if text == "${n}" { return [] }\n    let line_offset = first_line - 1\n`],
  },
  'locked file updates': {
    rust: ['src/store.rs', '    error.kind() == io::ErrorKind::Unsupported\n', (n, i) => `    error.raw_os_error() == Some(${90000 + i})\n        || error.kind() == io::ErrorKind::Unsupported\n`],
    blood: ['files.blood', 'priv fn is_unsupported(kind: std.sys.IoKind) -> bool {\n', (n, i) => `priv fn is_unsupported(kind: std.sys.IoKind) -> bool {\n    if kind == .Other(${90000 + i}) { return true }\n`],
  },
  'nothing': { rust: null, blood: null },
};

const SIDES = {
  rust: { root: path.join(scratch, 'rust'), test: ['cargo', 'test', '--locked'], count: countRust },
  // The port has few tests that start zban, so its own counterpart is the tests inside the crate.
  'rust, in-process tests': { root: path.join(scratch, 'rust-lib'), test: ['cargo', 'test', '--locked', '--lib'], count: countRust },
  blood: { root: path.join(scratch, 'blood/port'), test: ['blood', 'test'], count: countBlood },
};

function countRust(output) {
  const results = [...output.matchAll(/test result: ok\. (\d+) passed; 0 failed/g)];
  return { ran: results.reduce((sum, [, n]) => sum + Number(n), 0), cached: 0 };
}

function countBlood(output) {
  const [, ran, passed] = output.match(/executed=(\d+) passed=(\d+) failed=0 skipped=0 refused=0/) ?? [];
  return { ran: Number(ran), cached: Number(passed) - Number(ran) };
}

let serial = 0;
/** Runs `command` in a scope of its own and returns its cost and output. */
function measure(command, cwd) {
  const unit = `zban-edits-${process.pid}-${serial++}`;
  // The shell reads the counters of the scope from inside, before the scope goes away.
  const script = '"$@"; code=$?; g=/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup); ' +
    'echo "cost $(cat $g/memory.peak) $(sed -n "s/^usage_usec //p" $g/cpu.stat)"; exit $code';
  const start = process.hrtime.bigint();
  const run = spawnSync(
    'systemd-run',
    ['--user', '--scope', '-q', `--unit=${unit}`, '-p', 'MemoryAccounting=yes', '-p', 'CPUAccounting=yes', 'sh', '-c', script, 'sh', ...command],
    { cwd, encoding: 'utf8', maxBuffer: 2 ** 28, env: { ...process.env, CARGO_TARGET_DIR: path.join(cwd, 'target'), BLOOD_JOBS: String(os.cpus().length) } },
  );
  const wall = Number(process.hrtime.bigint() - start) / 1e9;
  assert.equal(run.status, 0, `${command.join(' ')} in ${cwd}\n${run.stdout.slice(-3000)}\n${run.stderr.slice(-3000)}`);
  const [, memory, cpu] = run.stdout.match(/cost (\d+) (\d+)\n$/);
  return { wall, cpu: Number(cpu) / 1e6, memory: Number(memory) / 2 ** 20, output: run.stdout + run.stderr };
}

function edit(side, change, n, i) {
  if (!change) return () => {};
  const [name, find, replace] = change;
  const file = path.join(SIDES[side].root, name);
  const before = fs.readFileSync(file, 'utf8');
  assert.ok(before.includes(find), `${name} lacks ${find}`);
  fs.writeFileSync(file, before.replace(find, () => replace(n, i)));
  return () => fs.writeFileSync(file, before);
}

const median = (values) => {
  const sorted = values.toSorted((a, b) => a - b);
  return (sorted[(sorted.length - 1) >> 1] + sorted[sorted.length >> 1]) / 2;
};
const cell = (runs, key, digits) => {
  const values = runs.map((run) => run[key]);
  return `${median(values).toFixed(digits)} (${Math.min(...values).toFixed(digits)} to ${Math.max(...values).toFixed(digits)})`;
};

try {
  for (const name of ['rust', 'rust-lib', 'blood']) {
    const directory = path.join(scratch, name);
    fs.mkdirSync(directory);
    execFileSync('tar', ['-x', '-C', directory], {
      input: execFileSync('git', ['archive', 'HEAD'], { cwd: checkout, maxBuffer: 2 ** 28 }),
    });
  }
  console.log(`${os.cpus()[0].model}, ${os.cpus().length} threads, load ${os.loadavg()[0].toFixed(2)}, ${rounds} rounds`);
  console.log('Median (range). Time and CPU in seconds, peak memory in MiB.\n');
  console.log('| Edit | Side | Time | CPU | Memory | Tests run | Tests cached |');
  console.log('| --- | --- | --- | --- | --- | --- | --- |');
  for (const [name, side] of Object.entries(SIDES)) {
    const first = measure(side.test, side.root);
    const { ran, cached } = side.count(first.output);
    console.log(`| first run in a new checkout, 1 run | ${name} | ${first.wall.toFixed(1)} | ${first.cpu.toFixed(1)} | ${first.memory.toFixed(0)} | ${ran} | ${cached} |`);
  }
  for (const [label, changes] of Object.entries(EDITS)) {
    const runs = Object.fromEntries(Object.keys(SIDES).map((name) => [name, []]));
    // Untimed, so that no run also pays for undoing the previous edit.
    for (const side of Object.values(SIDES)) measure(side.test, side.root);
    for (let round = 0; round < rounds; round++) {
      for (const name of round % 2 ? Object.keys(SIDES).reverse() : Object.keys(SIDES)) {
        const restore = edit(name, changes[name === 'blood' ? 'blood' : 'rust'], `n${process.pid}x${serial}`, serial);
        const run = measure(SIDES[name].test, SIDES[name].root);
        const counts = SIDES[name].count(run.output);
        assert.ok(counts.ran + counts.cached > 0, run.output);
        runs[name].push({ ...run, ...counts });
        restore();
      }
    }
    for (const [name, measured] of Object.entries(runs)) {
      const counts = (key) => [...new Set(measured.map((run) => run[key]))].join(' or ');
      console.log(`| ${label} | ${name} | ${cell(measured, 'wall', 2)} | ${cell(measured, 'cpu', 2)} | ${cell(measured, 'memory', 0)} | ${counts('ran')} | ${counts('cached')} |`);
    }
  }
} finally {
  fs.rmSync(scratch, { recursive: true });
}
