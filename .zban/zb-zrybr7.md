---
title: Say how a project allows the install script of zban
status: todo
type: task
discovered_from: zb-02vp6x
created_at: 2026-12-29T21:24:50Z
---

The guide for TypeScript sends readers to the README to allow the install script. The README covers global installations only, and npm refuses `--allow-scripts` for an installation in a project (`EALLOWSCRIPTS`). A program that uses the bindings is such a project.

- [ ] Show both forms in `docs/typescript.mara.md`: `"allowScripts": { "@convesoft/zban": true }` in `package.json` for npm, and `allowBuilds` in `pnpm-workspace.yaml` for pnpm. The first was tried with npm 11.21.3 and 2.0.0-rc.7.
