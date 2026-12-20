#!/usr/bin/env bash
# Puts files on a Gitea release. A release stays a draft until it is published.
#
#   release.sh upload TAG FILE...            make the draft if needed and add the files
#   release.sh publish TAG [REQUIRED...]     check the required file names, add SHA256SUMS and publish
#
# GITEA_TOKEN  a token that may write the repository
# GITEA_REPO   https://host/owner/name; by default the CI job's repository, or else the `origin` remote
set -euo pipefail

die() {
  echo "error: $*" >&2
  exit 1
}

command=${1:-}
tag=${2:-}
[ "$command" = upload ] || [ "$command" = publish ] || die "usage: release.sh upload|publish TAG ..."
[[ $tag =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]] || die "not a tag name: '$tag'"
shift 2
: "${GITEA_TOKEN:?set GITEA_TOKEN}"
[[ $GITEA_TOKEN =~ ^[A-Za-z0-9._-]+$ ]] || die "GITEA_TOKEN holds characters a token cannot"

repo_url=${GITEA_REPO:-}
if [ -z "$repo_url" ] && [ -n "${GITHUB_SERVER_URL:-}" ]; then
  repo_url=${GITHUB_SERVER_URL%/}/$GITHUB_REPOSITORY
fi
if [ -z "$repo_url" ]; then
  repo_url=$(git remote get-url origin)
  case $repo_url in
    git@*) repo_url=${repo_url#git@} && repo_url=https://${repo_url/://} ;;
  esac
fi
repo_url=${repo_url%.git}
# The token goes only over TLS (or to this computer, for the tests).
[[ $repo_url =~ ^(https://[A-Za-z0-9.-]+(:[0-9]+)?|http://127\.0\.0\.1:[0-9]+)/([A-Za-z0-9._-]+)/([A-Za-z0-9._-]+)$ ]] ||
  die "not an https repository address: $repo_url"
server=${BASH_REMATCH[1]}
api=$server/api/v1/repos/${BASH_REMATCH[3]}/${BASH_REMATCH[4]}

# The token is passed on standard input, so it never shows in the process list.
call() {
  printf 'header = "Authorization: token %s"\n' "$GITEA_TOKEN" | curl -sS --fail-with-body --retry 3 -K - "$@"
}

# The id of this tag's release, if its draft flag is $1.
release_id() {
  call "$api/releases?limit=50" |
    python3 -I -c 'import json, sys
draft = sys.argv[2] == "draft"
print(next((r["id"] for r in json.load(sys.stdin) if r["tag_name"] == sys.argv[1] and r["draft"] == draft), ""))' "$tag" "$1"
}

# One "id name uuid" line for each file on the release.
assets() {
  call "$api/releases/$id/assets" |
    python3 -I -c 'import json, re, sys
for a in json.load(sys.stdin):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._+-]*", a["name"]) or not re.fullmatch(r"[A-Za-z0-9-]+", a["uuid"]):
        sys.exit("error: a file on the release has an unsafe name: %r" % a["name"])
    print(a["id"], a["name"], a["uuid"])'
}

# add FILE NAME: replaces a file of the same name.
add() {
  local old list
  list=$(assets)
  for old in $(awk -v name="$2" '$2 == name {print $1}' <<<"$list"); do
    call -X DELETE "$api/releases/$id/assets/$old"
  done
  call -X POST "$api/releases/$id/assets?name=$2" -F "attachment=@\"$1\"" -o /dev/null
  echo "uploaded $2"
}

id=$(release_id draft)

if [ "$command" = upload ]; then
  [ $# -gt 0 ] || die "no files to upload"
  for file in "$@"; do
    [ -f "$file" ] || die "no file $file"
    [[ $(basename "$file") =~ ^[A-Za-z0-9][A-Za-z0-9._+-]*$ ]] || die "not a safe file name: $file"
    case $file in *[\"\\]*) die "not a safe path: $file" ;; esac
  done
  if [ -z "$id" ]; then
    [ -z "$(release_id published)" ] || die "$tag is already published: its files are not changed"
    # Another platform's job may make the draft first.
    call -X POST -H 'Content-Type: application/json' "$api/releases" -o /dev/null \
      -d "{\"tag_name\":\"$tag\",\"name\":\"$tag\",\"draft\":true}" || true
    id=$(release_id draft)
  fi
  [ -n "$id" ] || die "could not make the release $tag"
  for file in "$@"; do
    add "$file" "$(basename "$file")"
  done
  exit
fi

[ -n "$id" ] || die "no draft release for $tag"
list=$(assets)
for required in "$@"; do
  awk -v name="$required" '$2 == name {found = 1} END {exit !found}' <<<"$list" ||
    die "the draft has no $required yet"
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/files"
count=0
while read -r _ name uuid; do
  [ -n "$name" ] && [ "$name" != SHA256SUMS ] || continue
  call -L -o "$work/files/$name" "$server/attachments/$uuid"
  count=$((count + 1))
done <<<"$list"
[ "$count" -gt 0 ] || die "the draft has no files"
if command -v sha256sum >/dev/null; then sum=(sha256sum); else sum=(shasum -a 256); fi
(cd "$work/files" && "${sum[@]}" -- * >"$work/SHA256SUMS")
add "$work/SHA256SUMS" SHA256SUMS
call -X PATCH -H 'Content-Type: application/json' "$api/releases/$id" -d '{"draft":false}' -o /dev/null
echo "release $tag is published"
