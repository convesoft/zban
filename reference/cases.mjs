// The inputs of reference/cli.mjs. A case names the files of a project and the steps to run in it.
// It holds no expected values: those come from the pinned Rust version.
//
// In arguments, "$1" is the first issue that the case created. Issues created in one second are
// listed in the order of their random IDs, so no case lists two created issues.

const CONFIG = 'format_version = 1\nprefix = "zb"\n';
const at = (second) => `created_at: 2026-01-01T00:00:${String(second).padStart(2, '0')}Z`;
const issue = (title, second, header = '', body = '', status = 'todo', type = 'task') =>
  `---\ntitle: ${title}\nstatus: ${status}\ntype: ${type}\n${header}${at(second)}\n---\n${body && `\n${body}`}`;
const closed = (title, second, header = '', body = '') =>
  issue(title, second, header, body, 'done').replace('Z\n---\n', 'Z\nclosed_at: 2026-01-02T00:00:00Z\n---\n');

/** Issues of every type and status, with every relation. */
const PROJECT = {
  '.zban/config.toml': CONFIG,
  '.zban/zb-aaaaaa.md': issue('Existing task', 1, 'priority: low\ntags:\n  - cli\n  - storage\n'),
  '.zban/zb-bbbbbb.md': issue(
    'Blocked task', 2, 'priority: critical\nparent: zb-eeeeee\nblocked_by:\n  - zb-aaaaaa\n',
    '## Tasks\n\n- [ ] Step\n- [x] Done step\n\n```\n- [ ] not a task\n```\n', 'in-progress',
  ),
  '.zban/zb-cccccc.md': issue(
    'Ünïcode 日本 bug', 3, 'priority: high\nparent: zb-eeeeee\nrelated:\n  - zb-aaaaaa\n',
    'Body with a Needle in it.\nTabs\there, "quotes" and \\ backslashes.\n', 'todo', 'bug',
  ),
  '.zban/zb-dddddd.md': issue('Parked', 4, 'discovered_from: zb-bbbbbb\n', '', 'draft', 'feature'),
  '.zban/zb-eeeeee.md': issue('Epic', 5, '', '', 'todo', 'epic'),
  '.zban/archive/zb-ffffff.md': closed('Finished', 6, 'parent: zb-eeeeee\n', '- [x] All\n'),
};
const EMPTY = { '.zban/config.toml': CONFIG };
/** A project whose archive is a link to that of another project. */
const LINKED = {
  ...EMPTY,
  '.zban/archive': { link: '../other/.zban/archive' },
  'other/.zban/config.toml': CONFIG,
  'other/.zban/archive/zb-ffffff.md': PROJECT['.zban/archive/zb-ffffff.md'].replace('parent: zb-eeeeee\n', ''),
  'other/.zban/archive/.zban-0123456789abcdef.tmp': '',
};

const run = (...args) => ({ args });
const json = (...args) => ({ args: ['--json', ...args] });
const call = (tool, args) => ({ tool, arguments: args });
const test = (id, files, ...steps) => ({ id, files, steps });
const loose = (id, files, ...steps) => ({ id, files, steps, loose: true });

/** The same command for humans and as JSON, in two cases. */
const both = (id, args, files = PROJECT) => [
  test(`${id}/text`, files, run(...args)),
  test(`${id}/json`, files, json(...args)),
];

const init = [
  ...both('init/default', ['init'], {}),
  ...both('init/prefix', ['init', '--prefix', 'app'], {}),
  test('init/then-create', {}, run('init', '--prefix', 'app'), json('create', 'First'), json('list')),
  ...both('init/exists', ['init'], EMPTY),
  ...both('init/bad-prefix', ['init', '--prefix', 'Too-Long-Prefix'], {}),
  test('init/inside-project', { ...EMPTY, 'sub/': null }, { args: ['init', '--json'], cwd: 'sub' }),
];

const create = [
  ...both('create/title', ['create', 'A new task'], EMPTY),
  test('create/every-option', PROJECT, json(
    'create', 'Full', '-t', 'bug', '-s', 'in-progress', '-p', 'high', '--tag', 'one', '--tag', 'two',
    '--parent', 'zb-eeeeee', '--blocked-by', 'zb-aaaaaa', '--related', 'zb-cccccc',
    '--discovered-from', 'zb-dddddd', '--body', 'The body.\n\n- [ ] One\n',
  )),
  test('create/uppercase-ids', PROJECT, json('create', 'T', '--parent', 'ZB-EEEEEE')),
  test('create/body-stdin', EMPTY, { args: ['--json', 'create', 'T', '--body', '-'], stdin: 'From\nstdin' }),
  test('create/body-crlf', EMPTY, { args: ['--json', 'create', 'T', '--body', '-'], stdin: 'a\r\nb\r\n\r\n' }),
  test('create/body-not-utf8', EMPTY, { args: ['--json', 'create', 'T', '--body', '-'], stdin: Buffer.from([0x61, 0xff]) }),
  test('create/body-leading-newlines', EMPTY, json('create', 'T', '--body', '\n\nText\n\n')),
  test('create/body-looks-like-header', EMPTY, json('create', 'T', '--body', '---\ntitle: x\n---\n')),
  test('create/closed', EMPTY, json('create', 'T', '-s', 'done')),
  test('create/unchecked', EMPTY, json('create', 'T', '-s', 'done', '--body', '- [ ] Step')),
  test('create/closed-parent', PROJECT, json('create', 'T', '--parent', 'zb-ffffff')),
  test('create/duplicate-values', PROJECT, json('create', 'T', '--tag', 'x', '--tag', 'x', '--blocked-by', 'zb-aaaaaa', '--blocked-by', 'ZB-AAAAAA')),
  test('create/subdirectory', { ...EMPTY, 'a/b/': null }, { args: ['create', 'T', '--json'], cwd: 'a/b' }),
  test('create/directory-option', { 'p/.zban/config.toml': CONFIG }, json('-C', 'p', 'create', 'T')),
  ...[
    ['colon', 'fix: a colon'], ['hash', 'a #hash'], ['quote', `it's "quoted"`],
    ['number', '123'], ['bool', 'true'], ['null', '~'], ['date', '2026-01-01'], ['spaces', '  padded  '],
    ['emoji', '🩸 done'], ['backslash', 'a\\b'], ['tab', 'a\tb'], ['bracket', '[x] {y}'], ['star', '*alias'],
    ['bang', '!tag'], ['percent', '%x'], ['at', '@x'], ['long', 'word '.repeat(60).trim()], ['question', '? x'],
    ['nel', 'a\u0085b'], ['line-separator', 'a\u2028b'], ['bom', '\ufeffa'], ['del', 'a\u007fb'], ['trailing-colon', 'end:'],
    ['octal', '0o17'], ['float', '1e3'], ['yes', 'yes'], ['comma', 'a, b'],
  ].map(([name, title]) => test(`create/title-${name}`, EMPTY, json('create', title), json('show', '$1'))),
  test('create/title-leading-dash', EMPTY, json('create', '--', '- dash'), json('show', '$1')),
  test('create/title-empty', EMPTY, json('create', '')),
  test('create/title-newline', EMPTY, json('create', 'a\nb')),
  test('create/several', EMPTY, json('create', 'One'), json('create', 'Two', '--blocked-by', '$1'), json('update', '$1', '-s', 'done'), json('create', 'Three'), json('show', '$1', '$2', '$3')),
];

const invalid = [
  ...both('invalid/status', ['create', 'T', '-s', 'nope']),
  ...both('invalid/type', ['create', 'T', '-t', 'Task']),
  ...both('invalid/priority', ['create', 'T', '-p', 'urgent']),
  ...both('invalid/tag', ['create', 'T', '--tag', 'Bad Tag']),
  ...both('invalid/parent-unknown', ['create', 'T', '--parent', 'zb-zzzzzz']),
  ...both('invalid/parent-malformed', ['create', 'T', '--parent', 'nonsense']),
  test('invalid/reference-other-prefix', PROJECT, json('create', 'T', '--related', 'app-aaaaaa')),
  ...both('invalid/list-status', ['list', '-s', 'nope']),
  test('invalid/list-parent', PROJECT, json('list', '--parent', 'zb-zzzzzz')),
  ...both('invalid/show-unknown', ['show', 'zb-zzzzzz']),
  ...both('invalid/show-malformed', ['show', 'nonsense']),
  test('invalid/show-path', PROJECT, json('show', '../zb-aaaaaa')),
  test('invalid/show-one-unknown', PROJECT, json('show', 'zb-aaaaaa', 'zb-zzzzzz')),
  ...both('invalid/no-project', ['list'], {}),
  test('invalid/no-directory', EMPTY, json('-C', 'missing', 'list')),
  test('update/fault-order', PROJECT, json('update', 'zb-000000', '--add-blocked-by', 'nonsense', '-s', 'nope')),
  test('update/stdin-twice', PROJECT, json('update', 'zb-aaaaaa', '--body', '-', '--append', '-')),
  test('invalid/mcp-json', PROJECT, json('mcp')),
];

const usage = [
  ['no-command', []], ['unknown-command', ['nope']], ['unknown-option', ['list', '--nope']],
  ['missing-title', ['create']], ['missing-id', ['show']], ['missing-value', ['create', 'T', '-s']],
  ['flag-value', ['list', '--ready=yes']], ['extra-argument', ['delete', 'zb-aaaaaa', 'x']],
  ['parent-conflict', ['update', 'zb-aaaaaa', '--parent', 'zb-eeeeee', '--no-parent']],
  ['replace-old-alone', ['update', 'zb-aaaaaa', '--replace-old', 'x']],
  ['repeated-option', ['create', 'T', '-s', 'todo', '-s', 'done']],
  ['dash-title', ['update', 'zb-aaaaaa', '--status', '--title', 'x']],
].flatMap(([id, args]) => [
  loose(`usage/${id}/text`, PROJECT, run(...args)),
  loose(`usage/${id}/json`, PROJECT, json(...args)),
]).concat(
  loose('usage/json-after-separator', PROJECT, run('list', '--', '--json')),
  test('usage/replace-pairs', PROJECT, json('update', 'zb-bbbbbb', '--replace-old', 'a', '--replace-old', 'b', '--replace-new', 'c')),
  test('usage/attached-values', PROJECT, json('list', '-sdone', '--type=task', '--all')),
  loose('usage/abbreviated-option', PROJECT, run('list', '--stat', 'todo')),
  test('usage/version', {}, run('--version'), run('-V')),
  ...['', 'init', 'create', 'list', 'show', 'update', 'delete', 'check', 'prime', 'mcp'].map((command) =>
    test(`wording/help/${command || 'zban'}`, {}, run(...command.split(' ').filter(Boolean), '--help'), run(...command.split(' ').filter(Boolean), '-h'))),
);

const read = [
  ...both('list/open', ['list']),
  ...both('list/all', ['list', '--all']),
  ...both('list/ready', ['list', '--ready']),
  ...both('list/search', ['list', '--search', 'NEEDLE']),
  test('list/search-unicode', PROJECT, json('list', '--search', 'üNÏCODE')),
  ...both('list/search-blank-line', ['list', '--search', '\ntwo'], { ...EMPTY, '.zban/zb-aaaaaa.md': issue('T', 1, '', 'one\n\ntwo\n') }),
  ...both('check/path-order', ['check'], { ...EMPTY, '.zban/archive.md': issue('A', 1), '.zban/archive/zb-bbbbbb.md': issue('B', 2) }),
  test('wording/help/forms', {}, run('help'), run('help', 'help'), run('help', 'list'), run('-hV'), run('list', '-hh'), run('-VV')),
  test('list/search-handoff', PROJECT, json('update', 'zb-aaaaaa', '--handoff', 'Resume here'), json('list', '--search', 'resume')),
  test('list/filters', PROJECT, json('list', '-s', 'todo', '-s', 'draft', '-t', 'task', '-p', 'low', '--tag', 'cli')),
  test('list/not-tag', PROJECT, json('list', '--not-tag', 'cli')),
  test('list/parent', PROJECT, json('list', '--parent', 'zb-eeeeee', '--all')),
  test('list/search-empty', PROJECT, json('list', '--search', '')),
  test('list/search-multiline', PROJECT, json('list', '--search', 'it.\nTabs')),
  test('list/nearest-project', { ...PROJECT, 'inner/.zban/config.toml': 'format_version = 1\nprefix = "app"\n', 'inner/deep/': null }, { args: ['--json', 'list'], cwd: 'inner/deep' }, { args: ['--json', 'create', 'T'], cwd: 'inner/deep' }),
  ...both('list/empty', ['list'], EMPTY),
  ...both('show/one', ['show', 'zb-bbbbbb']),
  ...both('show/several', ['show', 'zb-eeeeee', 'zb-aaaaaa', 'zb-ffffff']),
  test('show/uppercase-and-repeated', PROJECT, json('show', 'ZB-AAAAAA', 'zb-aaaaaa')),
  ...both('check/clean', ['check']),
  ...both('prime/project', ['prime'], EMPTY),
  ...both('prime/outside', ['prime'], {}),
];

const update = [
  ...both('update/status', ['update', 'zb-aaaaaa', '-s', 'in-progress']),
  ...both('update/close', ['update', 'zb-aaaaaa', '-s', 'done']),
  test('update/cancel', PROJECT, json('update', 'zb-dddddd', '-s', 'cancelled')),
  ...both('update/reopen', ['update', 'zb-ffffff', '-s', 'todo']),
  test('update/closed-to-cancelled', PROJECT, json('update', 'zb-ffffff', '-s', 'cancelled')),
  ...both('update/unchecked', ['update', 'zb-bbbbbb', '-s', 'done']),
  test('update/unchecked-force', PROJECT, json('update', 'zb-bbbbbb', '-s', 'done', '--force')),
  ...both('update/open-children', ['update', 'zb-eeeeee', '-s', 'done']),
  test('update/no-change', PROJECT, json('update', 'zb-aaaaaa', '-s', 'todo')),
  ...both('update/nothing-given', ['update', 'zb-aaaaaa']),
  test('update/fields', PROJECT, json('update', 'zb-aaaaaa', '--title', 'New: title', '-t', 'bug', '-p', 'normal')),
  test('update/tags', PROJECT, json('update', 'zb-aaaaaa', '--add-tag', 'new', '--remove-tag', 'cli')),
  test('update/last-tag', PROJECT, json('update', 'zb-aaaaaa', '--remove-tag', 'cli', '--remove-tag', 'storage')),
  test('update/tag-both', PROJECT, json('update', 'zb-aaaaaa', '--add-tag', 'x', '--remove-tag', 'x')),
  test('update/relations', PROJECT, json('update', 'zb-dddddd', '--parent', 'zb-eeeeee', '--add-blocked-by', 'zb-cccccc', '--add-related', 'zb-aaaaaa', '--no-discovered-from')),
  test('update/remove-relations', PROJECT, json('update', 'zb-bbbbbb', '--no-parent', '--remove-blocked-by', 'zb-aaaaaa')),
  test('update/remove-related-other-side', PROJECT, json('update', 'zb-aaaaaa', '--remove-related', 'zb-cccccc')),
  test('update/add-related-other-side', PROJECT, json('update', 'zb-aaaaaa', '--add-related', 'zb-cccccc')),
  ...both('update/cycle', ['update', 'zb-aaaaaa', '--add-blocked-by', 'zb-bbbbbb']),
  test('update/self-reference', PROJECT, json('update', 'zb-aaaaaa', '--add-related', 'zb-aaaaaa')),
  test('update/parent-not-epic', PROJECT, json('update', 'zb-aaaaaa', '--parent', 'zb-cccccc')),
  test('update/blocker-on-ancestor', PROJECT, json('update', 'zb-cccccc', '--add-blocked-by', 'zb-eeeeee')),
  test('update/body', PROJECT, json('update', 'zb-aaaaaa', '--body', 'New body')),
  test('update/body-clear', PROJECT, json('update', 'zb-cccccc', '--body', '')),
  test('update/append', PROJECT, json('update', 'zb-cccccc', '--append', 'More.')),
  test('update/append-to-empty', PROJECT, json('update', 'zb-aaaaaa', '--append', 'More.')),
  test('update/append-dash', PROJECT, json('update', 'zb-aaaaaa', '--append', '- [ ] Step')),
  test('update/append-stdin', PROJECT, { args: ['--json', 'update', 'zb-aaaaaa', '--append', '-'], stdin: 'x\n' }),
  test('update/replace', PROJECT, json('update', 'zb-bbbbbb', '--replace-old', '- [ ] Step', '--replace-new', '- [x] Step')),
  test('update/replace-chain', PROJECT, json('update', 'zb-bbbbbb', '--replace-old', 'Done step', '--replace-new', 'Two', '--replace-old', 'Two', '--replace-new', 'Three')),
  ...both('update/replace-absent', ['update', 'zb-bbbbbb', '--replace-old', 'absent', '--replace-new', 'x']),
  test('update/replace-ambiguous', PROJECT, json('update', 'zb-bbbbbb', '--replace-old', '- [', '--replace-new', 'x')),
  test('update/replace-empty', PROJECT, json('update', 'zb-bbbbbb', '--replace-old', '', '--replace-new', 'x')),
  test('update/replace-second-fails', PROJECT, json('update', 'zb-bbbbbb', '--replace-old', 'Done', '--replace-new', 'x', '--replace-old', 'absent', '--replace-new', 'y')),
  test('update/handoff', PROJECT, json('update', 'zb-cccccc', '--handoff', '- Next: x'), json('update', 'zb-cccccc', '--append', 'Before the note'), json('update', 'zb-cccccc', '--no-handoff')),
  test('update/handoff-invalid', PROJECT, json('update', 'zb-cccccc', '--handoff', '- x\n## Next')),
  test('update/append-and-close', PROJECT, json('update', 'zb-aaaaaa', '--append', '## Summary of Changes\n\nDone.', '-s', 'done', '--no-handoff')),
  test('update/body-stages', PROJECT, json('update', 'zb-cccccc', '--handoff', '- Note', '--append', 'Tail', '--replace-old', 'New', '--replace-new', 'Newer', '--body', 'New body')),
  test('update/open-children-force', PROJECT, json('update', 'zb-eeeeee', '-s', 'done', '--force')),
  test('update/ancestor-draft', PROJECT, json('update', 'zb-aaaaaa', '--parent', 'zb-dddddd')),
  test('update/ancestor-blocked', PROJECT, json('update', 'zb-eeeeee', '--add-blocked-by', 'zb-dddddd'), json('update', 'zb-cccccc', '-p', 'low')),
  test('update/json-on-both-sides', PROJECT, { args: ['--json', 'update', 'zb-aaaaaa', '--json', '--append', 'x'] }),
  test('update/directory-on-both-sides', { 'p/.zban/config.toml': CONFIG, 'p/.zban/zb-aaaaaa.md': issue('T', 1) }, json('-C', 'missing', 'update', 'zb-aaaaaa', '-C', 'p', '--append', 'x')),
  loose('update/json-twice', PROJECT, { args: ['update', '--json', 'zb-aaaaaa', '--json', '--append', 'x'] }),
  loose('update/unpaired-outside-project', {}, json('update', 'zb-aaaaaa', '--replace-old', 'x')),
  loose('update/unpaired-new-outside-project', {}, json('update', 'zb-aaaaaa', '--replace-new', 'x')),
  loose('update/command-after-separator', PROJECT, json('--', 'update', 'zb-aaaaaa', '--append', 'x')),
  test('update/stdin-twice-not-utf8', PROJECT, { args: ['--json', 'update', 'zb-aaaaaa', '--body', '-', '--append', '-'], stdin: Buffer.from([0xff]) }),
  test('update/large-body', PROJECT, { args: ['--json', 'update', 'zb-aaaaaa', '--body', '-'], stdin: 'x'.repeat(5 * 2 ** 20) }),
  test('update/in-archive', PROJECT, json('update', 'zb-ffffff', '--append', 'Late note')),
  ...both('delete/free', ['delete', 'zb-dddddd']),
  ...both('delete/referenced', ['delete', 'zb-aaaaaa']),
  test('delete/archived', PROJECT, json('delete', 'zb-ffffff')),
  ...['delete zb-ffffff', 'check --fix', 'list --all', 'create New'].map((line) =>
    test(`linked-archive/${line.split(' ')[0]}`, LINKED, json(...line.split(' ')))),
];

// Files that people, other tools or merges wrote. An update must keep what it does not change.
const file = (text) => ({ ...EMPTY, '.zban/zb-aaaaaa.md': text });
const HEADER = `title: T\nstatus: todo\ntype: task\n${at(1)}\n`;
const damaged = [
  ['bom', `\ufeff---\n${HEADER}---\n`],
  ['crlf', `---\n${HEADER}---\n\nBody\n`.replaceAll('\n', '\r\n')],
  ['mixed-endings', `---\n${HEADER}---\r\n\nBody\r\nmore\n`],
  ['no-final-newline', `---\n${HEADER}---\n\nBody`],
  ['no-blank-line', `---\n${HEADER}---\nBody\n`],
  ['blank-lines', `---\n${HEADER}---\n\n\n\nBody\n\n\n`],
  ['comments', `---\n# note\ntitle: T # why\nstatus: todo\n\n# more\ntype: task\n${at(1)}\n---\n`],
  ['unknown-key', `---\n${HEADER}estimate: 3\nnested:\n  a: [1, 2]\n---\n`],
  ['quoted', `---\ntitle: "T \\u00e9 \\n x"\nstatus: 'todo'\ntype: "task"\n${at(1)}\n---\n`],
  ['single-quoted', `---\ntitle: 'it''s'\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['folded', `---\ntitle: >-\n  two\n  lines\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['literal', `---\ntitle: |\n  T\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['multiline-plain', `---\ntitle: two\n  lines\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['flow-tags', `---\n${HEADER}tags: [a, "b"]\n---\n`],
  ['compact-tags', `---\n${HEADER}tags:\n- a\n- b\n---\n`],
  ['empty-tags', `---\n${HEADER}tags:\n---\n`],
  ['empty-flow-tags', `---\n${HEADER}tags: []\n---\n`],
  ['scalar-tags', `---\n${HEADER}tags: a\n---\n`],
  ['duplicate-tag', `---\n${HEADER}tags:\n  - a\n  - a\n---\n`],
  ['duplicate-key', `---\n${HEADER}title: again\n---\n`],
  ['anchor', `---\ntitle: &t T\nstatus: todo\ntype: task\nother: *t\n${at(1)}\n---\n`],
  ['tagged', `---\ntitle: !!str T\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['null-title', `---\ntitle:\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['number-title', `---\ntitle: 12\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['list-title', `---\ntitle: [a]\nstatus: todo\ntype: task\n${at(1)}\n---\n`],
  ['tab-indent', `---\n${HEADER}tags:\n\t- a\n---\n`],
  ['trailing-spaces', `---  \ntitle: T   \nstatus: todo\ntype: task\n${at(1)}\n---\t\n`],
  ['unclosed-flow', `---\n${HEADER}tags: [a\n---\n`],
  ['unclosed-quote', `---\ntitle: "T\nstatus: todo\n---\n`],
  ['bad-mapping', `---\ntitle: a: b\nstatus: todo\n---\n`],
  ['undefined-alias', `---\n${HEADER}other: *a\n---\n`],
  ['bad-escape', `---\ntitle: "\\q"\n---\n`],
  ['bad-indent', `---\ntitle: T\n  status: todo\n---\n`],
  ['sequence-header', '---\n- a\n---\n'], ['scalar-header', '---\njust text\n---\n'],
  ['empty-header', '---\n---\n'], ['no-header', 'Text\n'], ['unclosed-header', `---\n${HEADER}`], ['empty', ''],
  ['two-documents', `---\n${HEADER}...\nmore: 1\n---\n`],
  ['missing-fields', '---\ntitle: T\n---\n'],
  ['bad-values', '---\ntitle: T\nstatus: Todo\ntype: story\npriority: P1\ncreated_at: yesterday\n---\n'],
  ['bad-date', `---\ntitle: T\nstatus: todo\ntype: task\ncreated_at: 2026-02-30T00:00:00Z\n---\n`],
  ['offset-date', `---\ntitle: T\nstatus: todo\ntype: task\ncreated_at: 2026-01-01T02:00:00+02:00\n---\n`],
  ['fraction-date', `---\ntitle: T\nstatus: todo\ntype: task\ncreated_at: 2026-01-01T00:00:00.5Z\n---\n`],
  ['closed-without-date', `---\ntitle: T\nstatus: done\ntype: task\n${at(1)}\n---\n`],
  ['open-with-closed-date', `---\n${HEADER}closed_at: 2026-01-02T00:00:00Z\n---\n`],
  ['not-utf8', { bytes: Buffer.concat([Buffer.from(`---\n${HEADER}---\n\n`), Buffer.from([0xff, 0x0a])]) }],
  ['nul', `---\n${HEADER}---\n\na\0b\n`],
  ['conflict-markers', `---\ntitle: T\n<<<<<<< HEAD\nstatus: todo\n=======\nstatus: done\n>>>>>>> x\ntype: task\n---\n`],
  ['read-only', { bytes: `---\n${HEADER}---\n`, mode: 0o444 }],
  ['unreadable', { bytes: `---\n${HEADER}---\n`, mode: 0o000 }],
  ['group-writable', { bytes: `---\n${HEADER}---\n`, mode: 0o664 }],
  ['executable', { bytes: `---\n${HEADER}---\n`, mode: 0o755 }],
].map(([id, text]) => loose(
  `file/${id}`, file(text),
  json('list'), json('check'), json('show', 'zb-aaaaaa'),
  json('update', 'zb-aaaaaa', '--append', 'Added', '--add-tag', 'new'), run('list'), run('check'),
));

// Task items, code fences and headings in bodies whose lines end in different ways.
const BODY = [
  '- [ ] Open', '* [X] Star', '1. [x] Numbered', '  - [ ] Nested', '- [ ]', '- [y] No task', '',
  '```sh', '- [ ] In a fence', '## Handoff', '```', '~~~', '- [ ] In tildes', '~~~~', '',
  '    - [ ] Indented code', '## Handoff (2026-01-03T00:00:00Z)', '', '- Next step', '', '## After', 'End',
].join('\n');
const body = [
  ['lf', BODY], ['crlf', BODY.replaceAll('\n', '\r\n')], ['cr', BODY.replaceAll('\n', '\r')],
  ['unclosed-fence', '- [ ] Before\n\n````\n- [ ] Inside\n```\n- [ ] Still inside\n'],
  ...[['lf', '\n'], ['crlf', '\r\n']].map(([name, end]) => [
    `nested-fence-${name}`, ['- a', '  - b', '', '    ```', '    - [ ] In a fence', '    ```', ''].join(end),
  ]),
  ['two-notes', '## Handoff (2026-01-03T00:00:00Z)\n\nA\n\n## Handoff (2026-01-04T00:00:00Z)\n\nB\n'],
].map(([id, text]) => test(
  `body/${id}`, { ...EMPTY, '.zban/zb-aaaaaa.md': issue('T', 1, '', text) },
  json('show', 'zb-aaaaaa'), json('list', '--search', 'END'), json('update', 'zb-aaaaaa', '-s', 'done'),
  json('update', 'zb-aaaaaa', '--handoff', 'New note'), json('show', 'zb-aaaaaa'),
  json('update', 'zb-aaaaaa', '--append', 'More', '--no-handoff'),
));

const project = [
  ['config-missing', { '.zban/zb-aaaaaa.md': `---\n${HEADER}---\n` }],
  ['config-empty', { '.zban/config.toml': '' }],
  ['config-syntax', { '.zban/config.toml': 'format_version = \n' }],
  ['config-version', { '.zban/config.toml': 'format_version = 2\nprefix = "zb"\n' }],
  ['config-prefix', { '.zban/config.toml': 'format_version = 1\nprefix = "ZB!"\n' }],
  ['config-unknown-key', { '.zban/config.toml': `${CONFIG}extra = true\n` }],
  ['config-comments', { '.zban/config.toml': `# hi\n${CONFIG}\n` }],
  ['config-literal', { '.zban/config.toml': `format_version = 1 # one\nprefix = 'zb'\n` }],
  ['config-hex-version', { '.zban/config.toml': 'format_version = 0x1\n"prefix" = """zb"""\n' }],
  ['zban-is-file', { '.zban': 'x' }],
  ['duplicate-id', { ...PROJECT, '.zban/archive/zb-aaaaaa.md': closed('Copy', 9) }],
  ['misplaced', { ...EMPTY, '.zban/zb-aaaaaa.md': closed('Closed', 1), '.zban/archive/zb-bbbbbb.md': issue('Open', 2) }],
  ['odd-names', { ...EMPTY, '.zban/README.md': 'x\n', '.zban/ZB-AAAAAA.md': `---\n${HEADER}---\n`, '.zban/zb-ilou00.md': 'x', '.zban/app-aaaaaa.md': 'x', '.zban/note.txt': 'x', '.zban/sub/zb-cccccc.md': 'x' }],
  ['directory-named-issue', { ...EMPTY, '.zban/zb-aaaaaa.md/': null }],
  ['symlinks', { ...EMPTY, 'out.md': `---\n${HEADER}---\n`, '.zban/zb-aaaaaa.md': { link: '../out.md' }, '.zban/zb-bbbbbb.md': { link: 'gone' } }],
  ['temporary-file', { ...EMPTY, '.zban/.zban-0123456789abcdef.tmp': 'partial', '.zban/archive/.zban-fedcba9876543210.tmp': 'x', '.zban/.other.tmp': 'x' }],
  ['dangling-reference', { ...EMPTY, '.zban/zb-aaaaaa.md': issue('T', 1, 'parent: zb-zzzzzz\nblocked_by:\n  - zb-yyyyyy\n') }],
  ['cycle', { ...EMPTY, '.zban/zb-aaaaaa.md': issue('A', 1, 'blocked_by:\n  - zb-bbbbbb\n'), '.zban/zb-bbbbbb.md': issue('B', 2, 'blocked_by:\n  - zb-aaaaaa\n') }],
  ['parent-cycle', { ...EMPTY, '.zban/zb-aaaaaa.md': issue('A', 1, 'parent: zb-bbbbbb\n', '', 'todo', 'epic'), '.zban/zb-bbbbbb.md': issue('B', 2, 'parent: zb-aaaaaa\n', '', 'todo', 'epic') }],
  ['related-both', { ...EMPTY, '.zban/zb-aaaaaa.md': issue('A', 1, 'related:\n  - zb-bbbbbb\n'), '.zban/zb-bbbbbb.md': issue('B', 2, 'related:\n  - zb-aaaaaa\n') }],
  ['open-under-closed', { ...EMPTY, '.zban/archive/zb-eeeeee.md': closed('E', 1).replace('type: task', 'type: epic'), '.zban/zb-aaaaaa.md': issue('A', 2, 'parent: zb-eeeeee\n') }],
].map(([id, files]) => loose(
  `project/${id}`, files,
  json('list', '--all'), json('check'), run('check'), json('show', 'zb-aaaaaa'),
  json('update', 'zb-aaaaaa', '-p', 'high'), json('check', '--fix'), run('check'),
));

const session = (id, files, ...mcp) => test(`mcp/${id}`, files, { mcp });
/** A call of `update_issue` that is `length` bytes long without its line feed. */
const longUpdate = (length) => {
  const line = (body) => JSON.stringify({ jsonrpc: '2.0', id: 2, method: 'tools/call', params: { name: 'update_issue', arguments: { id: 'zb-aaaaaa', body } } });
  return line('x'.repeat(length - line('').length));
};
const mcp = [
  session('handshake', PROJECT),
  session('tools', PROJECT, { method: 'tools/list', params: {} }),
  session('outside-project', {}, call('list_issues', {}), call('check_issues', {})),
  test('mcp/directory-argument', { 'a/.zban/config.toml': CONFIG, 'b/': null }, {
    cwd: 'b', mcp: [call('create_issue', { title: 'T', directory: 'relative' }), call('list_issues', {})],
  }),
  test('mcp/update-directory-argument', { ...PROJECT, 'other/.zban/config.toml': CONFIG, 'other/.zban/zb-aaaaaa.md': issue('Other', 9) }, {
    mcp: [call('update_issue', { id: 'zb-aaaaaa', status: 'done', directory: '$ROOT/other' }), call('update_issue', { id: 'zb-aaaaaa', status: 'draft' })],
  }),
  test('mcp/directory-option', { 'a/.zban/config.toml': CONFIG }, { args: ['-C', 'a'], mcp: [call('create_issue', { title: 'T' })] }),
  session('create', EMPTY, call('create_issue', { title: 'New', type: 'bug', tags: ['a'], body: 'Body\n' }), call('show_issues', { ids: ['$1'] })),
  session('list', PROJECT, call('list_issues', {}), call('list_issues', { ready: true }), call('list_issues', { status: ['done'], search: 'fin' })),
  session('update', PROJECT, call('update_issue', { id: 'zb-bbbbbb', replace_old: ['- [ ] Step'], replace_new: ['- [x] Step'] }), call('update_issue', { id: 'zb-bbbbbb', status: 'done', append: 'Summary' })),
  session('update-fields', PROJECT, call('update_issue', { id: 'zb-aaaaaa', title: 'New', priority: 'high', add_tag: ['x'], remove_tag: ['cli'], add_related: ['zb-dddddd'] })),
  session('update-refused', PROJECT, call('update_issue', { id: 'zb-bbbbbb', status: 'done' }), call('update_issue', { id: 'zb-zzzzzz', status: 'todo' }), call('update_issue', { id: 'zb-aaaaaa', add_blocked_by: ['zb-bbbbbb'] }), call('update_issue', { id: 'zb-eeeeee', status: 'done' })),
  session('delete-and-check', PROJECT, call('delete_issue', { id: 'zb-dddddd' }), call('delete_issue', { id: 'zb-aaaaaa' }), call('check_issues', { fix: true })),
  session('create-large-body', EMPTY, call('create_issue', { title: 'First' }), call('create_issue', { title: 'Second', blocked_by: ['$1'], body: 'x'.repeat(2 ** 17) })),
  // Rust ignores a message of more than 16 MiB, counted with its line feed.
  session('update-longest-message', PROJECT, { line: longUpdate(2 ** 24 - 1) }),
  loose('mcp/odd-too-long-message', PROJECT, { mcp: [longUpdate(2 ** 24)] }),
  session('update-large-body', PROJECT, call('update_issue', { id: 'zb-aaaaaa', body: 'x'.repeat(5 * 2 ** 20) })),
  loose('mcp/odd-meta-null', PROJECT, { mcp: [{ method: 'tools/call', params: { name: 'update_issue', _meta: null, arguments: { id: 'zb-aaaaaa', status: 'draft' } } }] }),
  loose('mcp/odd-null-arguments', PROJECT, { mcp: [call('update_issue', null)] }),
  loose('mcp/odd-duplicate-key', PROJECT, { mcp: [{ line: '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"update_issue","arguments":{"id":"zb-aaaaaa","append":"a","append":"b"}}}' }] }),
  loose('mcp/odd-malformed-line', PROJECT, { mcp: ['{oops', call('update_issue', { id: 'zb-aaaaaa', status: 'draft' })] }),
  loose('mcp/odd-empty-lists', PROJECT, { mcp: [{ method: 'resources/list' }, { method: 'prompts/list' }] }),
  loose('mcp/odd-client-response', PROJECT, { mcp: ['{"jsonrpc":"2.0","id":77,"result":{}}', call('update_issue', { id: 'zb-aaaaaa', status: 'draft' })] }),
  session('update-null-options', PROJECT, call('update_issue', { id: 'zb-aaaaaa', title: null, status: 'draft' })),
  ...[
    ['unknown-argument', call('update_issue', { id: 'zb-aaaaaa', nope: 1 })],
    ['wrong-type', call('update_issue', { id: 'zb-aaaaaa', force: 'yes' })],
    ['string-for-list', call('update_issue', { id: 'zb-aaaaaa', add_tag: 'x' })],
    ['missing-argument', call('update_issue', {})],
    ['no-arguments', { method: 'tools/call', params: { name: 'update_issue' } }],
    ['conflicting', call('update_issue', { id: 'zb-aaaaaa', parent: 'zb-eeeeee', no_parent: true })],
    ['unknown-tool', call('nope', {})],
    ['unknown-method', { method: 'nope/nope', params: {} }],
  ].map(([id, message]) => loose(`mcp/update-${id}`, PROJECT, { mcp: [message, call('update_issue', { id: 'zb-aaaaaa', priority: 'high' })] })),
  ...['2025-11-25', '2025-03-26', '2024-11-05', '1999-01-01'].map((protocolVersion) => test(`mcp/protocol-${protocolVersion}`, EMPTY, {
    raw: true,
    mcp: [{ method: 'initialize', params: { protocolVersion, capabilities: {}, clientInfo: { name: 'x', version: '0' } } }, { method: 'ping' }],
  })),
  test('mcp/end-of-input', EMPTY, { raw: true, mcp: [] }),
];

export const cases = [
  ...init, ...create, ...invalid, ...usage, ...read, ...update, ...damaged, ...body, ...project, ...mcp,
];
