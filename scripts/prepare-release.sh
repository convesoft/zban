#!/usr/bin/env bash
# The checks of the job `prepare` in release.yml, before anything is built. Refuses a release that
# must not happen (ADR-NPM-DISTRIBUTION), then writes `sha` and `version` to GITHUB_OUTPUT. It
# publishes and tags nothing. A version with a tag or on npm passes, because the release of it may
# have stopped halfway. `dev release publish` finds out what is left.
#
# Environment: DRY_RUN, the input of the dispatch, and GITHUB_REF and GITHUB_OUTPUT, which GitHub
# sets.
set -euo pipefail
cd "$(dirname "$0")/.."

refuse() {
  echo "::error::$1"
  exit 1
}

case "$GITHUB_REF" in
  refs/heads/main) ;;
  refs/heads/release/*)
    # Anything but `true` counts as a real release.
    if [ "$DRY_RUN" != true ]; then
      refuse "A real release runs only from main (got $GITHUB_REF). A release/* branch allows only a dry run."
    fi
    ;;
  *) refuse "A real release runs only from main, and a dry run from main or a release/* branch (got $GITHUB_REF)." ;;
esac

# Fails if src/package.blood and src/command.blood name different versions.
version=$(node scripts/version.mjs)
semver_re='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-((0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)(\.(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*))?$'
if ! [[ "$version" =~ $semver_re ]] || [ "$version" = "0.0.0" ]; then
  refuse "Invalid version in src/package.blood: $version"
fi

sha=$(git rev-parse HEAD)
{
  echo "sha=$sha"
  echo "version=$version"
} >> "$GITHUB_OUTPUT"
