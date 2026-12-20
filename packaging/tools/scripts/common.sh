# Shared by the packaging scripts: reads the app's description and builds its binary.

die() {
  echo "error: $*" >&2
  exit 1
}

# Reads packaging/app.conf, a shell file the app owns, and fills in the version.
load_app() {
  local conf=${APP_CONF:-packaging/app.conf} key
  [ -f "$conf" ] || die "no $conf here: run this from the app's folder"
  APP_DOCS=()
  APP_LINUX_DEPENDS=
  APP_VERSION_FILE=Cargo.toml
  APP_PLIST=
  APP_DESKTOP=
  APP_ICON=
  # shellcheck disable=SC1090
  . "./$conf"
  for key in APP_NAME APP_SLUG APP_BIN APP_PACKAGE APP_SUMMARY APP_HOMEPAGE APP_MAINTAINER; do
    [ -n "${!key:-}" ] || die "$conf does not set $key"
  done
  [[ $APP_SLUG =~ ^[a-z0-9][a-z0-9.+-]+$ ]] || die "APP_SLUG may hold only a-z, 0-9, '.', '+' and '-'"
  if [ -z "${APP_VERSION:-}" ]; then
    APP_VERSION=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$APP_VERSION_FILE" | head -1)
  fi
  [[ $APP_VERSION =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || die "not a version: '$APP_VERSION'"
  # Cargo needs a hyphen before a letter (0.0.1-a); people see 0.0.1a.
  APP_SHOWN_VERSION=${APP_VERSION/-/}
}

# triple ARCH OS
triple() {
  local arch=$1
  [ "$arch" = arm64 ] && arch=aarch64
  case "$2" in
    linux) echo "$arch-unknown-linux-gnu" ;;
    macos) echo "$arch-apple-darwin" ;;
    windows) echo "$arch-pc-windows-msvc" ;;
  esac
}

# build TRIPLE: sets BINARY to the app's release build for that Rust target.
build() {
  local exe=$APP_BIN
  case "$1" in *windows*) exe=$APP_BIN.exe ;; esac
  if [ -n "${APP_PREBUILT:-}" ]; then
    BINARY="$APP_PREBUILT/$1/$exe"
  else
    rustup target add "$1" >/dev/null
    cargo build --locked --release --target "$1" -p "$APP_PACKAGE" --bin "$APP_BIN"
    BINARY="${CARGO_TARGET_DIR:-target}/$1/release/$exe"
  fi
  [ -f "$BINARY" ] || die "no binary at $BINARY"
}

# copy_docs FOLDER
copy_docs() {
  local file
  for file in ${APP_DOCS[@]+"${APP_DOCS[@]}"}; do
    install -m 0644 "$file" "$1/"
  done
}
