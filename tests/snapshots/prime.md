# zban workflow

zban stores Markdown issues in `.zban/` and closed ones in `.zban/archive/`.
Edit them only with `zban` commands. Project instructions take precedence.

Commands print text for people. Add `--json` to get one JSON document with
every field; a failure then prints `{"error": {"code": ..., "message": ...}}`
with a stable code. Options that take text read standard input when given `-`,
which suits multi-line bodies: `zban create "Title" --body - <<'EOF'`.

## Track work in zban

- Track work beyond this step in issues, not todo lists, plan files or TODOs.
- One outcome per issue. Group larger work under an epic with
  `--parent`, and order steps with `--blocked-by`.
- Park planned epics, backlog and human-only work as `draft`: nothing
  under a `draft` is ready.
- Include the goal, context and `- [ ]` tasks for readers without this chat.

## Before starting

1. Find an existing issue: `zban list --search TEXT`, or
   `zban show ID` if the user names one.
2. Otherwise create one: `zban create "Title" --type task --body -`.
3. Set it in progress: `zban update ID --status in-progress`.

## While working

- Add new tasks and tick completed ones:
  `zban update ID --replace-old "- [ ] Step" --replace-new "- [x] Step"`.
- File unrelated work separately and continue:
  `zban create "Title" --type bug --discovered-from ID`.
- An update writes nothing on validation failure or `conflict`.
  On `conflict`, show the issue again before retrying.
- A disk error can stop an update between writes. If an error lists
  applied changes, do not repeat the update. Inspect the files and apply
  only the missing edits. Use `zban check --fix` for misplaced files.
- Fix skipped or `unreadable` files by hand until `zban check` reports no errors.

## Finishing

- Close with a summary of what changed and the checks you ran:
  `zban update ID --append "## Summary of Changes ..." --status done`.
- Unchecked task items block `done` (`unchecked_items`), and open children
  block `done` and `cancelled` (`open_children`): finish, close or move them
  to follow-up issues. Use `--force` only if the user agrees.
- To abandon work, append `## Reasons for Cancelling` and set `cancelled`.

## Committing

Commit issue files, archive moves included, with the code they describe.

## Handoffs

- Write a note for the next session only when asked, before this chat ends:
  `zban update ID --handoff -`. It replaces any earlier note.
- Record the commit, branch and whether the tree is clean; what is done, next,
  and blocked or uncertain; rejected approaches; and files touched. Use plain
  bullets: no task items, diffs, or `#` or `##` headings.
- Resume only when asked: find the issue with `zban list --status in-progress`,
  asking the user if several match, and check its note against the repository
  first.
- When closing, add `--no-handoff` and keep the rejected approaches in
  the summary.

## Finding work

- `zban list --ready` lists issues that can start now, best first. Offer the top
  ones to the user rather than starting one unasked.
- Show an issue before starting it, and read what its body refers to.

## Reference

Types: `epic`, `feature`, `bug`, `task`.
Statuses: `draft`, `todo`, `in-progress`, `done`, `cancelled`. New issues are `todo`; `done` and `cancelled` are closed.
Priorities, highest first: `critical`, `high`, `normal`, `low`, `deferred`.

Relations: `parent`, `blocked_by` (issues to close first), `related` and
`discovered_from`. `zban show` shows both directions.

An issue is ready when it is `todo`, not an epic, all its blockers are closed,
and no ancestor is closed, blocked or a `draft`.
The reasons in `not_ready` are `status`, `epic`, `blocked_by:<id>`, `ancestor_closed:<id>`, `ancestor_blocked:<id>`, `ancestor_draft:<id>`.

Commands and their options. `...` marks a repeatable option, IDs ignore case,
and every command takes `-C DIR` to act as if started in `DIR`.

- `zban list [--status S]... [--type T]... [--priority P]... [--tag T]... [--not-tag T]... [--parent ID] [--ready] [--search TEXT] [--all]`:
  open issues unless `--all` or `--status` asks for closed ones.
  Repeated values of one option match any of them; `--parent` matches
  direct children only; `--not-tag` leaves out issues carrying any of
  its tags.
- `zban show ID...`: full issues, with the body and the reverse relations.
- `zban create TITLE [--type T] [--status S] [--priority P] [--tag T]... [--parent ID] [--blocked-by ID]... [--related ID]... [--discovered-from ID] [--body TEXT|-]`
- `zban update ID [--status S] [--type T] [--priority P] [--title TEXT] [--add-tag T]... [--remove-tag T]... [--parent ID | --no-parent] [--add-blocked-by ID]... [--remove-blocked-by ID]... [--add-related ID]... [--remove-related ID]... [--discovered-from ID | --no-discovered-from] [--body TEXT|-] [--append TEXT|-] [--replace-old TEXT --replace-new TEXT]... [--handoff TEXT|- | --no-handoff] [--force]`:
  body edits apply in the order `--body`, replacements,
  `--append`, then the handoff. Each `--replace-old` text must
  occur exactly once (`text_not_found`, `text_ambiguous`).
- `zban delete ID`: only for an issue no other issue refers to. To drop
  work, cancel the issue instead.
- `zban check [--fix]`: reports problems in `.zban/` with stable codes and
  exits with status 1 when any is an error. `--fix` only moves
  misplaced files and deletes leftover temporary files.
