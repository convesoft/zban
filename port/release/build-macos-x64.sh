#!/bin/sh
# Builds the port for x86_64-apple-darwin on an Apple silicon Mac.
#
#   port/release/build-macos-x64.sh OUT
#
# Blood 0.0.23 cannot do this itself: its objects subtract symbols that another object defines,
# which LLVM rejects for this target. Merged into one module, both symbols are in one object.
# Blood commit e83dea25 fixes it, so use a plain `blood build --target` from the next release on.
# LLVM_BIN names the directory of LLVM 21, the version that Blood 0.0.23 writes IR for.
set -eu
out=$1
: "${LLVM_BIN:?}"
cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
blood build --target x86_64-apple-darwin --emit ir -o "$scratch/ir"
"$LLVM_BIN/llvm-link" "$scratch"/ir/*.ll -o "$scratch/zban.bc"
"$LLVM_BIN/clang" --target=x86_64-apple-macos14.4 -O2 -c "$scratch/zban.bc" -o "$scratch/zban.o"
xcrun clang -arch x86_64 -mmacosx-version-min=14.4 -Wl,-dead_strip "$scratch/zban.o" -o "$out"
