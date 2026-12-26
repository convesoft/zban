#!/bin/sh
# Builds the release program for one target of ADR-BLOOD-BINARY, with its licence notices.
#
#   port/release.sh TARGET DIR
#
# Writes DIR/zban and DIR/THIRD-PARTY-NOTICES.txt. Linux targets need musl-dev and are built on a
# machine of the same processor. Both macOS targets are built on Apple silicon.
set -eu
target=$1
mkdir -p "$2"
dir=$(cd "$2" && pwd -P)
cd "$(dirname "$0")"

# Blood compiles for newer processors by default. The macOS version is the oldest with the calls
# that Blood's runtime needs, not the version of the machine.
case $target in
  x86_64-unknown-linux-musl) export BLOOD_CPU=x86-64 ;;
  aarch64-unknown-linux-musl) export BLOOD_CPU=generic ;;
  x86_64-apple-darwin) export BLOOD_CPU=x86-64 MACOSX_DEPLOYMENT_TARGET=14.4 ;;
  aarch64-apple-darwin) export MACOSX_DEPLOYMENT_TARGET=14.4 ;;
  *) echo "unknown target $target" >&2; exit 2 ;;
esac
./blood build --release --target "$target" -o "$dir/zban"

# The test hook of port/debug.blood must not be in a release (ADR-DEBUG-PAUSE-POINT).
if LC_ALL=C grep -aq ZBAN_TEST_ "$dir/zban"; then echo "$dir/zban holds a test hook" >&2; exit 1; fi
home=$(dirname "$(readlink -f "$(command -v blood)")")
{
  echo "zban contains parts of Blood's standard library and packages. Their licences follow."
  for file in LICENSE THIRD-PARTY-NOTICES.md UNICODE-LICENSE.txt; do echo; cat "$home/$file"; done
  case $target in
    *musl)
      echo
      echo "zban contains musl, the C library, under the following licence."
      echo
      cat /usr/share/doc/musl-dev/copyright
      ;;
  esac
} > "$dir/THIRD-PARTY-NOTICES.txt"
