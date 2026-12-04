#!/usr/bin/env bash
# Print `version=X.Y.Z` (GitHub step output) for the workspace. When the build runs
# for a version tag, fail unless the tag is exactly v<workspace version>.
set -euo pipefail
cd "$(dirname "$0")/.."
version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)"
if [[ -z "$version" ]]; then
  echo "error: no [workspace.package] version in Cargo.toml" >&2
  exit 1
fi
tag="${GITHUB_REF_NAME:-}"
if [[ -n "${INPUT_TAG:-}" ]]; then tag="$INPUT_TAG"; fi
if [[ "${GITHUB_REF_TYPE:-}" == "tag" || -n "${INPUT_TAG:-}" ]] && [[ "$tag" != "v$version" ]]; then
  echo "error: tag $tag does not match workspace version v$version" >&2
  exit 1
fi
echo "version=$version"
