---
title: Bring AGENTS.md up to date with the agent instructions template
status: done
type: task
created_at: 2026-12-25T14:46:51Z
closed_at: 2026-12-25T14:51:02Z
---

AGENTS.md lacks decisions that the `set-up-agents-md` template asks each project to state.

## Done when

- [x] Copy the delegation table from the Mara repository.
- [x] Settle the hand-in, review and smaller missing rules with the maintainer and add the approved ones.

## Summary of Changes

Added Mara's delegation table and the default hand-in, review policy, temporary files, ruled-out approaches and marker rules to AGENTS.md. Enabled auto-merge in the GitHub repository settings, which the hand-in rule needs.

Ruled out: a rule against `Co-Authored-By` trailers, which the maintainer is removing from the template. The Commands and Verification sections belong to the `set-up-project-commands` and `govern-verification` skills.

`zban check` passed, the table is identical to Mara's, and `orchestrator_capabilities` lists every model and reasoning level in it.
