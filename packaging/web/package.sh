#!/usr/bin/env bash
# Builds the web version into dist/web: a folder any static web server can serve.
#
# The app's WebAssembly is gzipped and cut into parts (app/), fetched all at once and joined by a small loader
# (apps/learn-web-boot). The browser still compiles the app while it downloads.
#
# Needs: the wasm32-unknown-unknown target and the wasm-bindgen command, the same version as Cargo.lock's
# (cargo install wasm-bindgen-cli --locked --version 0.2.129). wasm-opt is used when it is there.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
HERE="$ROOT/packaging/web"
OUT="${LEARN_WEB_OUT:-$ROOT/dist/web}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
BUILT="$TARGET/wasm32-unknown-unknown/wasm-release"
PART_BYTES="${LEARN_WEB_PART_BYTES:-524288}"

command -v wasm-bindgen >/dev/null || { echo "error: wasm-bindgen not found" >&2; exit 1; }
(cd "$ROOT" && cargo build --locked --profile wasm-release --target wasm32-unknown-unknown -p learn-web -p learn-web-boot)

rm -rf "$OUT"
mkdir -p "$OUT/app"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" --out-name boot "$BUILT/learn-web-boot.wasm"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/app" --out-name learn-web "$BUILT/learn-web.wasm"

WASM="$OUT/app/learn-web_bg.wasm"
if command -v wasm-opt >/dev/null; then
  wasm-opt -Oz "$WASM" -o "$WASM.small"
  mv "$WASM.small" "$WASM"
else
  echo "wasm-opt not found: the app is not shrunk further"
fi

if command -v sha256sum >/dev/null; then
  hash="$(sha256sum "$WASM" | cut -c1-12)"
else
  hash="$(shasum -a 256 "$WASM" | cut -c1-12)"
fi
STEM="learn-web-$hash"
gzip -9 -n -c "$WASM" | (cd "$OUT/app" && split -b "$PART_BYTES" - "$STEM.part-")
{
  echo "learn-parts 1"
  for part in "$OUT/app/$STEM".part-*; do basename "$part"; done
} >"$OUT/app/parts.txt"
whole=$(wc -c <"$WASM" | tr -d ' ')
packed=$(cat "$OUT/app/$STEM".part-* | wc -c | tr -d ' ')
count=$(($(wc -l <"$OUT/app/parts.txt") - 1))
rm "$WASM"

cp "$HERE/index.html" "$HERE/style.css" "$HERE/start.js" "$HERE/manifest.webmanifest" "$HERE/_headers" "$OUT/"
cp "$ROOT/web/icon.svg" "$ROOT/web/apple-touch-icon.png" "$ROOT/web/icon-192.png" "$ROOT/web/icon-512.png" "$OUT/"
mkdir -p "$OUT/sounds"
cp "$ROOT/web/sounds/piano.ogg" "$OUT/sounds/"
cp "$ROOT/LICENSE" "$ROOT/CREDITS.md" "$OUT/"
# Browsers may keep a script or style for days (some CDNs tell them to), and an old script cannot start a new app. So
# every build gives the files the page loads an address of their own. The page itself must not be cached that long.
if command -v sha256sum >/dev/null; then sum="sha256sum"; else sum="shasum -a 256"; fi
build="$(cd "$OUT" && cat app/learn-web.js app/parts.txt boot.js boot_bg.wasm start.js style.css | $sum | cut -c1-12)"

# Rewrites one address in one file, and stops the build if it is not there to rewrite.
address() {
  grep -qF -- "$2" "$OUT/$1" || { echo "error: $2 not found in $1" >&2; exit 1; }
  sed "s|$2|$3|" "$OUT/$1" >"$OUT/$1.new"
  mv "$OUT/$1.new" "$OUT/$1"
}
address index.html './style.css' "./style.css?v=$build"
address index.html './start.js' "./start.js?v=$build"
address start.js './boot.js' "./boot.js?v=$build"
address start.js 'init();' "init({ module_or_path: './boot_bg.wasm?v=$build' });"
address boot.js './app/learn-web.js' "./app/learn-web.js?v=$build"

echo "web: app $whole bytes, sent as $packed bytes of gzip in $count part(s) -> $OUT"
