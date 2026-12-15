#!/usr/bin/env bash
set -euo pipefail

mkdir -p "$RUNNER_TEMP/dist"
pkg_dir=$(node scripts/package-npm.mjs main "$RUNNER_TEMP/npm-stage")
tarball=$(npm pack "$pkg_dir" --pack-destination "$RUNNER_TEMP/dist")

# npm pack can omit files such as symlinks. Check each source path by name.
listing=$(tar -tzf "$RUNNER_TEMP/dist/$tarball")
mapfile -t docs < <(find docs ! -type d | LC_ALL=C sort)
for required in package.json bin/zban.cjs README.md LICENSE-MIT LICENSE-APACHE docs/index.mara.md "${docs[@]}"; do
  if ! grep -Fxq -- "package/$required" <<< "$listing"; then
    echo "::error::$required is missing from @convesoft/zban"
    exit 1
  fi
done
