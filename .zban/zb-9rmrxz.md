---
title: The test of a closed pipe fails on macOS
status: in-progress
type: bug
priority: high
discovered_from: zb-g6tjmf
created_at: 2026-12-28T10:56:18Z
---

The dry run of `release.yml` for 2.0.0-rc.6 failed on macOS (https://github.com/convesoft/zban/actions/runs/52279699715). `a_closed_pipe_is_no_error` in `tests/cli_errors_tests.blood` got `pipe: Interrupted system call` on standard error.

The message is from Bash, not from zban. The test opens a named pipe with `: <pipe & exec >pipe`. The background reader ends as soon as both sides are open, and on macOS its SIGCHLD can interrupt the opening in Bash. zban then writes to the normal output instead of a closed pipe. The test came with #177 and had never run on macOS.

## Done when

- [ ] The test sets up the closed pipe without a background process.
- [ ] The test fails when zban reports a closed pipe as an error.
- [ ] `dev checks` passes.
- [ ] A dry run of `release.yml` passes with this change, macOS included.
