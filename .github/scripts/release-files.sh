#!/usr/bin/env bash
# Verifies that all built DexTube Music (dtm-rs) release files exist and are non-empty.
# Fails if any required file is missing or empty; the AppImage, .rpm and Arch package
# may be missing (the release goes ahead without one whose build failed), but not empty.
#
#   bash .github/scripts/release-files.sh <version> <dir>
set -euo pipefail

version=${1:?usage: release-files.sh <version> <dir>}
dir=${2:?usage: release-files.sh <version> <dir>}
deb=${version/-nightly./+nightly.}
dotted=${version//-/.}
required=(
  "-setup-$version.exe" "-setup-$version-arm64.exe"
  "-portable-$version.zip" "-portable-$version-arm64.zip"
  "-setup-$version-macos-aarch64.dmg" "-setup-$version-macos-x86_64.dmg"
  "-portable-$version-macos-aarch64.zip" "-portable-$version-macos-x86_64.zip"
  "-$version-linux-x86_64.tar.gz" "-portable-$version-linux-x86_64.tar.gz"
  "_${deb}_amd64.deb"
)
optional=(
  "-$version-linux-x86_64.AppImage"
  "-$dotted-1.x86_64.rpm" "-$dotted-1-x86_64.pkg.tar.zst"
)
failed=0
for file in "${required[@]}" "${optional[@]}"; do
  if [ -s "$dir/dtm-rs$file" ]; then
    echo "ok: dtm-rs$file"
  elif [ -e "$dir/dtm-rs$file" ]; then
    echo "::error::empty: dtm-rs$file" >&2
    failed=1
  elif [[ " ${optional[*]} " == *" $file "* ]]; then
    echo "::warning::missing, going ahead without it: dtm-rs$file"
  else
    echo "::error::missing: dtm-rs$file" >&2
    failed=1
  fi
done
exit $failed
