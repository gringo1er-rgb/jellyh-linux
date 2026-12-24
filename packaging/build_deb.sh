#!/usr/bin/env bash
# Construit out/jellyh_<version>_amd64.deb à partir de target/release/jellyh.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
ARCH=${ARCH:-$(dpkg --print-architecture)}
BIN=${BIN:-target/release/jellyh}
STAGE=out/jellyh_${VERSION}_${ARCH}
DEB=out/jellyh_${VERSION}-1_${ARCH}.deb
test -x "$BIN" || { echo "Construisez d'abord cargo build --release ($BIN manquant)"; exit 1; }
rm -rf "$STAGE" "$DEB"
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/icons/hicolor/512x512/apps" "$STAGE/usr/share/doc/jellyh"
install -m 0755 "$BIN" "$STAGE/usr/bin/jellyh"
install -m 0644 assets/icon.png "$STAGE/usr/share/icons/hicolor/512x512/apps/jellyh.png"
install -m 0644 packaging/jellyh.desktop "$STAGE/usr/share/applications/jellyh.desktop"
sed -e "s/@VERSION@/$VERSION/" -e "s/@ARCH@/$ARCH/" packaging/control.template > "$STAGE/DEBIAN/control"
{
  echo "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/"
  echo "Upstream-Name: JellyH"
  echo "Source: https://github.com/gringo1er-rgb/jellyh-linux"
  echo
  echo "Files: *"
  echo "Copyright: 2026 Hervé Del Aguila"
  echo "License: GPL-2.0"
  echo
  echo "Files: usr/bin/jellyh (bundle web embarqué)"
  echo "Copyright: Jellyfin contributors"
  echo "License: GPL-2.0 — voir LICENSE-jellyfin-web et LICENSE-jellyfin-tizen"
} > "$STAGE/DEBIAN/copyright"
install -m 0644 LICENSE-jellyfin-web "$STAGE/usr/share/doc/jellyh/LICENSE-jellyfin-web"
install -m 0644 LICENSE-jellyfin-tizen "$STAGE/usr/share/doc/jellyh/LICENSE-jellyfin-tizen"
gzip -9nc README.md > "$STAGE/usr/share/doc/jellyh/README.md.gz"
dpkg-deb --root-owner-group -Zxz -b "$STAGE" "$DEB" >/dev/null
rm -rf "$STAGE"
sha256sum "$DEB" | tee "out/jellyh_${VERSION}-1_${ARCH}.deb.sha256"
echo "OK : $DEB"
