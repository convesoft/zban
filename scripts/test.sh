#!/bin/sh
# Runs every test of zban: those in src/, then those in tests/ against a debug build. Of the latter,
# some are in Blood and the rest still in Rust (zb-exzx6g).
#
#   scripts/test.sh [NAME] [OPTIONS OF cargo test]
#
# NAME selects the tests in tests/ whose name contains it, such as `ids::`. Set ZBAN_BIN to the
# absolute path of another debug zban to run them against that one. Every part runs even if an
# earlier one failed, and the script then fails at the end.
set -eu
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

log=$(mktemp -d "$root/target/test.XXXXXXXX")
trap 'rm -rf "$log"' EXIT
# Runs a command, shows its output and keeps it with the exit status under the name $1.
logged() {
  name=$1
  shift
  {
    status=0
    "$@" 2>&1 || status=$?
    echo "$status" > "$log/$name.status"
  } | tee "$log/$name"
}
case ${1:-} in
  '' | -*) logged blood scripts/blood --tests test ;;
  # Rust separates the parts of a name with `::` and Blood with a dot.
  *) logged blood scripts/blood --tests test -k "$(printf %s "$1" | sed 's/::/./g')" ;;
esac
logged cargo cargo test --locked "$@"

# NAME may select tests of one language only. With a typing error it selects none, which must not
# look like a pass.
if grep -q 'no matching tests' "$log/blood"; then
  if grep -q '^running 0 tests' "$log/cargo"; then failed="$failed no-test-selected"; fi
elif [ "$(cat "$log/blood.status")" != 0 ]; then
  failed="$failed blood-suite"
fi
[ "$(cat "$log/cargo.status")" = 0 ] || failed="$failed cargo-test"

if [ -n "$failed" ]; then
  echo "scripts/test.sh: failed:$failed" >&2
  exit 1
fi
