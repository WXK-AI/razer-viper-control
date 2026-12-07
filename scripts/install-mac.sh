#!/usr/bin/env bash
set -euo pipefail

# Packages razer-cpui-app into a standalone macOS .app bundle with IOKit HID & CoreGraphics support.
OUTPUT_DIR="/Applications"
LSUIELEMENT="false"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --output-dir)
      OUTPUT_DIR="$2"
      shift 2
      ;;
    --menubar-only)
      LSUIELEMENT="true"
      shift
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 2
      ;;
  esac
done

APP_NAME="RazerViperControl-CPUI"
BUNDLE_ID="com.wxk.razer-viper-control.cpui"
APP_DIR="${OUTPUT_DIR%/}/${APP_NAME}.app"
MACOS_DIR="${APP_DIR}/Contents/MacOS"
RES_DIR="${APP_DIR}/Contents/Resources"

echo "Building release binary for razer-cpui-app (arch/rust-cpui)..."
cargo build --release --bin razer-cpui-app --bin razer-probe

BIN_SRC="${CARGO_TARGET_DIR:-target}/release/razer-cpui-app"
CLI_SRC="${CARGO_TARGET_DIR:-target}/release/razer-probe"

mkdir -p "$MACOS_DIR" "$RES_DIR"
cp "$BIN_SRC" "$MACOS_DIR/$APP_NAME"
cp "$CLI_SRC" "$MACOS_DIR/razer-probe"
chmod +x "$MACOS_DIR/$APP_NAME" "$MACOS_DIR/razer-probe"

cat > "${APP_DIR}/Contents/Info.plist" << PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>${APP_NAME}</string>
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>Razer Viper Control (CPUI)</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>2.0.0</string>
  <key>CFBundleVersion</key>
  <string>2</string>
  <key>LSMinimumSystemVersion</key>
  <string>13.0</string>
  <key>LSUIElement</key>
  <${LSUIELEMENT}/>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSInputMonitoringUsageDescription</key>
  <string>Required to remap Razer Viper V3 HyperSpeed buttons and scroll wheel behavior.</string>
</dict>
</plist>
PLIST

if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$APP_DIR"
fi

echo "Installed: $APP_DIR"
echo "Launch with: open \"$APP_DIR\""
