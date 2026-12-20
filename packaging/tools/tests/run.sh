#!/usr/bin/env bash
# Packages a made-up app from a stand-in binary and releases it to a fake Gitea on this computer.
set -euo pipefail
# A build machine may hide new files from other users; packages must not inherit that.
umask 027
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
work=$(mktemp -d)
server_pid=
stop() {
  if [ -n "$server_pid" ]; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
  rm -rf "$work"
}
trap stop EXIT
fail() {
  echo "FAIL: $*" >&2
  exit 1
}

mkdir -p "$work/app/packaging" "$work/built"
cd "$work/app"
printf '[package]\nname = "demo"\nversion = "0.0.1-a"\n' >Cargo.toml
echo licence >LICENSE
chmod 0600 LICENSE
cat >packaging/app.conf <<'CONF'
APP_NAME="Demo App"
APP_SLUG=zuujis-demo
APP_BIN=demo
APP_PACKAGE=demo
APP_SUMMARY="A made-up app"
APP_HOMEPAGE=https://example.org
APP_MAINTAINER="Demo <demo@example.org>"
APP_DOCS=(LICENSE)
APP_DESKTOP=packaging/demo.desktop
APP_ICON=packaging/icon.png
APP_PLIST=packaging/Info.plist
CONF
printf '[Desktop Entry]\nType=Application\nName=Demo App\nExec=demo\n' >packaging/demo.desktop
# A 1x1 PNG.
python3 -I -c 'import base64, sys; sys.stdout.buffer.write(base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAX+XDSgAAAABJRU5ErkJggg=="))' >packaging/icon.png
cat >packaging/Info.plist <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>demo</string>
<key>CFBundleIdentifier</key><string>org.example.demo</string>
<key>CFBundleShortVersionString</key><string>@VERSION@</string>
<key>CFBundleVersion</key><string>@BUILD@</string>
</dict></plist>
PLIST
for t in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
  mkdir -p "$work/built/$t"
  printf '#!/bin/sh\n' >"$work/built/$t/demo"
  cp "$work/built/$t/demo" "$work/built/$t/demo.exe"
done

export APP_PREBUILT="$work/built" COPYFILE_DISABLE=1
out="$work/out"
"$repo/scripts/package.sh" linux-x86_64 "$out"
tar -tzf "$out/zuujis-demo-v0.0.1a-linux-x86_64.tar.gz" | grep -qx 'zuujis-demo-v0.0.1a-linux-x86_64/demo' ||
  fail "the tar.gz has no binary"
python3 -I - "$out/zuujis-demo-v0.0.1a-linux-x86_64.tar.gz" <<'PY' || fail "the tar.gz has unreadable files"
import sys, tarfile
for item in tarfile.open(sys.argv[1]):
    assert item.mode & 0o755 in (0o755, 0o644), (item.name, oct(item.mode))
PY
if command -v dpkg-deb >/dev/null; then
  [ "$(dpkg-deb -f "$out/zuujis-demo-v0.0.1a-linux-x86_64.deb" Version)" = '0.0.1~a' ] || fail "deb version"
  dpkg-deb -c "$out/zuujis-demo-v0.0.1a-linux-x86_64.deb" | awk '$1 !~ /^.r..r..r/ { exit 1 }' ||
    fail "the deb has unreadable files"
fi
"$repo/scripts/package.sh" windows-x86_64 "$out"
[ -s "$out/zuujis-demo-v0.0.1a-windows-x86_64.zip" ] || fail "no Windows zip"

if [ "$(uname)" = Darwin ]; then
  for t in aarch64-apple-darwin x86_64-apple-darwin; do
    mkdir -p "$work/built/$t"
    lipo /usr/bin/true -thin "$([ "${t%%-*}" = x86_64 ] && echo x86_64 || echo arm64e)" -output "$work/built/$t/demo"
  done
  # Ad-hoc: the tests never look at the Keychain.
  CODESIGN_ID=- "$repo/scripts/package.sh" macos-universal "$out"
  ditto -x -k "$out/zuujis-demo-v0.0.1a-macos-universal.zip" "$work/unzipped"
  codesign --verify --strict "$work/unzipped/Demo App.app" || fail "signature"
  grep -q '<string>0.0.1a</string>' "$work/unzipped/Demo App.app/Contents/Info.plist" || fail "plist version"
  [ -s "$out/zuujis-demo-v0.0.1a-macos-universal.dmg" ] || fail "no dmg"
fi

if "$repo/scripts/package.sh" amiga "$out" 2>/dev/null; then fail "an unknown target was accepted"; fi
if APP_VERSION='1.0.0; true' "$repo/scripts/package.sh" linux-x86_64 "$out" 2>/dev/null; then
  fail "a bad version was accepted"
fi

python3 -I "$repo/tests/fake_gitea.py" "$work/port" &
server_pid=$!
for _ in $(seq 50); do [ -s "$work/port" ] && break || sleep 0.1; done
export GITEA_TOKEN=test-token GITEA_REPO="http://127.0.0.1:$(cat "$work/port")/o/r"
release="$repo/scripts/release.sh"
tar_file="$out/zuujis-demo-v0.0.1a-linux-x86_64.tar.gz"
"$release" upload v0.0.1a "$tar_file"
# A second upload replaces the file.
"$release" upload v0.0.1a "$tar_file" "$out/zuujis-demo-v0.0.1a-windows-x86_64.zip"
if "$release" publish v0.0.1a missing.zip 2>/dev/null; then fail "published without a required file"; fi
"$release" publish v0.0.1a zuujis-demo-v0.0.1a-linux-x86_64.tar.gz
if "$release" upload v0.0.1a "$tar_file" 2>/dev/null; then fail "changed a published release"; fi
python3 -I - "$GITEA_REPO" <<'PY' || fail "the release is wrong"
import json, sys, urllib.request
server, _, _ = sys.argv[1].partition("/o/r")
def get(path):
    request = urllib.request.Request(server + path, headers={"Authorization": "token test-token"})
    return urllib.request.urlopen(request).read()
(release,) = json.loads(get("/api/v1/repos/o/r/releases"))
names = sorted(a["name"] for a in release["assets"])
assert not release["draft"], "still a draft"
assert len(names) == 3 and names[0] == "SHA256SUMS", names
sums = get("/attachments/" + next(a["uuid"] for a in release["assets"] if a["name"] == "SHA256SUMS")).decode()
assert all(name in sums for name in names[1:]), sums
PY
if GITEA_REPO=http://example.org/o/r "$release" upload v1 "$tar_file" 2>/dev/null; then
  fail "a token would have gone over plain http"
fi
echo "all packaging tests passed"
