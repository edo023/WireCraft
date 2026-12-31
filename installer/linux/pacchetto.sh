#!/usr/bin/env bash
# AppImage di WireCraft da target/release/wirecraft: dist/wirecraft-<versione>-linux-x86_64.AppImage
# Da compilare su una distribuzione vecchia (CI: Ubuntu 22.04): gira su quelle con glibc uguale o più nuova.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
VERSIONE=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
LAVORO=target/pacchetto-linux
APPDIR=$LAVORO/WireCraft.AppDir
ID=org.wirecraft.app
rm -rf "$LAVORO"
mkdir -p dist

install -Dm755 target/release/wirecraft "$APPDIR/usr/bin/wirecraft"
strip "$APPDIR/usr/bin/wirecraft"
install -Dm644 installer/linux/wirecraft.desktop "$APPDIR/usr/share/applications/$ID.desktop"
install -Dm644 installer/icona-256.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/$ID.png"
install -Dm644 -t "$APPDIR/usr/share/doc/wirecraft" LICENSE-MIT LICENSE-APACHE README.md CHANGELOG.md
cp installer/linux/wirecraft.desktop "$APPDIR/$ID.desktop"
cp installer/icona-256.png "$APPDIR/$ID.png"
ln -s "$ID.png" "$APPDIR/.DirIcon"
ln -s usr/bin/wirecraft "$APPDIR/AppRun"

# strumenti a versione fissa, controllati con la loro impronta
scarica() {
  curl --proto '=https' -fsSL --retry 3 -o "$LAVORO/$1" "$2"
  echo "$3  $LAVORO/$1" | sha256sum -c -
}
scarica appimagetool https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
  ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
scarica runtime https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
  2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
chmod +x "$LAVORO/appimagetool"

ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$LAVORO/appimagetool" --no-appstream --runtime-file "$LAVORO/runtime" \
  "$APPDIR" "dist/wirecraft-$VERSIONE-linux-x86_64.AppImage"
ls -l dist
