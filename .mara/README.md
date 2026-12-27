# Project knowledge

Install the repository's Mara version and fetch the pinned grammars.

```sh
pnpm install --frozen-lockfile
pnpm mara --no-daemon code add blood
pnpm mara --no-daemon code add rust
pnpm mara --no-daemon code add yaml
pnpm mara --no-daemon schema validate
pnpm mara --no-daemon project validate
```

[The docs index](../docs/index.mara.md) lists the topic pages.
[Agent instructions](../AGENTS.md#mara) explain how to ground a change,
link checks, and update the docs. The [configuration](config.toml) indexes
the declarations and tests of the Blood programs and of the Rust suite, and named
workflow steps. Add a language entry before
placing markers in another file family.
