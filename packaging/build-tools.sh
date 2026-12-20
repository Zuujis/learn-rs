#!/usr/bin/env bash
# Runs one of the packaging scripts in packaging/tools/scripts.
#
#   packaging/build-tools.sh package.sh linux-x86_64 dist
#   packaging/build-tools.sh package.sh macos-arm64 dist      (on a Mac only)
#   packaging/build-tools.sh release.sh upload v1.2.3 FILE...
#
# Tests for the scripts: bash packaging/tools/tests/run.sh
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
script=${1:?name a script, such as package.sh}
shift
cd "$root"
exec bash "$root/packaging/tools/scripts/$script" "$@"
