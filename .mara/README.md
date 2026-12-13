# Project knowledge

Install the repository's Mara version and fetch the pinned Rust grammar.

```sh
pnpm install --frozen-lockfile
pnpm mara --no-daemon code add rust
pnpm mara --no-daemon schema validate
pnpm mara --no-daemon project validate
```

[The docs index](../docs/index.mara.md) lists the topic pages.
[Agent instructions](../AGENTS.md#mara) explain how to ground a change,
link checks, and update the docs. The [configuration](config.toml) indexes
Rust declarations and workflow comments. Add a language entry before
placing markers in another file family.
