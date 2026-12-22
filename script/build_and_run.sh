#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode="${1:-run}"
dist="${MOSAIC_DIST:-$PWD/Downloads}"
app="$dist/Mosaic.app"
bin="$app/Contents/MacOS"
resources="$app/Contents/Resources"
if pgrep -f "^$bin/Mosaic$" >/dev/null; then
    echo 'Close Mosaic before rebuilding to protect active conversions.' >&2
    exit 1
fi
./scripts/build.sh
swift build -c release
mkdir -p "$bin" "$resources" .build/Mosaic.iconset
swift script/icon.swift .build/Mosaic.iconset
iconutil -c icns .build/Mosaic.iconset -o "$resources/Mosaic.icns"
cp "$(swift build -c release --show-bin-path)/Mosaic" "$bin/"
cp target/release/he-bridge .research/LibRaw/bin/{raw-identify,unprocessed_raw} "$bin/"
python3 scripts/notices.py "$resources/Notices" "$(rustc -vV | awk '/host:/ {print $2}')"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.tsymyn.MosaicHE</string>
<key>CFBundleName</key><string>Mosaic</string>
<key>CFBundleExecutable</key><string>Mosaic</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>Mosaic</string>
<key>CFBundleShortVersionString</key><string>0.1.1</string>
<key>CFBundleVersion</key><string>2</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>NSPrincipalClass</key><string>NSApplication</string>
</dict></plist>
PLIST
for helper in he-bridge raw-identify unprocessed_raw; do
    codesign --force -s - "$bin/$helper"
done
codesign --force -s - "$app"
codesign --verify --deep --strict "$app"
ditto -c -k --keepParent "$app" "$dist/Mosaic-Mac.zip"
case "$mode" in
    --package) ;;
    --verify) open -n "$app"; sleep 2; pgrep -f "^$bin/Mosaic$" ;;
    --debug) lldb -- "$bin/Mosaic" ;;
    --logs|--telemetry) open -n "$app"; /usr/bin/log stream --info --predicate 'process == "Mosaic"' ;;
    run) open -n "$app" ;;
    *) exit 2 ;;
esac
