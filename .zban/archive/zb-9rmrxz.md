---
title: The test of a closed pipe fails on macOS
status: done
type: bug
priority: high
discovered_from: zb-g6tjmf
created_at: 2026-12-28T10:56:18Z
closed_at: 2026-12-28T11:01:12Z
---

The dry run of `release.yml` for 2.0.0-rc.6 failed on macOS (https://github.com/convesoft/zban/actions/runs/52279699715). `a_closed_pipe_is_no_error` in `tests/cli_errors_tests.blood` got `pipe: Interrupted system call` on standard error.

The message is from Bash, not from zban. The test opens a named pipe with `: <pipe & exec >pipe`. The background reader ends as soon as both sides are open, and on macOS its SIGCHLD can interrupt the opening in Bash. zban then writes to the normal output instead of a closed pipe. The test came with #177 and had never run on macOS.

## Done when

- [x] The test sets up the closed pipe without a background process.
- [x] The test fails when zban reports a closed pipe as an error.
- [x] `dev checks` passes.
- [x] A dry run of `release.yml` passes with this change, macOS included.

## Summary of Changes

The test opens the named pipe for reading and writing in Bash itself, opens it as standard output and closes the first descriptor. No process ends meanwhile. If a step of the setup fails, the run ends with 125, which no case expects. The program is unchanged.

Checks:

- `dev checks` passed with 302 test results.
- The test fails without the `.BrokenPipe` case in `src/command.blood`, and when the setup fails silently.
- The dry run https://github.com/convesoft/zban/actions/runs/52280370027 passed on all runners, macOS included. It ran on c8d2705, before the exit with 125 was added. The dry run on `main` after the merge covers the final form.

The failure was not reproduced on a Mac. The cause follows from the message, which names `$0` and the pipe as Bash does, and from the output, which zban wrote in full.

Ruled out: repeating the opening after an interruption, because it keeps the race. Skipping the test on macOS, because it would hide a real failure there.
