#!/bin/sh
# Runs every test of zban: those in src/, then those in tests/ against a debug build.
#
#   scripts/test.sh [NAME]
#
# NAME selects the tests in tests/ whose name contains it, such as `ids::`. Set ZBAN_BIN to the
# absolute path of another debug zban to run them against that one. Every part runs even if an
# earlier one failed, and the script then fails at the end.
set -eu
usage() {
  echo "usage: scripts/test.sh [NAME]" >&2
  exit 2
}
[ $# -le 1 ] || usage
name=${1-}
case ${1-none} in
  '' | -*) usage ;;
esac
cd "$(dirname "$0")/.."
root=$(pwd -P)
mkdir -p target
failed=

if scripts/blood build zban.debug.main -o out/zban-debug; then
  built=$root/src/out/zban-debug
else
  failed="$failed build"
  # Not the program of an earlier build, which would hide this failure from the suite.
  built=
fi
export ZBAN_BIN="${ZBAN_BIN:-$built}"
scripts/blood test || failed="$failed blood-test"

# Blood takes a dot between the parts of a name.
log=$(mktemp "$root/target/test.XXXXXXXX")
trap 'rm -f "$log" "$log.status"' EXIT
{
  status=0
  if [ -n "$name" ]; then
    scripts/blood --tests test -k "$(printf %s "$name" | sed 's/::/./g')" 2>&1 || status=$?
  else
    scripts/blood --tests test 2>&1 || status=$?
  fi
  echo "$status" > "$log.status"
} | tee "$log"
# A run without a test, as after a typing error in NAME, must not look like a pass.
picked=$(sed -n 's/^\(ok \)\{0,1\}listed=[0-9]* picked=\([0-9]*\) .*/\2/p' "$log" | tail -n 1)
if [ "$(cat "$log.status")" != 0 ] || [ "${picked:-0}" = 0 ]; then failed="$failed blood-suite"; fi

if [ -n "$failed" ]; then
  echo "scripts/test.sh: failed:$failed" >&2
  exit 1
fi
