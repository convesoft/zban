#!/bin/sh
# Builds the release program for one target of ADR-BLOOD-BINARY, with its licence notices.
#
#   scripts/build-release.sh TARGET DIR
#
# Writes DIR/zban and DIR/THIRD-PARTY-NOTICES.txt. Linux targets need musl-dev and are built on a
# machine of the same processor. Both macOS targets are built on Apple silicon.
set -eu
target=$1
mkdir -p "$2"
dir=$(cd "$2" && pwd -P)
cd "$(dirname "$0")/../src"

# Blood compiles for newer processors by default. The macOS version is the oldest with the calls
# that Blood's runtime needs, not the version of the machine.
case $target in
  x86_64-unknown-linux-musl) export BLOOD_CPU=x86-64 ;;
  aarch64-unknown-linux-musl) export BLOOD_CPU=generic ;;
  x86_64-apple-darwin) export BLOOD_CPU=x86-64 MACOSX_DEPLOYMENT_TARGET=14.4 ;;
  aarch64-apple-darwin) export MACOSX_DEPLOYMENT_TARGET=14.4 ;;
  *) echo "unknown target $target" >&2; exit 2 ;;
esac
case $target in
  *musl)
    # musl-copyright.txt is the COPYRIGHT file of these versions, which are the same. For another
    # version, compare the file with that of its source.
    musl=$(dpkg-query -W -f '${Version}' musl-dev)
    case $musl in
      1.2.4-* | 1.2.5-*) ;;
      *) echo "scripts/musl-copyright.txt is not checked for musl $musl" >&2; exit 1 ;;
    esac
    ;;
esac
# Both files get their names only when they are complete, the program last, so a failure leaves no
# program. A link with such a name is replaced and not followed.
rm -f "$dir/zban"
rm -f "$dir/THIRD-PARTY-NOTICES.txt"
new=$(mktemp -d "$dir/.release.XXXXXXXX")
trap 'rm -rf "$new"' EXIT
../scripts/blood build --release --target "$target" -o "$new/zban"

# The test hook of src/debug.blood must not be in a release (ADR-DEBUG-PAUSE-POINT). grep exits
# with 1 only when it read the whole file and found nothing.
status=0
LC_ALL=C grep -aq ZBAN_TEST_ "$new/zban" || status=$?
case $status in
  1) ;;
  0) echo "the $target build holds a test hook" >&2; exit 1 ;;
  *) echo "the $target build could not be searched for test hooks" >&2; exit 1 ;;
esac

# The oldest macOS that the program starts on, which README.md names.
case $target in
  *darwin)
    oldest=$(vtool -show-build "$new/zban" | awk '$1 == "minos" { print $2 }')
    if [ "$oldest" != "$MACOSX_DEPLOYMENT_TARGET" ]; then
      echo "the $target build needs macOS '$oldest', not $MACOSX_DEPLOYMENT_TARGET" >&2
      exit 1
    fi
    ;;
esac

home=$(dirname "$(readlink -f "$(command -v blood)")")
{
  echo "zban contains parts of Blood's standard library and packages. Their licences follow."
  for file in LICENSE THIRD-PARTY-NOTICES.md UNICODE-LICENSE.txt; do echo; cat "$home/$file"; done
  case $target in
    *musl)
      echo
      echo "zban contains musl, the C library, under the following licence."
      echo
      cat ../scripts/musl-copyright.txt
      echo
      echo "The package of musl that zban is built with adds the following."
      echo
      cat /usr/share/doc/musl-dev/copyright
      ;;
  esac
} > "$new/THIRD-PARTY-NOTICES.txt"
mv -f "$new/THIRD-PARTY-NOTICES.txt" "$dir/"
mv -f "$new/zban" "$dir/"
