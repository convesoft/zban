#!/usr/bin/env bash
# Lints .github/workflows/ with pinned releases of actionlint and of shellcheck, with which
# actionlint checks the `run` scripts. Each run downloads both and verifies their checksums. To move
# to another release, change its version and checksums here.
set -euo pipefail
cd "$(dirname "$0")/.."

actionlint=1.7.12
shellcheck=0.12.0
case $(uname -sm) in
  "Linux x86_64")
    actionlint_file=linux_amd64 actionlint_sha256=8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8
    shellcheck_file=linux.x86_64 shellcheck_sha256=11b3672390576d2dc9d7172d52d51a90f917100b07e0f840a1a96bcc6bc9294e
    ;;
  "Linux aarch64")
    actionlint_file=linux_arm64 actionlint_sha256=325e971b6ba9bfa504672e29be93c24981eeb1c07576d730e9f7c8805afff0c6
    shellcheck_file=linux.aarch64 shellcheck_sha256=67c620344c90f87fe229844d537bc45499c9e6bb93efeb136d0ccf05b6f51aed
    ;;
  "Darwin arm64")
    actionlint_file=darwin_arm64 actionlint_sha256=aba9ced2dee8d27fecca3dc7feb1a7f9a52caefa1eb46f3271ea66b6e0e6953f
    shellcheck_file=darwin.aarch64 shellcheck_sha256=c014f7e5f766d68c9ce6f2cd322f8c2b7e531dc7ad7f008b30ec76b6d606a307
    ;;
  *) echo "no actionlint for $(uname -sm)" >&2; exit 1 ;;
esac

tools=$(mktemp -d)
trap 'rm -rf "$tools"' EXIT

# fetch URL SHA256 MEMBER: extracts one file of the archive, only if the checksum matches.
fetch() {
  curl -fsSL --retry 3 -o "$tools/archive" "$1"
  echo "$2  $tools/archive" | shasum -a 256 -c - > /dev/null
  tar -xzf "$tools/archive" -C "$tools" "$3"
}
fetch "https://github.com/rhysd/actionlint/releases/download/v$actionlint/actionlint_${actionlint}_$actionlint_file.tar.gz" \
  "$actionlint_sha256" actionlint
fetch "https://github.com/koalaman/shellcheck/releases/download/v$shellcheck/shellcheck-v$shellcheck.$shellcheck_file.tar.gz" \
  "$shellcheck_sha256" "shellcheck-v$shellcheck/shellcheck"

# actionlint skips the `run` scripts without an error when it cannot start shellcheck.
"$tools/shellcheck-v$shellcheck/shellcheck" --version > /dev/null

# No workflow holds Python, so a pyflakes on PATH does not matter.
"$tools/actionlint" -shellcheck "$tools/shellcheck-v$shellcheck/shellcheck" -pyflakes= "$@"
