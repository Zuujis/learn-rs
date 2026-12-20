# Windows: a .zip. Nothing is signed, so Windows warns on the first run.

package() {
  local dir="$stage/$name"
  build "$(triple "${target#windows-}" windows)"
  mkdir -p "$dir"
  install -m 0755 "$BINARY" "$dir/$APP_BIN.exe"
  copy_docs "$dir"
  if command -v 7z >/dev/null; then
    (cd "$stage" && 7z a -tzip -bd "$out/$name.zip" "$name" >/dev/null)
  else
    (cd "$stage" && python3 -I -m zipfile -c "$out/$name.zip" "$name")
  fi
  echo "wrote $name.zip"
}
