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
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="$work/target"
for arch in arm64 x86_64; do
  packaging/build-tools.sh package.sh "macos-$arch" "$work/out"
done
packaging/build-tools.sh release.sh upload "$tag" "$work"/out/*
# Publishing stops here if the release workflow has not added the Linux and web downloads.
packaging/build-tools.sh release.sh publish "$tag" \
  "zuujis-learn-$tag-linux-x86_64.tar.gz" \
  "zuujis-learn-$tag-linux-arm64.tar.gz" \
  "zuujis-learn-$tag-web.tar.gz"
