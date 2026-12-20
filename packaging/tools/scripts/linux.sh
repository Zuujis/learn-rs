# Linux: a tar.gz, and a .deb where dpkg-deb is available.

package() {
  local arch=${target#linux-} dir="$stage/$name" deb="$stage/deb" debarch file
  build "$(triple "$arch" linux)"
  mkdir -p "$dir"
  install -m 0755 "$BINARY" "$dir/$APP_BIN"
  copy_docs "$dir"
  if [ -n "$APP_DESKTOP" ]; then
    install -m 0644 "$APP_DESKTOP" "$dir/"
    if [ -n "$APP_ICON" ]; then
      install -m 0644 "$APP_ICON" "$dir/$(basename "$APP_DESKTOP" .desktop).png"
    fi
  fi
  tar -C "$stage" -czf "$out/$name.tar.gz" "$name"
  echo "wrote $name.tar.gz"

  if ! command -v dpkg-deb >/dev/null; then
    echo "skipped the .deb: dpkg-deb is not installed here"
    return
  fi
  case "$arch" in x86_64) debarch=amd64 ;; arm64) debarch=arm64 ;; esac
  mkdir -p "$deb/DEBIAN" "$deb/usr/bin" "$deb/usr/share/doc/$APP_SLUG"
  install -m 0755 "$BINARY" "$deb/usr/bin/$APP_BIN"
  copy_docs "$deb/usr/share/doc/$APP_SLUG"
  if [ -n "$APP_DESKTOP" ]; then
    mkdir -p "$deb/usr/share/applications"
    install -m 0644 "$APP_DESKTOP" "$deb/usr/share/applications/"
    if [ -n "$APP_ICON" ]; then
      file="$deb/usr/share/icons/hicolor/512x512/apps"
      mkdir -p "$file"
      install -m 0644 "$APP_ICON" "$file/$(basename "$APP_DESKTOP" .desktop).png"
    fi
  fi
  {
    echo "Package: $APP_SLUG"
    # '~' sorts a pre-release before the release it leads to.
    echo "Version: ${APP_VERSION/-/\~}"
    echo "Architecture: $debarch"
    echo "Maintainer: $APP_MAINTAINER"
    [ -z "$APP_LINUX_DEPENDS" ] || echo "Depends: $APP_LINUX_DEPENDS"
    echo "Homepage: $APP_HOMEPAGE"
    echo "Description: $APP_SUMMARY"
  } >"$deb/DEBIAN/control"
  dpkg-deb --root-owner-group --build "$deb" "$out/$name.deb" >/dev/null
  echo "wrote $name.deb"
}
