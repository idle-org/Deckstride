#!/usr/bin/env bash
# Print GitHub step outputs for the workspace version:
#   version=X.Y.Z
#   publish=true|false
# A build for a tag fails unless the tag is v<version> (build only) or
# v<version>.github.rc (build and publish a full GitHub release).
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
  if [[ "$tag" == "v$version.github.rc" ]]; then
    publish=true
  elif [[ "$tag" != "v$version" ]]; then
    echo "error: tag $tag matches neither v$version nor v$version.github.rc" >&2
    exit 1
  fi
fi
# A manually requested release_tag only attaches the DMG; it never publishes.
if [[ -n "${INPUT_TAG:-}" ]]; then publish=false; fi
echo "version=$version"
echo "publish=$publish"
