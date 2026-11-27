#!/bin/sh
# Builds Fushi, wraps it in an ad-hoc signed Fushi.app (so the menu bar shows its name) and opens it; arguments go to Fushi.
set -eu
cd "$(dirname "$0")/../../.."
cargo build
app=target/Fushi.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/debug/fushi "$app/Contents/MacOS/Fushi"
# Fushi.icns: iconutil over PNGs of data/icons/hicolor/scalable/apps/org.malaysia.Fushi.svg inset to macOS's 824/1024 grid
cp src/platform/macos/Fushi.icns "$app/Contents/Resources/Fushi.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Fushi</string>
<key>CFBundleIdentifier</key><string>org.malaysia.Fushi</string>
<key>CFBundleName</key><string>Fushi</string>
<key>CFBundleIconFile</key><string>Fushi</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>es-419</string><string>es</string></array>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app" >/dev/null 2>&1
open -n "$app" --args "$@"
