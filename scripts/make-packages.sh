#!/bin/bash
# Build the Linux packages from the release binary: deb, rpm, AppImage.
# Usage: scripts/make-packages.sh VERSION   (needs target/release/kokomc, dpkg-deb, rpmbuild, wget)
set -euo pipefail
cd "$(dirname "$0")/.."
VER=$1
BIN=target/release/kokomc
[ -x "$BIN" ] || { echo "no release binary at $BIN"; exit 1; }
mkdir -p dist

# --- deb ---
P=pkg-deb; rm -rf "$P"
mkdir -p "$P/DEBIAN" "$P/usr/bin" "$P/usr/share/applications" "$P/usr/share/icons/hicolor/256x256/apps" "$P/usr/share/doc/kokomc"
install -m755 "$BIN" "$P/usr/bin/kokomc"
install -m644 packaging/kokomc.desktop "$P/usr/share/applications/kokomc.desktop"
install -m644 assets/icon-256.png "$P/usr/share/icons/hicolor/256x256/apps/kokomc.png"
install -m644 README.md "$P/usr/share/doc/kokomc/README.md"
cat > "$P/DEBIAN/control" <<EOT
Package: kokomc
Version: $VER
Section: games
Priority: optional
Architecture: amd64
Maintainer: 7amdi <https://7amdi.is-a.dev>
Depends: libfontconfig1, libxkbcommon0
Description: a small fast Minecraft launcher
 Offline accounts first, Microsoft sign-in optional, mods and modpacks from
 Modrinth, every GUI feature also a command. Rewrite of Koko Launcher.
EOT
dpkg-deb --build "$P" "dist/kokomc_${VER}_amd64.deb"
rm -rf "$P"

# --- rpm ---
T=rpmbuild; rm -rf "$T"; mkdir -p "$T"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
S="kokomc-$VER"; mkdir -p "$S"
install -m755 "$BIN" "$S/kokomc"
install -m644 packaging/kokomc.desktop "$S/kokomc.desktop"
install -m644 assets/icon-256.png "$S/icon-256.png"
tar czf "$T/SOURCES/$S.tar.gz" "$S"; rm -rf "$S"
rpmbuild -bb --define "ver $VER" --define "_topdir $PWD/$T" packaging/kokomc.spec
cp "$T"/RPMS/x86_64/*.rpm "dist/kokomc-${VER}-1.x86_64.rpm"
rm -rf "$T"

# --- AppImage ---
wget -q https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
chmod +x appimagetool-x86_64.AppImage
./appimagetool-x86_64.AppImage --appimage-extract >/dev/null
A=AppDir; rm -rf "$A"
mkdir -p "$A/usr/bin" "$A/usr/share/applications" "$A/usr/share/icons/hicolor/256x256/apps"
install -m755 "$BIN" "$A/usr/bin/kokomc"
ln -sf usr/bin/kokomc "$A/AppRun"
install -m644 packaging/kokomc.desktop "$A/usr/share/applications/kokomc.desktop"
cp packaging/kokomc.desktop "$A/kokomc.desktop"
install -m644 assets/icon-256.png "$A/usr/share/icons/hicolor/256x256/apps/kokomc.png"
cp assets/icon-256.png "$A/kokomc.png"
ARCH=x86_64 ./squashfs-root/AppRun "$A" "dist/kokomc-${VER}-x86_64.AppImage"
rm -rf "$A" squashfs-root appimagetool-x86_64.AppImage
echo "packages in dist/:"; ls dist/
