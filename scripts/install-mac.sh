#!/usr/bin/env bash
set -euo pipefail

OUTPUT_DIR="/Applications"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --output-dir) OUTPUT_DIR="$2"; shift 2 ;;
    *) echo "Unknown option: $1" >&2; exit 2 ;;
  esac
done

APP_NAME="RazerViperControl-GPUI-Fast"
APP_DIR="${OUTPUT_DIR%/}/${APP_NAME}.app"
MACOS_DIR="${APP_DIR}/Contents/MacOS"
mkdir -p "$MACOS_DIR" "${APP_DIR}/Contents/Resources"

echo "Building release GPUI Fast retained-mode app..."
cargo build --release --bin razer-gpui-fast-app --bin razer-probe

BIN_SRC="${CARGO_TARGET_DIR:-target}/release/razer-gpui-fast-app"
CLI_SRC="${CARGO_TARGET_DIR:-target}/release/razer-probe"
cp "$BIN_SRC" "$MACOS_DIR/$APP_NAME"
cp "$CLI_SRC" "$MACOS_DIR/razer-probe"
chmod +x "$MACOS_DIR/$APP_NAME" "$MACOS_DIR/razer-probe"

cat > "${APP_DIR}/Contents/Info.plist" << 'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>RazerViperControl-GPUI-Fast</string>
  <key>CFBundleIdentifier</key><string>com.wxk.razer-viper-control.gpui-fast</string>
  <key>CFBundleName</key><string>Razer Viper Control (GPUI Fast)</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>2.0.0</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSUIElement</key><true/>
  <key>NSInputMonitoringUsageDescription</key><string>Required to remap Razer Viper V3 HyperSpeed controls.</string>
</dict>
</plist>
PLIST

if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$APP_DIR"
fi
echo "Installed: $APP_DIR"
