#!/usr/bin/env bash
# Verifies that the built DexTube Music (dtm-rs) release files exist and are non-empty.
# Currently checks Windows artifacts only (Linux and macOS builds are temporarily paused).
set -euo pipefail

version=${1:?usage: release-files.sh <version> <dir>}
dir=${2:?usage: release-files.sh <version> <dir>}
required=(
  "-setup-$version.exe" "-setup-$version-arm64.exe"
  "-portable-$version.zip" "-portable-$version-arm64.zip"
)
failed=0
for file in "${required[@]}"; do
  if [ -s "$dir/dtm-rs$file" ]; then
    echo "ok: dtm-rs$file"
  elif [ -e "$dir/dtm-rs$file" ]; then
    echo "::error::empty: dtm-rs$file" >&2
    failed=1
  else
    echo "::error::missing: dtm-rs$file" >&2
    failed=1
  fi
done
exit $failed
