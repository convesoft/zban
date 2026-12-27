#!/usr/bin/env bash
# The checks of the job `prepare` in release.yml, before anything is built. Refuses a release that
# must not happen (ADR-NPM-DISTRIBUTION), then writes `sha`, `version`, `tag` and `dist_tag` to
# GITHUB_OUTPUT. It publishes and tags nothing.
#
# Environment: DIST_TAG and DRY_RUN, the inputs of the dispatch, and GITHUB_REF and GITHUB_OUTPUT,
# which GitHub sets.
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

if ! [[ "$DIST_TAG" =~ ^[a-z0-9][a-z0-9._-]*$ ]]; then
  refuse "Invalid npm dist-tag: $DIST_TAG"
fi

# Fails if src/package.blood and src/command.blood name different versions.
version=$(node scripts/version.mjs)
semver_re='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-((0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)(\.(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*))?$'
if ! [[ "$version" =~ $semver_re ]] || [ "$version" = "0.0.0" ]; then
  refuse "Invalid version in src/package.blood: $version"
fi
# The version has no build metadata here, so a hyphen starts its prerelease part.
if [[ "$version" == *-* ]] && [ "$DIST_TAG" = latest ]; then
  refuse "$version is a prerelease, which is never published under latest. Use next."
fi

sha=$(git rev-parse HEAD)
tag="v$version"
if git rev-parse -q --verify "refs/tags/$tag" > /dev/null; then
  refuse "Git tag $tag already exists. Bump the version with pnpm nx release version first."
fi
if npm view "@convesoft/zban@$version" version > /dev/null 2>&1; then
  refuse "@convesoft/zban@$version is already published on npm."
fi

{
  echo "sha=$sha"
  echo "version=$version"
  echo "tag=$tag"
  echo "dist_tag=$DIST_TAG"
} >> "$GITHUB_OUTPUT"
