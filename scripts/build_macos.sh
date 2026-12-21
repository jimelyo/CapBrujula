#!/usr/bin/env bash
# Compila CapBrujula para macOS y crea CapBrujula.app (ejecutar en un Mac con Xcode CLI tools).
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --bin capbrujula

APP="dist/CapBrujula.app"
mkdir -p "$APP/Contents/MacOS"
cp target/release/capbrujula "$APP/Contents/MacOS/CapBrujula"

cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>CapBrujula</string>
  <key>CFBundleDisplayName</key><string>CapBrujula</string>
  <key>CFBundleIdentifier</key><string>com.capbrujula.app</string>
  <key>CFBundleExecutable</key><string>CapBrujula</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>1.0.14</string>
  <key>CFBundleShortVersionString</key><string>1.0.14</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST

echo "App creada en $APP"
echo "Para distribuir: cd dist && zip -ry CapBrujula-macOS.zip CapBrujula.app"
