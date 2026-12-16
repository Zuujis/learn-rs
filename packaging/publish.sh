#!/usr/bin/env bash
# Finishes a release on a Mac, after the release workflow has put the Linux and web downloads in the draft:
# builds both Mac downloads, adds them, writes SHA256SUMS and publishes.
#
#   GITEA_TOKEN=<a token that may write this repository> packaging/publish.sh v1.2.3
#
# The server and repository come from the `origin` remote. The checkout must be exactly the tag.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
tag=${1:?give the tag, such as v1.2.3}
: "${GITEA_TOKEN:?set GITEA_TOKEN}"
[ "$(git rev-parse HEAD)" = "$(git rev-parse "$tag^{commit}")" ] || { echo "error: check out $tag first" >&2; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "error: the checkout has changes" >&2; exit 1; }
remote=$(git remote get-url origin)
remote=${remote%.git}
case $remote in
  git@*) host=${remote#git@}; host=${host%%:*}; repo=${remote#*:} ;;
  https://*) host=${remote#https://}; repo=${host#*/}; host=${host%%/*} ;;
  *) echo "error: origin is not an ssh or https address" >&2; exit 1 ;;
esac
api=https://$host/api/v1/repos/$repo
call() { printf 'header = "Authorization: token %s"\n' "$GITEA_TOKEN" | curl -sS --fail-with-body --retry 3 -K - "$@"; }

id=$(call "$api/releases?limit=50" |
  python3 -I -c 'import json, sys; print(next((r["id"] for r in json.load(sys.stdin) if r["tag_name"] == sys.argv[1] and r["draft"]), ""))' "$tag")
[ -n "$id" ] || { echo "error: no draft release for $tag" >&2; exit 1; }
assets() {
  call "$api/releases/$id/assets" |
    python3 -I -c 'import json, sys
for a in json.load(sys.stdin): print(a["id"], a["name"], a["uuid"])'
}
for platform in linux-x86_64 linux-arm64 web; do
  assets | awk -v name="zuujis-learn-$tag-$platform.tar.gz" '$2 == name {found = 1} END {exit !found}' ||
    { echo "error: the draft has no $platform download yet" >&2; exit 1; }
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="$work/target"
for arch in arm64:aarch64 x86_64:x86_64; do
  target=${arch#*:}-apple-darwin
  name=zuujis-learn-$tag-macos-${arch%:*}.zip
  rustup target add "$target"
  LEARN_TARGET=$target LEARN_MAC_OUT="$work/$target-app" packaging/macos/bundle.sh
  ditto -c -k --keepParent "$work/$target-app/Zuujis Learn.app" "$work/$name"
  for old in $(assets | awk -v name="$name" '$2 == name {print $1}'); do
    call -X DELETE "$api/releases/$id/assets/$old"
  done
  call -X POST "$api/releases/$id/assets?name=$name" -F "attachment=@$work/$name" -o /dev/null
  echo "uploaded $name"
done

mkdir "$work/files"
while read -r asset name uuid; do
  if [ "$name" = SHA256SUMS ]; then
    call -X DELETE "$api/releases/$id/assets/$asset"
  else
    call -L -o "$work/files/$name" "https://$host/attachments/$uuid"
  fi
done <<<"$(assets)"
(cd "$work/files" && shasum -a 256 -- * >"$work/SHA256SUMS")
call -X POST "$api/releases/$id/assets?name=SHA256SUMS" -F "attachment=@$work/SHA256SUMS" -o /dev/null
call -X PATCH -H 'Content-Type: application/json' "$api/releases/$id" -d '{"draft":false}' -o /dev/null
echo "release $tag is published"
