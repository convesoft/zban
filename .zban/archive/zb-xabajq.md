---
title: Upgrade zban from Blood 0.0.25 to Blood 0.0.28
status: done
type: task
created_at: 2026-12-30T22:23:15Z
closed_at: 2026-12-30T22:33:46Z
---

Upgrade zban from Blood 0.0.25 to the official upstream Blood 0.0.28 release (`ADR-BLOOD-BINARY`, `ADR-BLOOD-DEPENDENCIES`), preserving existing CLI, MCP, npm bindings, storage format, concurrency guarantees, and write-safety guards (`REQ-NO-LOST-UPDATES`, `REQ-PRESERVE-CONTENT`, `REQ-MCP-STDIO`, `REQ-SURFACE-PARITY`).

## Done when

- [x] Review upstream Blood 0.0.26, 0.0.27, and 0.0.28 release notes, migration rules, and `mcp`/`md`/`yaml` package diffs against zban behavior.
- [x] Update `src/package.blood`, `src/package.lock`, `.github/actions/install-blood/action.yml` checksums, and docs (`README.md`, any affected Mara docs) for Blood 0.0.28.
- [x] Apply minimal source/test adjustments required for Blood 0.0.28 without changing zban's external behavior.
- [x] Verify `scripts/blood` selects Blood 0.0.28 (while keeping the machine default unchanged) and isolates stores between checkouts, including warm-store seeding (`--share`).
- [x] Pass `dev checks`, `dev test --variant bindings`, `dev verify guards`, `scripts/lint-workflows.sh`, and Mara `verification-changes` / `test-changes` comparison against `main`.
- [x] Pass `targets.yml` dispatched on the candidate branch to verify static Linux release binaries on x86-64 and ARM64.
- [x] Pass independent `thermo-nuclear-review` of the pushed head and CI on the pull request.

## Notes

- Sensitive paths touched (`src/package.blood`, `.github/actions/install-blood/action.yml`, and possibly `scripts/`): requires `thermo-nuclear-review`.
- Keep machine default Blood toolchain (`0.0.25`) and installed `zban` unchanged.
- Do not publish a release. macOS remains untested unless run on macOS.

## Summary of Changes

Upgraded zban from Blood 0.0.25 to the official upstream Blood 0.0.28 release while preserving CLI, MCP, npm bindings, storage format, concurrency guarantees, and write-safety guards.

- Pinned `toolchain: "0.0.28"` in `src/package.blood`, updated all 7 locked Blood packages (`ansi`, `html`, `jsonrpc`, `mcp`, `mcp.stdio`, `md`, `yaml`) to `v0.0.28` (`c3b7430d145e`) in `src/package.lock`, updated Linux x86_64, Linux ARM64, and macOS ARM64 SHA-256 checksums in `.github/actions/install-blood/action.yml` from upstream `SHA256SUMS.txt`, and updated `README.md`.
- Updated `src/server.blood` to convert `mcp.JsonObject` via `.into_value()` for `mcp.Tool.Result.structured` (changed to `Option<mcp.JsonValue>` in Blood 0.0.27) while keeping object validation and the explicit `16 * 1024 * 1024 - 1` message limit.
- Updated `src/header.blood` (`is_yaml_int`) so `plain_round_trips` quotes all YAML 1.2.2 Core Schema integers (`[-+]?[0-9]+`, `0o[0-7]+`, `0x[0-9a-fA-F]+`), preserving quoting after Blood 0.0.27 changed `yaml.Doc.as_f64` to return `.None` for untagged plain integers. Added >63-bit decimal cases in `src/header_tests.blood` and updated `ADR-BLOOD-DEPENDENCIES`.
- Mara Blood grammar remains pinned at `0.0.24` (supported by installed Mara `0.4.1-rc.4`).
- Touched Mara IDs: ADR-BLOOD-BINARY, ADR-BLOOD-DEPENDENCIES, REQ-PRESERVE-CONTENT, REQ-ONE-FILE, REQ-NO-LOST-UPDATES, REQ-MCP-STDIO, REQ-SURFACE-PARITY.

### Verification

- `scripts/blood` compiler selection and store isolation: verified `scripts/blood` and `scripts/blood --tests` select Blood 0.0.28 while machine default stays 0.0.25 and installed `zban` stays `2.0.0-rc.5`; verified isolated per-checkout stores and `--share` warm-store seeding across separate checkouts (after `check`, `test`, and `load .`).
- `scripts/lint-workflows.sh`: passed (0 errors).
- `dev checks`: passed (`blood check` on `src/` and `tests/`, `tsc -p npm`, `zban check`, Mara schema & project validation, `verify:contracts`: 322 test results, 36 contracts judged, 0 problems).
- `dev test --variant bindings`: passed (20/20 Vitest tests).
- `dev verify guards` (`1/4`, `2/4`, `3/4`, `4/4`): passed (48/48 broken guards caught).
- Mara `verification-changes` and `test-changes` against `c036edc`: `complete`, 322 tests before and after, 0 verification gaps, 1 expected `decision-changed` review row on `ADR-BLOOD-DEPENDENCIES`.
- Dispatched `targets.yml` on `chore/upgrade-blood-0-0-28` (run `52853418857`): passed on `x86_64-unknown-linux-musl` (1m44s) and `aarch64-unknown-linux-musl` (1m33s), verifying static musl release binaries and debug/release test suites.
- Independent `thermo-nuclear-review` (Codex `gpt-6.3-astra`) on `03dd429637e5db0ac2a5752ba4e8669e08babe9e`: no High or Medium findings; one Low observation on Blood 0.0.27's new 1 KiB `max_id_bytes` and `max_progress_token_bytes` defaults.
- PR #198 CI covers the final `.zban/`-only closure commit on the pull request; macOS remains untested until the next `release.yml` dry run.

### Approaches Considered and Ruled Out

- Overriding `mcp.Session.Config.max_id_bytes` and `max_progress_token_bytes` from Blood 0.0.27's 1 KiB defaults to 16 MiB: ruled out because those defaults are intentional upstream MCP DoS hardening and `ADR-BLOOD-DEPENDENCIES` accepts upstream `mcp` protocol defaults unless they break zban's tested contracts.
- Modifying `scripts/build-release.sh` to resolve pinned Blood license files independently of `PATH`: ruled out because CI's `install-blood` puts the pinned 0.0.28 toolchain first on `PATH`, and modifying `scripts/build-release.sh` would widen the diff onto a `release.yml` sensitive path without improving CI behavior.
- Dropping `mcp.JsonObject.parse(text)` in favor of `mcp.JsonValue.parse(text)` in `src/server.blood`: ruled out because `JsonObject.parse(text)?.into_value()` preserves the invariant that tool structured output is always a JSON object.
