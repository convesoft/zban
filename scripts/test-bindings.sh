#!/bin/sh
# Runs the tests of the TypeScript bindings in npm/ against a debug build of zban, or against the
# program that ZBAN_BIN names by its absolute path. Arguments go to Vitest.
set -eu
cd "$(dirname "$0")/.."
if [ -z "${ZBAN_BIN:-}" ]; then
  scripts/blood build zban.debug.main -o out/zban-debug
  ZBAN_BIN=$(pwd -P)/src/out/zban-debug
fi
export ZBAN_BIN
exec node_modules/.bin/vitest run --root npm "$@"
