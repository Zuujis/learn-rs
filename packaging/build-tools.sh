#!/usr/bin/env bash
# Runs one of the shared packaging scripts (zuujis-open/zuujis-build) at the commit pinned here.
#
#   packaging/build-tools.sh package.sh macos-arm64 dist
#   packaging/build-tools.sh release.sh upload v1.2.3 FILE...
#
# ZUUJIS_BUILD_DIR uses a local copy of the scripts instead, to try a change to them.
set -euo pipefail
commit=db4f310f4bfcacecf8d756bbbf7535d159a00e13
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
script=${1:?name a script, such as package.sh}
shift
dir=${ZUUJIS_BUILD_DIR:-}
if [ -z "$dir" ]; then
  dir=${CARGO_TARGET_DIR:-$root/target}/zuujis-build/$commit
  if [ ! -f "$dir/scripts/$script" ]; then
    git init -q "$dir"
    git -C "$dir" fetch -q --depth 1 https://gitea.zuujis.com/zuujis-open/zuujis-build.git "$commit"
    git -C "$dir" checkout -q --detach FETCH_HEAD
  fi
fi
cd "$root"
exec bash "$dir/scripts/$script" "$@"
