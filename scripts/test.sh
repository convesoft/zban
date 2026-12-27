#!/bin/sh
# Runs every test of zban: those in src/, then those in tests/ against a debug build. Of the latter,
# some are in Blood and the rest still in Rust (zb-exzx6g).
#
#   scripts/test.sh [NAME] [OPTIONS OF cargo test]
#
# NAME selects the tests in tests/ whose name contains it, such as `ids::`. Set ZBAN_BIN to the
# absolute path of another debug zban to run them against that one. Every part runs even if an
# earlier one failed, and the script then fails at the end. An option that runs no test, such as
# `--no-run` or `-- --list`, fails too, so that no run without tests looks like a pass.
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
  part=$1
  shift
  {
    status=0
    "$@" 2>&1 || status=$?
    echo "$status" > "$log/$part.status"
  } | tee "$log/$part"
}
case ${1:-} in
  '' | -*)
    name=
    logged blood scripts/blood --tests test
    ;;
  *)
    name=$1
    # Rust separates the parts of a name with `::` and Blood with a dot.
    logged blood scripts/blood --tests test -k "$(printf %s "$name" | sed 's/::/./g')"
    ;;
esac
logged cargo cargo test --locked "$@"

# A part that ran no test must not look like a pass. Only NAME may leave one language without a test,
# but not both, as a typing error does.
blood=$(sed -n 's/^\(ok \)\{0,1\}listed=[0-9]* picked=\([0-9]*\) .*/\2/p' "$log/blood" | tail -n 1)
cargo=$(sed -n 's/^running \([0-9]*\) tests\{0,1\}$/\1/p' "$log/cargo" | tail -n 1)
if [ -n "$name" ] && [ "$blood" = 0 ] && grep -q '^refused .*: no matching tests$' "$log/blood"; then
  if [ "$cargo" = 0 ]; then failed="$failed no-test-selected"; fi
elif [ "$(cat "$log/blood.status")" != 0 ] || [ "${blood:-0}" = 0 ]; then
  failed="$failed blood-suite"
fi
if [ "$(cat "$log/cargo.status")" != 0 ] || [ -z "$cargo" ] || { [ -z "$name" ] && [ "$cargo" = 0 ]; }; then
  failed="$failed cargo-test"
fi

if [ -n "$failed" ]; then
  echo "scripts/test.sh: failed:$failed" >&2
  exit 1
fi
