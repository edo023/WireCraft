#!/usr/bin/env bash
# WireCraft.app per chip Apple e Intel, dentro dist/wirecraft-<versione>-macos-universal.dmg.
# Firma solo "ad hoc": senza un account Apple macOS chiede conferma al primo avvio (LEGGIMI.txt).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export MACOSX_DEPLOYMENT_TARGET=11.0
VERSIONE=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
LAVORO=target/pacchetto-macos
DISCO=$LAVORO/disco
APP=$DISCO/WireCraft.app
DMG=dist/wirecraft-$VERSIONE-macos-universal.dmg

cargo build --release --locked -p wirecraft --target aarch64-apple-darwin --target x86_64-apple-darwin

rm -rf "$LAVORO"
mkdir -p dist "$APP/Contents/MacOS" "$APP/Contents/Resources" "$LAVORO/WireCraft.iconset"
lipo -create -output "$APP/Contents/MacOS/WireCraft" target/{aarch64,x86_64}-apple-darwin/release/wirecraft
lipo -info "$APP/Contents/MacOS/WireCraft"
sed "s/@VERSIONE@/$VERSIONE/g" installer/macos/Info.plist.in > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist"
for l in 16 32 128 256; do
  sips -z $l $l installer/icona-256.png --out "$LAVORO/WireCraft.iconset/icon_${l}x${l}.png" > /dev/null
done
for l in 16 128; do
  sips -z $((l * 2)) $((l * 2)) installer/icona-256.png --out "$LAVORO/WireCraft.iconset/icon_${l}x${l}@2x.png" > /dev/null
done
iconutil -c icns -o "$APP/Contents/Resources/WireCraft.icns" "$LAVORO/WireCraft.iconset"
cp LICENSE-MIT LICENSE-APACHE "$APP/Contents/Resources/"
codesign --force --sign - --timestamp=none "$APP"
codesign --verify --strict --deep --verbose=2 "$APP"

ln -s /Applications "$DISCO/Applications"
cp installer/macos/LEGGIMI.txt "$DISCO/"
# "makehybrid" aggiunge attributi del Finder che rompono la firma: si usa "create", che sui
# computer della CI ogni tanto trova il disco occupato e va ripetuto
rm -f "$DMG"
for prova in 1 2 3 4 5; do
  hdiutil create -volname WireCraft -srcfolder "$DISCO" -fs HFS+ -format UDZO -imagekey zlib-level=9 -ov "$DMG" && break
  [ "$prova" = 5 ] && exit 1
  sleep 10
done

# la firma deve restare valida anche dentro il disco
MONTATO=$LAVORO/montato
mkdir -p "$MONTATO"
hdiutil attach -nobrowse -readonly -mountpoint "$MONTATO" "$DMG"
codesign --verify --strict --deep --verbose=2 "$MONTATO/WireCraft.app"
hdiutil detach "$MONTATO" || hdiutil detach -force "$MONTATO"
ls -l dist
