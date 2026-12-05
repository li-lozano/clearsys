#!/usr/bin/env bash
# Build a portable AppImage for ClearSys.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT"

NAME="clearsys"
VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n1)"
HOST_ARCH="$(uname -m)"
DIST="$ROOT/dist"
WORK="$DIST/.appimage-work"
APPDIR="$WORK/ClearSys.AppDir"
TOOL="$DIST/appimagetool"
OUTPUT="$DIST/ClearSys-${VERSION}-${HOST_ARCH}.AppImage"
APPIMAGE_URL="https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"

if [ -z "$VERSION" ]; then
    echo "error: could not read version from Cargo.toml" >&2
    exit 1
fi

echo "Building $NAME $VERSION for $HOST_ARCH"
cargo build --release --locked

mkdir -p "$DIST"

if [ ! -x "$TOOL" ]; then
    echo "Downloading appimagetool..."
    curl -fL -o "$TOOL" "$APPIMAGE_URL"
    chmod +x "$TOOL"
fi

case "$HOST_ARCH" in
    x86_64) APPARCH="x86_64" ;;
    aarch64 | arm64) APPARCH="aarch64" ;;
    *) APPARCH="$HOST_ARCH" ;;
esac

rm -rf "$APPDIR"
install -d "$APPDIR/usr/bin" \
    "$APPDIR/usr/share/applications" \
    "$APPDIR/usr/share/icons/hicolor/scalable/apps"

install -m755 "target/release/$NAME" "$APPDIR/usr/bin/$NAME"
install -m644 "packaging/$NAME.desktop" "$APPDIR/$NAME.desktop"
install -m644 "packaging/$NAME.desktop" "$APPDIR/usr/share/applications/$NAME.desktop"
install -m644 "packaging/$NAME.svg" "$APPDIR/$NAME.svg"
install -m644 "packaging/$NAME.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/$NAME.svg"
install -m755 "packaging/AppRun" "$APPDIR/AppRun"
ln -sf "$NAME.svg" "$APPDIR/.DirIcon"

rm -f "$OUTPUT"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$APPARCH" "$TOOL" --no-appstream "$APPDIR" "$OUTPUT"

echo "Built $OUTPUT"
