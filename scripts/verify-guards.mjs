// Breaks each guard of src/ against lost or partial writes, one at a time in a scratch copy, and
// checks that a test in src/ then fails.
//
//   node scripts/verify-guards.mjs [PATTERN]      only guards whose description matches PATTERN
//   node scripts/verify-guards.mjs PART/PARTS     such as 2/4, every fourth guard from the second
//
// Prints one line for each guard and exits with 1 when the tests miss one. Takes about 10 s a guard, so
// run the parts at once, such as 1/2 and 2/2. Together they have each guard once, also after a guard is
// added. guards.yml runs four parts. A guard's part can change when the list does, so rerun a single one
// by its description.
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';

const LOCK_IN_DELETE = `        let lock = lock_project(project, .Exclusive)?
        defer std.sys.Fs.close_quiet(move lock)
        check_unchanged(file, false)?
        try { Removal.file(`;
const LOCK_IN_REPLACE = `        let lock = lock_project(project, .Exclusive)?
        defer std.sys.Fs.close_quiet(move lock)
        for change in changes {`;
const LOCK_IN_MOVE = `    let lock = lock_project(project, .Exclusive)?
    defer std.sys.Fs.close_quiet(move lock)
    let .Some(target)`;
const LOCK_IN_ADD = `    let lock = lock_project(project, .Exclusive)?
    defer std.sys.Fs.close_quiet(move lock)
    if is_taken(target)?`;
const unlocked = (text) => text.replace(/^.*let lock = .*\n.*\n/, '');

/** The guard, the text in src/files.blood that is it, and what replaces that text. */
const GUARDS = [
  ['load: an archive that cannot be examined is refused', '.Err(e) => if !(e.kind is .NotFound) { fail Error.io(archive, e.kind) }', '.Err(_) => {}'],
  ['load: a linked archive is refused', '        refuse_linked_archive(project)?\n', ''],
  ['stage: the content is synced before it gets its name', 'std.sys.Fs.sync(fd, .Stable)?', ''],
  ['stage: a new file never opens an existing one', '.CreateNew, NEW_FILE_MODE', '.Truncate, NEW_FILE_MODE'],
  ['stage: a failed write leaves no temporary file', 'errdefer { let _ = try std.sys.Fs.remove(path) }', ''],
  ['stage: the permissions of the file stay', 'if mode != 0 {', 'if mode == 1 {'],
  ['update: the lock', LOCK_IN_REPLACE, unlocked(LOCK_IN_REPLACE)],
  ['update: the comparison with the bytes read', 'for change in changes { check_unchanged(change.file, false)? }', ''],
  ['update: a taken destination is refused before writing', 'if project.destination(file, changes[i].archive)? is .Some(_) { moves.push(i) }', 'if file.archived != changes[i].archive { moves.push(i) }'],
  ['update: one file twice in a batch is refused', 'if changes[j].file.path == file.path {', 'if false {'],
  ['update: temporary files go after a failure', 'defer discard_all(staged)', ''],
  ['update: the directory is synced', 'let unsynced = sync_dirs(dirs)', 'let unsynced: Option<PathFailure> = .None'],
  ['update: only a replaced file has a pending move', 'for i in moves { if i < replaced.len() { pending.push(i) } }', 'for i in moves { pending.push(i) }'],
  ['move: the lock', LOCK_IN_MOVE, unlocked(LOCK_IN_MOVE)],
  ['move: the comparison with the bytes read', 'check_unchanged(file, is_written)?', ''],
  ['move: a taken name is refused', '    if is_taken(target)? {\n        fail Error.new(\n            .AmbiguousId', '    if false {\n        fail Error.new(\n            .AmbiguousId'],
  ['move: a relative link stays', 'if is_relative_link(file.path)? { return file.clone() }', ''],
  ['move: the directories are synced, the destination first', 'sync_dirs([parent_dir(placed.path), parent_dir(file.path)])', 'sync_dirs([parent_dir(file.path), parent_dir(placed.path)])'],
  ['move: an error after a write says what was written', 'if written.is_empty() { fail e }', 'if !written.is_empty() { fail e }'],
  ['create: an ID in the other directory is taken', 'if twin is .Some(path) && is_taken(path)? { return false }', ''],
  ['create: a taken name is not an error', 'if refused.kind is .Exists { return false }', ''],
  ['create: only a missing feature allows a rename', 'if !is_link_unsupported(refused.kind) { fail Error.io(target, refused.kind) }', ''],
  ['create without links: the lock', LOCK_IN_ADD, unlocked(LOCK_IN_ADD)],
  ['create without links: a taken name is refused', 'if is_taken(target)? || (twin', 'if (twin'],
  ['create without links: an ID in the other directory is taken', ' || (twin is .Some(path) && is_taken(path)?)', ''],
  ['create: the directories are synced', 'sync_after(dirs, "created $path")?', ''],
  ['create: a name that cannot be checked is an error', 'try { std.sys.Fs.exists(path)? } catch { e => fail Error.io(path, e.kind) }', 'std.sys.Fs.exists(path) ?? false'],
  ['delete: the lock', LOCK_IN_DELETE, unlocked(LOCK_IN_DELETE)],
  ['delete: the comparison with the bytes read', '        check_unchanged(file, false)?\n        try { Removal.file(', '        try { Removal.file('],
  ['delete: the directory is synced', 'sync_after([parent_dir(file.path)], "deleted ${file.path}")?', ''],
  ['init: an existing directory is refused', 'if e.kind is .Exists { fail Error.new(.ProjectExists, "$dir already exists") }\n            fail Error.io(dir, e.kind)', 'if !(e.kind is .Exists) { fail Error.io(dir, e.kind) }'],
  ['init: a failure removes the empty directory', 'let _ = try Removal.empty_dir(dir)\n', ''],
  ['init: only an empty directory is removed', 'let _ = try Removal.empty_dir(dir)\n', 'let _ = try std.sys.Fs.remove_tree(dir)\n'],
  ['init: the configuration is synced', 'sync_after([project.dir()], "wrote $path")?', ''],
  ['init: the project directory is synced', 'sync_after([project.root.clone()], "created $dir")?', ''],
  ['init: an invalid prefix is refused first', 'if !is_valid_prefix(prefix) {', 'if false {'],
  ['removal: a file, never a directory', 'std.os.unlink_bytes(path.view_of())?', 'if (try std.os.unlink_bytes(path.view_of())).is_err() { std.os.rmdir_bytes(path.view_of())? }'],
  ['removal: a directory, never a file', 'std.os.rmdir(path)?', 'if (try std.os.rmdir(path)).is_err() { std.os.unlink(path)? }'],
  ['init: a file in the place of the directory stays', 'let _ = try Removal.empty_dir(dir)\n', 'let _ = try std.sys.Fs.remove(dir)\n'],
  ['delete: a directory in the place of the file stays', 'try { Removal.file(std.path.OsPath.from_str(file.path))? } catch {', 'try { std.sys.Fs.remove(file.path)? } catch {'],
  ['fix: a directory in the place of a temporary file stays', 'needs { Removal } fails { Error } {\n    let removed = try Removal.file(path)', 'needs { std.sys.Fs } fails { Error } {\n    let removed = try std.sys.Fs.remove_os(path)'],
  ['fix: only names with the prefix are temporary files', ' && entry.name.starts_with(".zban-")', ''],
  ['fix: only names with the ending are temporary files', '\n        && entry.name.ends_with(".tmp")', ''],
  ['fix: only files are temporary files', 'entry.kind is .File && entry.name.len() >= 10', 'entry.name.len() >= 10'],
  ['load: the shared lock', 'lock_project(project, .Shared)?', 'lock_project(project, .Unlock)?'],
  ['lock: an error other than a missing feature stops the write', 'if locked is .Err(e) && !is_unsupported(e.kind) {', 'if false && locked is .Err(e) {'],
  ['lock: a file system without locks still allows writes', 'if locked is .Err(e) && !is_unsupported(e.kind) {', 'if locked is .Err(e) {'],
  ['sync: an error other than a missing feature is reported', '!is_unsupported(e.kind) && !(e.kind is .Invalid)', 'e.kind is .Invalid'],
];

const choice = process.argv[2] ?? '';
const [part, parts] = /^\d+\/\d+$/.test(choice) ? choice.split('/').map(Number) : [];
const pattern = new RegExp(choice);
const chosen = GUARDS.filter(([name], i) => (parts === undefined ? pattern.test(name) : i % parts === part - 1));
if (!chosen.length) throw new Error(`no guard matches ${choice}`);
const base = join(homedir(), '.tmp');
mkdirSync(base, { recursive: true });
const scratch = mkdtempSync(join(base, 'guards.'));
const checkout = resolve(import.meta.dirname, '..');
cpSync(join(checkout, 'src'), join(scratch, 'src'), { recursive: true });
mkdirSync(join(scratch, 'scripts'));
const blood = join(scratch, 'scripts/blood');
cpSync(join(checkout, 'scripts/blood'), blood);
const file = join(scratch, 'src/files.blood');
const original = readFileSync(file, 'utf8');

/** Whether a test fails. `isRun` is false when the tests did not run at all. */
function runTests() {
  const run = spawnSync(blood, ['test', '--fail-fast'], { encoding: 'utf8' });
  const text = run.stdout + run.stderr;
  const count = / failed=(\d+) .* refused=0\b/.exec(text);
  return { isRun: count !== null, isCaught: Number(count?.[1]) > 0, text };
}

let missed = 0;
try {
  // A machine without the warm store of scripts/blood has no packages yet.
  spawnSync(blood, ['pkg', 'fetch']);
  const before = runTests();
  if (!before.isRun || before.isCaught) throw new Error(`the tests fail before anything is broken:\n${before.text}`);
  for (const [name, guard, broken] of chosen) {
    if (original.split(guard).length !== 2) throw new Error(`${name}: the guard is not there exactly once`);
    writeFileSync(file, original.replace(guard, () => broken));
    const { isRun, isCaught, text } = runTests();
    if (!isRun) console.log(text.split('\n').slice(0, 6).join('\n'));
    if (!isCaught) missed += 1;
    console.log(`${isCaught ? 'caught' : isRun ? 'MISSED' : 'DOES NOT BUILD'}  ${name}`);
  }
} finally {
  rmSync(scratch, { recursive: true });
}
process.exitCode = missed ? 1 : 0;
