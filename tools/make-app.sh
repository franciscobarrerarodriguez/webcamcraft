#!/bin/sh
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --release --locked
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
app="dist/WebcamCraft.app"
helper="$app/Contents/Library/LoginItems/WebcamCraft Menu.app"
iconset="target/AppIcon.iconset"

rm -rf "$app" "$iconset"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$helper/Contents/MacOS" "$helper/Contents/Resources" "$iconset"

for size in 16 32 128 256 512; do
  sips -z "$size" "$size" resources/img/app-icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" resources/img/app-icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/AppIcon.icns"
cp "$app/Contents/Resources/AppIcon.icns" "$helper/Contents/Resources/AppIcon.icns"

cp target/release/webcamcraft "$app/Contents/MacOS/webcamcraft"
cp target/release/webcamcraft "$helper/Contents/MacOS/webcamcraft-menu"

write_plist() {
  cat > "$1" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>$2</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundleIdentifier</key><string>$3</string>
  <key>CFBundleName</key><string>$4</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSUIElement</key><$5/>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
}

write_plist "$app/Contents/Info.plist" webcamcraft local.webcamcraft WebcamCraft false
write_plist "$helper/Contents/Info.plist" webcamcraft-menu local.webcamcraft.menu "WebcamCraft Menu" true

codesign --force --sign - "$helper"
codesign --force --sign - "$app"
printf '%s\n' "$root/$app"
