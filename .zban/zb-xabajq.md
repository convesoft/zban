---
title: Upgrade zban from Blood 0.0.25 to Blood 0.0.28
status: in-progress
type: task
created_at: 2026-12-30T22:23:15Z
---

Upgrade zban from Blood 0.0.25 to the official upstream Blood 0.0.28 release (`ADR-BLOOD-BINARY`, `ADR-BLOOD-DEPENDENCIES`), preserving existing CLI, MCP, npm bindings, storage format, concurrency guarantees, and write-safety guards (`REQ-NO-LOST-UPDATES`, `REQ-PRESERVE-CONTENT`, `REQ-MCP-STDIO`, `REQ-SURFACE-PARITY`).

## Done when

- [x] Review upstream Blood 0.0.26, 0.0.27, and 0.0.28 release notes, migration rules, and `mcp`/`md`/`yaml` package diffs against zban behavior.
- [x] Update `src/package.blood`, `src/package.lock`, `.github/actions/install-blood/action.yml` checksums, and docs (`README.md`, any affected Mara docs) for Blood 0.0.28.
- [x] Apply minimal source/test adjustments required for Blood 0.0.28 without changing zban's external behavior.
- [x] Verify `scripts/blood` selects Blood 0.0.28 (while keeping the machine default unchanged) and isolates stores between checkouts, including warm-store seeding (`--share`).
- [x] Pass `dev checks`, `dev test --variant bindings`, `dev verify guards`, `scripts/lint-workflows.sh`, and Mara `verification-changes` / `test-changes` comparison against `main`.
- [ ] Pass `targets.yml` dispatched on the candidate branch to verify static Linux release binaries on x86-64 and ARM64.
- [ ] Pass independent `thermo-nuclear-review` of the pushed head and CI on the pull request.

## Notes

- Sensitive paths touched (`src/package.blood`, `.github/actions/install-blood/action.yml`, and possibly `scripts/`): requires `thermo-nuclear-review`.
- Keep machine default Blood toolchain (`0.0.25`) and installed `zban` unchanged.
- Do not publish a release. macOS remains untested unless run on macOS.
