#!/usr/bin/env bash
# Builds one target of an app and packages it. Run it from the app's folder, which describes itself in
# packaging/app.conf (see README.md).
#
#   package.sh TARGET OUT
#
# TARGET: linux-x86_64 linux-arm64 macos-arm64 macos-x86_64 macos-universal windows-x86_64 windows-arm64
#
# APP_CONF     another description file
# APP_PREBUILT a folder of already built binaries, one per Rust target (<dir>/<triple>/<bin>): nothing is compiled
set -euo pipefail
# Packaged folders and files must be readable by everyone, whatever this computer's default is.
umask 022
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=common.sh
. "$here/common.sh"

target=${1:?give a target, such as linux-x86_64}
out=${2:?give the folder to write to}
load_app

case "$target" in
  linux-x86_64 | linux-arm64) platform=linux ;;
  macos-arm64 | macos-x86_64 | macos-universal) platform=macos ;;
  windows-x86_64 | windows-arm64) platform=windows ;;
  *) die "unknown target: $target" ;;
esac

mkdir -p "$out"
out=$(cd "$out" && pwd)
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
name="$APP_SLUG-v$APP_SHOWN_VERSION-$target"

# shellcheck disable=SC1090
. "$here/$platform.sh"
package
