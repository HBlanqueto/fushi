#!/bin/sh
# Builds Fushi, wraps it in an ad-hoc signed Fushi.app (so the menu bar shows its name) and opens it; arguments go to Fushi.
set -eu
cd "$(dirname "$0")/../../.."
cargo build
app=target/Fushi.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/debug/fushi "$app/Contents/MacOS/Fushi"
# data/icons/Fushi.icon holds the layers of org.malaysia.Fushi.svg; actool makes the Liquid Glass Assets.car and a Fushi.icns fallback
# actool exits 0 on errors, so the check is the Assets.car it writes
rm -f "$app/Contents/Resources/Assets.car"
xcrun actool data/icons/Fushi.icon --compile "$app/Contents/Resources" --app-icon Fushi --platform macosx \
    --minimum-deployment-target 26.0 --output-partial-info-plist target/fushi-icon.plist >/dev/null
test -s "$app/Contents/Resources/Assets.car" || { echo "actool did not compile data/icons/Fushi.icon" >&2; exit 1; }
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Fushi</string>
<key>CFBundleIdentifier</key><string>org.malaysia.Fushi</string>
<key>CFBundleName</key><string>Fushi</string>
<key>CFBundleIconFile</key><string>Fushi</string>
<key>CFBundleIconName</key><string>Fushi</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>es-419</string><string>es</string></array>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app" >/dev/null 2>&1
open -n "$app" --args "$@"
