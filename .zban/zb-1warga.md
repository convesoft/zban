---
title: A test of refused hard links fails as root
status: todo
type: bug
priority: low
discovered_from: zb-j25cv4
created_at: 2026-12-28T09:49:59Z
---

The review of zb-j25cv4 found this. It is older than that change.

The test `a directory without write permission refuses a real link as denied, not as unsupported` in `src/files_tests.blood` removes the write permission of a directory and expects `EACCES` for a hard link in it. Root may write there, so the link succeeds and the test fails, for example under `unshare -r`.

## Done when

- [ ] The test passes as root and still checks the refusal for other users.
