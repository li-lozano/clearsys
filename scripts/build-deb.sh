#!/usr/bin/env bash
# Build a Debian package (.deb) for ClearSys.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$ROOT"

NAME="clearsys"
VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n1)"
ARCH="$(dpkg --print-architecture)"
DIST="$ROOT/dist"
WORK="$DIST/.deb-work"
PKG="$WORK/${NAME}_${VERSION}_${ARCH}"
OUTPUT="$DIST/${NAME}_${VERSION}_${ARCH}.deb"

if [ -z "$VERSION" ]; then
    echo "error: could not read version from Cargo.toml" >&2
    exit 1
fi

echo "Building $NAME $VERSION for $ARCH"
cargo build --release --locked

rm -rf "$PKG"
install -d "$PKG/DEBIAN" \
    "$PKG/usr/bin" \
    "$PKG/usr/share/applications" \
    "$PKG/usr/share/icons/hicolor/scalable/apps" \
    "$PKG/usr/share/doc/$NAME"

install -m755 "target/release/$NAME" "$PKG/usr/bin/$NAME"
install -m644 "packaging/$NAME.desktop" "$PKG/usr/share/applications/$NAME.desktop"
install -m644 "packaging/$NAME.svg" "$PKG/usr/share/icons/hicolor/scalable/apps/$NAME.svg"
install -m644 "README.md" "$PKG/usr/share/doc/$NAME/README.md"
install -m644 "LICENSE" "$PKG/usr/share/doc/$NAME/copyright"

INSTALLED_SIZE="$(du -sk "$PKG" | cut -f1)"

cat > "$PKG/DEBIAN/control" <<EOF
Package: $NAME
Version: $VERSION
Architecture: $ARCH
Maintainer: llozano <llozano@users.noreply.github.com>
Installed-Size: $INSTALLED_SIZE
Depends: libc6 (>= 2.39), libgcc-s1, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libxcursor1, libxi6, libxrandr2, libegl1, libgl1
Recommends: libwayland-client0, libwayland-cursor0, libwayland-egl1, pkexec | sudo
Suggests: snapd, flatpak
Section: utils
Priority: optional
Homepage: https://github.com/llozano/clearsys
Description: Safe cleaner and app uninstaller for elementary OS and Ubuntu
 ClearSys cleans temporary files and caches and uninstalls applications
 managed by APT, Snap and Flatpak. It ships a command line interface and a
 native graphical interface, and uses safe defaults: dry runs, explicit
 confirmation and no shell execution.
EOF

cat > "$PKG/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF

cat > "$PKG/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
exit 0
EOF

chmod 755 "$PKG/DEBIAN/postinst" "$PKG/DEBIAN/postrm"

mkdir -p "$DIST"
rm -f "$OUTPUT"
dpkg-deb --build --root-owner-group "$PKG" "$OUTPUT"

echo "Built $OUTPUT"
