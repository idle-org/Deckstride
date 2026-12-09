#!/usr/bin/env bash
# Print GitHub step outputs for the workspace version:
#   version=X.Y.Z
#   publish=true|false
# A tag push must be exactly v<version>; it builds and publishes the GitHub release
# (then copied to the Gitea mirror). A manual run only builds, and a manual
# release_tag only attaches the DMG to that existing release.
set -euo pipefail
cd "$(dirname "$0")/.."
version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)"
if [[ -z "$version" ]]; then
  echo "error: no [workspace.package] version in Cargo.toml" >&2
  exit 1
fi
publish=false
tag=""
if [[ -n "${INPUT_TAG:-}" ]]; then
  tag="$INPUT_TAG"
elif [[ "${GITHUB_REF_TYPE:-}" == "tag" ]]; then
  tag="${GITHUB_REF_NAME:-}"
fi
if [[ -n "$tag" ]]; then
  if [[ "$tag" != "v$version" ]]; then
    echo "error: tag $tag does not match the workspace version (expected v$version)" >&2
    exit 1
  fi
  publish=true
fi
# A manually requested release_tag only attaches the DMG; it never publishes.
if [[ -n "${INPUT_TAG:-}" ]]; then publish=false; fi
echo "version=$version"
echo "publish=$publish"
