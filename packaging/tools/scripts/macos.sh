# macOS: an .app in a .zip and in a .dmg. No paid Apple account is needed.
#
# The app is signed with, in this order:
#   1. $CODESIGN_ID ("-" for ad-hoc), or the name in .git/info/signing-identity
#   2. your own Apple Development certificate, when you have exactly one (free with any Apple ID, through Xcode)
#   3. otherwise an ad-hoc signature
# Downloads are not notarised: macOS asks the person to allow the app the first time.

sign_identity() {
  local identity=${CODESIGN_ID:-} found
  if [ -z "$identity" ] && [ -f .git/info/signing-identity ]; then
    identity=$(head -1 .git/info/signing-identity)
  fi
  if [ -z "$identity" ]; then
    # Never guess between several certificates.
    found=$(security find-identity -v -p codesigning 2>/dev/null |
      sed -n 's/.*"\(Apple Development: .*\)"/\1/p' | sort -u)
    if [ "$(printf '%s' "$found" | grep -c .)" = 1 ]; then
      identity=$found
    fi
  fi
  echo "${identity:--}"
}

package() {
  local arch=${target#macos-} app="$stage/image/$APP_NAME.app" binaries=() one icons size identity
  [ -n "$APP_PLIST" ] || die "packaging/app.conf does not set APP_PLIST"
  [ -n "$APP_ICON" ] || die "packaging/app.conf does not set APP_ICON"
  [ "$arch" = universal ] && arch="arm64 x86_64"
  for one in $arch; do
    build "$(triple "$one" macos)"
    binaries+=("$BINARY")
  done

  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
  if [ "${#binaries[@]}" = 1 ]; then
    cp "${binaries[0]}" "$app/Contents/MacOS/$APP_BIN"
  else
    lipo -create -output "$app/Contents/MacOS/$APP_BIN" "${binaries[@]}"
  fi
  chmod 0755 "$app/Contents/MacOS/$APP_BIN"
  # The build number stays digits and dots.
  sed -e "s/@VERSION@/$APP_SHOWN_VERSION/g" -e "s/@BUILD@/${APP_VERSION%%-*}/g" "$APP_PLIST" >"$app/Contents/Info.plist"
  copy_docs "$app/Contents/Resources"

  icons="$stage/$APP_BIN.iconset"
  mkdir -p "$icons"
  for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$APP_ICON" --out "$icons/icon_${size}x${size}.png" >/dev/null
    [ "$size" = 512 ] ||
      sips -z $((size * 2)) $((size * 2)) "$APP_ICON" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
  done
  iconutil -c icns "$icons" -o "$app/Contents/Resources/$APP_BIN.icns"

  identity=$(sign_identity)
  codesign --force --sign "$identity" "$app"
  codesign --verify --strict "$app"

  ditto -c -k --keepParent "$app" "$out/$name.zip"
  ln -s /Applications "$stage/image/Applications"
  hdiutil create -quiet -fs HFS+ -volname "$APP_NAME" -srcfolder "$stage/image" -ov -format UDZO "$out/$name.dmg"
  if [ "$identity" = - ]; then
    echo "wrote $name.zip and $name.dmg, ad-hoc signed"
  else
    echo "wrote $name.zip and $name.dmg, signed with your certificate"
  fi
}
