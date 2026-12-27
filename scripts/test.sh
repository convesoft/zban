#!/bin/sh
# Runs every test of zban: those in Blood, then the suite in tests/ against a debug build.
#
#   scripts/test.sh [ARGUMENTS OF cargo test]
#
# Set ZBAN_BIN to the absolute path of another debug zban to run the suite against that one. Every
# part runs even if an earlier one failed, and the script then fails at the end.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd -P)
failed=

if scripts/blood build zban.debug.main -o out/zban-debug; then
  built=$root/src/out/zban-debug
else
  failed="$failed build"
  # Not the program of an earlier build, which would hide this failure from the suite.
  built=
fi
scripts/blood test || failed="$failed blood-test"
ZBAN_BIN=${ZBAN_BIN:-$built} cargo test --locked "$@" || failed="$failed cargo-test"

if [ -n "$failed" ]; then
  echo "scripts/test.sh: failed:$failed" >&2
  exit 1
fi
