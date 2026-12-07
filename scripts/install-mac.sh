#!/usr/bin/env bash
set -euo pipefail

OUTPUT_DIR="/Applications"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --output-dir) OUTPUT_DIR="$2"; shift 2 ;;
    *) echo "Unknown arg: $1" >&2; exit 2 ;;
  esac
done

APP_NAME="RazerViperControl-Go"
APP_DIR="${OUTPUT_DIR%/}/${APP_NAME}.app"
MACOS_DIR="${APP_DIR}/Contents/MacOS"
mkdir -p "$MACOS_DIR" "${APP_DIR}/Contents/Resources"

echo "Building Go daemon & CLI (CGO enabled on macOS for IOKit + CoreGraphics)..."
CGO_ENABLED=1 go build -ldflags="-s -w" -o "$MACOS_DIR/razerd" ./cmd/razerd
CGO_ENABLED=1 go build -ldflags="-s -w" -o "$MACOS_DIR/razerctl" ./cmd/razerctl

cat > "$MACOS_DIR/$APP_NAME" << 'EOF'
#!/bin/bash
DIR="$(cd "$(dirname "$0")" && pwd)"
exec "$DIR/razerd" "$@"
EOF
chmod +x "$MACOS_DIR/$APP_NAME" "$MACOS_DIR/razerd" "$MACOS_DIR/razerctl"

cat > "${APP_DIR}/Contents/Info.plist" << 'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>RazerViperControl-Go</string>
  <key>CFBundleIdentifier</key><string>com.wxk.razer-viper-control.go</string>
  <key>CFBundleName</key><string>Razer Viper Control (Go)</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>2.0.0</string>
  <key>LSUIElement</key><true/>
  <key>NSInputMonitoringUsageDescription</key><string>Required to access Razer Viper V3 HyperSpeed via IOKit HID.</string>
</dict>
</plist>
PLIST

if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$APP_DIR"
fi
echo "Installed: $APP_DIR"
