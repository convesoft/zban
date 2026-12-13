---
title: Decide how to isolate in-process tests from an inherited write pause
status: draft
type: task
priority: deferred
discovered_from: zb-qd0jhm
created_at: 2026-12-13T17:19:00Z
---

With ZBAN_TEST_PAUSE pointing to a missing directory, 11 tests in tests/issue_files.rs return io on both 9d4e139 and 303548e. They call the debug library in the test process. Clearing the variable on spawned children cannot affect those calls. See ADR-DEBUG-PAUSE-POINT.

- [ ] Decide whether to isolate direct library tests from an exported pause setting or document the test environment.
- [ ] Check the chosen approach against the real pause tests and the normal suite.
