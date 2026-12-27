// Runs every test and asks Mara whether the tests of each contract in docs/ passed.
//
//   pnpm run verify:contracts
//
// It fails when a test failed or did not run, when a result belongs to no test in source, and
// when the gate `tests-passed` refuses a contract. A `verifies` marker in a workflow names a step
// that only runs there. The script lists it and cannot judge it.
// Leave the sources alone while it runs, because Mara compares the results with the files.

import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const checkout = path.resolve(import.meta.dirname, '..');
process.chdir(checkout);
const dir = path.join(checkout, 'target/contracts');
fs.rmSync(dir, { recursive: true, force: true });
fs.mkdirSync(dir, { recursive: true });
const candidate = 'checkout';

const problems = [];

/** Runs a command and returns its output. A test run that fails still has a report, so it only counts as a problem. */
function run(command, args, { env = {}, mayFail = false } = {}) {
  const { status, stdout, error } = spawnSync(command, args, {
    env: { ...process.env, ...env },
    encoding: 'utf8',
    maxBuffer: 2 ** 28,
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  if (error) throw error;
  if (status !== 0) {
    const failure = `${command} ${args.slice(0, 3).join(' ')} failed`;
    if (!mayFail) throw new Error(`${failure}:\n${stdout}`);
    problems.push(failure);
  }
  return stdout;
}
const mara = (...args) => run('pnpm', ['-s', 'mara', '--no-daemon', ...args]);

/** The rows that `mara results read` makes of a report. */
function read(name, args) {
  const output = path.join(dir, `${name}-cases.json`);
  mara('results', 'read', ...args, '--candidate', candidate, '--output', output);
  return JSON.parse(fs.readFileSync(output, 'utf8'));
}

run('scripts/blood', ['build', 'zban.debug.main', '-o', 'out/zban-debug']);
const env = { ZBAN_BIN: path.join(checkout, 'src/out/zban-debug') };

/** Runs the Blood tests in `src` or `tests` and returns their rows. */
function bloodRows(folder, options = []) {
  const report = path.join(dir, `blood-${folder}.json`);
  fs.writeFileSync(report, run('scripts/blood', [...options, 'test', '--json'], { env, mayFail: true }));
  const sources = fs.readdirSync(folder).filter((name) => name.endsWith('_tests.blood'));
  return read(`blood-${folder}`, [report, '--reporter', 'blood', ...sources.flatMap((name) => ['--source', `${folder}/${name}`])]);
}
const inside = bloodRows('src');
const outside = bloodRows('tests', ['--tests']);

const junit = 'target/nextest/default/junit.xml';
fs.rmSync(junit, { force: true });
run('cargo', ['nextest', 'run', '--locked', '--no-fail-fast', '--status-level', 'fail'], { env, mayFail: true });
const metadata = path.join(dir, 'metadata.json');
fs.writeFileSync(metadata, execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps', '--locked']));

const cases = path.join(dir, 'cases.json');
const rows = [
  ...inside,
  ...outside,
  ...read('nextest', [junit, '--reporter', 'nextest', '--cargo-metadata', metadata]),
];
fs.writeFileSync(cases, JSON.stringify(rows));

const inputs = ['--input', `candidate=${candidate}`, '--input', `test_case=@${cases}`, '--complete', 'test_case'];

/** All rows of a query. */
function query(kind, name) {
  const output = path.join(dir, `${name}.json`);
  mara('query', kind, name, ...inputs, '--output', output);
  return JSON.parse(fs.readFileSync(output, 'utf8'));
}

const execution = query('view', 'test-execution');
for (const [file, line, , name, , , , state, missing] of execution) {
  if (state !== 'pass') problems.push(`${file}:${line} ${name}: ${state} ${missing}`);
}
for (const row of query('execute', 'unmatched-cases')) problems.push(`no test in source for ${row.join(' ')}`);

const contracts = new Set();
const elsewhere = new Map();
for (const [, id, file, line, , , state] of query('view', 'test-results')) {
  if (state === 'not_a_test' && file.startsWith('.github/')) elsewhere.set(id, `${file}:${line}`);
  else contracts.add(id);
}
// The gate would refuse these for the marker in the workflow. Their other tests are judged above.
for (const id of elsewhere.keys()) contracts.delete(id);

const gate = spawnSync(
  'pnpm',
  ['-s', 'mara', '--no-daemon', 'query', 'gate', 'tests-passed', '--limit', '100', ...[...contracts].flatMap((id) => ['--id', id]), ...inputs],
  { encoding: 'utf8' },
);
if (gate.status !== 0) {
  const refused = gate.stdout.split('\n').filter((line) => /: (failed|unavailable)$/.test(line));
  problems.push(['the gate tests-passed did not pass:', ...refused, gate.stderr].join('\n').trimEnd());
}

if (!execution.length || !contracts.size) problems.push('Mara found no tests or no linked contracts');
for (const [id, place] of elsewhere) console.log(`not judged here: ${id}, which ${place} checks`);
for (const problem of problems) console.error(problem);
console.log(`${execution.length} test results, ${contracts.size} contracts judged, ${problems.length} problems`);
process.exitCode = problems.length ? 1 : 0;
