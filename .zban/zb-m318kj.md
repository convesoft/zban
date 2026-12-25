---
title: Lint workflows and scan dependencies in CI
status: draft
type: task
priority: low
discovered_from: zb-yfsv2w
created_at: 2026-12-25T16:28:53Z
---

CI runs neither actionlint nor a vulnerability scan of the dependencies, such as cargo-audit. The release fixes #37 and #62 were in code that pull requests do not exercise. The release dry run caught the fault behind #62, and actionlint passes that broken workflow, so linting complements the dry run and does not replace it.

actionlint reported nothing on the current workflows except the unknown label `blacksmith-6vcpu-macos-15`, which needs its configuration file.

## Done when

- [ ] CI runs actionlint on `.github/workflows/`, and its configuration file declares the Blacksmith label.
- [ ] CI scans `Cargo.lock` for known vulnerabilities, or the reason not to is recorded here.
- [ ] Each check is shown to fail on a deliberate fault.
