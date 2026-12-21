#!/usr/bin/env bash
# Build a .deb package for Julep.
# Usage: packaging/build-deb.sh
set -eu

cd "$(dirname "$0")/.."
ROOT=$(pwd)
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
ARCH=$(dpkg --print-architecture)
PKG=julep
STAGE=$ROOT/build/deb/${PKG}_${VERSION}_${ARCH}
OUT=$ROOT/build/deb/${PKG}_${VERSION}_${ARCH}.deb

echo "==> release build"
cargo build --release

echo "==> staging $STAGE"
rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/polkit-1/actions" "$STAGE/usr/share/doc/$PKG" \
         "$STAGE/usr/share/icons/hicolor"

install -m 0755 target/release/julep "$STAGE/usr/bin/julep"
install -m 0644 data/org.julep.Toolbox.desktop "$STAGE/usr/share/applications/"
install -m 0644 data/polkit/org.julep.Toolbox.policy "$STAGE/usr/share/polkit-1/actions/"

shopt -s nullglob
for f in data/icons/hicolor/*/apps/julep.*; do
    rel=${f#data/icons/}
    mkdir -p "$STAGE/usr/share/icons/$(dirname "$rel")"
    install -m 0644 "$f" "$STAGE/usr/share/icons/$rel"
done

gzip -9 -c CHANGELOG.md > "$STAGE/usr/share/doc/$PKG/changelog.gz"

SIZE=$(du -sk "$STAGE" | cut -f1)
cat > "$STAGE/DEBIAN/control" <<EOF
Package: $PKG
Version: $VERSION
Architecture: $ARCH
Maintainer: Joydeep Majumdar <joydeep@localhost>
Installed-Size: $SIZE
Depends: libgtk-4-1, libadwaita-1-0, pkexec
Section: utils
Priority: optional
Description: Mac-inspired desktop toolbox for Linux Mint
 Julep applies the MacTahoe look (theme, icons, dock, launcher) and keeps
 the system healthy: cleanup, debloat presets, driver status, system info.
 Includes a GTK4 GUI and a CLI.
EOF

dpkg-deb --build --root-owner-group "$STAGE" "$OUT"
echo "==> built $OUT"
dpkg-deb -I "$OUT" | sed -n '1,14p'
