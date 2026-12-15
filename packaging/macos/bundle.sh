#!/usr/bin/env bash
# Builds "Zuujis Learn.app" for this Mac into dist/macos.
#
# No paid Apple account is needed. The app is signed with, in this order:
#   1. $CODESIGN_ID, or the name in .git/info/signing-identity
#   2. your own Apple Development certificate, when you have exactly one (free with any Apple ID, through Xcode)
#   3. otherwise an ad-hoc signature
# A build downloaded from someone else is not notarised: macOS asks you to allow it the first time
# (System Settings > Privacy & Security > Open Anyway).
#
# LEARN_TARGET picks a Rust target (aarch64-apple-darwin or x86_64-apple-darwin); the default is this Mac's.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
OUT="${LEARN_MAC_OUT:-$ROOT/dist/macos}"
APP="$OUT/Zuujis Learn.app"
VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
[ -n "$VERSION" ] || { echo "error: no version in Cargo.toml" >&2; exit 1; }

if [ -n "${LEARN_TARGET:-}" ]; then
  (cd "$ROOT" && cargo build --locked --release --target "$LEARN_TARGET" -p learn)
  BINARY="$TARGET/$LEARN_TARGET/release/learn"
else
  (cd "$ROOT" && cargo build --locked --release -p learn)
  BINARY="$TARGET/release/learn"
fi

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BINARY" "$APP/Contents/MacOS/learn"
# Cargo writes 0.0.1-a; people see 0.0.1a, and the build number stays digits and dots.
sed -e "s/@VERSION@/${VERSION/-/}/g" -e "s/@BUILD@/${VERSION%%-*}/g" "$ROOT/packaging/macos/Info.plist" >"$APP/Contents/Info.plist"
cp "$ROOT/LICENSE" "$ROOT/CREDITS.md" "$APP/Contents/Resources/"

ICONS="$(mktemp -d)/learn.iconset"
mkdir -p "$ICONS"
for size in 16 32 128 256; do
  sips -z "$size" "$size" "$ROOT/web/icon-512.png" --out "$ICONS/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" "$ROOT/web/icon-512.png" --out "$ICONS/icon_${size}x${size}@2x.png" >/dev/null
done
cp "$ROOT/web/icon-512.png" "$ICONS/icon_512x512.png"
iconutil -c icns "$ICONS" -o "$APP/Contents/Resources/learn.icns"
rm -rf "$(dirname "$ICONS")"

IDENTITY="${CODESIGN_ID:-}"
RECORD="$ROOT/.git/info/signing-identity"
if [ -z "$IDENTITY" ] && [ -f "$RECORD" ]; then
  IDENTITY="$(head -1 "$RECORD")"
fi
if [ -z "$IDENTITY" ]; then
  # Never guess between several certificates.
  FOUND="$(security find-identity -v -p codesigning 2>/dev/null | sed -n 's/.*"\(Apple Development: .*\)"/\1/p' | sort -u)"
  if [ "$(printf '%s' "$FOUND" | grep -c .)" = 1 ]; then
    IDENTITY="$FOUND"
  fi
fi
codesign --force --sign "${IDENTITY:--}" "$APP"
codesign --verify --strict "$APP"

if [ -n "$IDENTITY" ]; then
  echo "built $APP (${VERSION/-/}), signed with your certificate"
else
  echo "built $APP (${VERSION/-/}), ad-hoc signed"
fi
