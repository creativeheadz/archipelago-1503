#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"

TARGET=""
ARCH_SLUG=""
SKIP_BUILD=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target)
      TARGET="$2"
      shift 2
      ;;
    --arch-slug)
      ARCH_SLUG="$2"
      shift 2
      ;;
    --skip-build)
      SKIP_BUILD=1
      shift
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

if [[ -z "$ARCH_SLUG" ]]; then
  case "${TARGET:-$(uname -m)}" in
    aarch64*|arm64*) ARCH_SLUG="arm64" ;;
    x86_64*)        ARCH_SLUG="x86_64" ;;
    *)              ARCH_SLUG="$(uname -m)" ;;
  esac
fi

VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "$ROOT_DIR/Cargo.toml")"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"

cd "$ROOT_DIR"

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  echo "==> Building macOS release binary (${TARGET:-native})..."
  if [[ -n "$TARGET" ]]; then
    cargo build --release -p game_client --target "$TARGET"
  else
    cargo build --release -p game_client
  fi
fi

if [[ -n "$TARGET" ]]; then
  BIN_PATH="$ROOT_DIR/target/$TARGET/release/game_client"
else
  BIN_PATH="$ROOT_DIR/target/release/game_client"
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "ERROR: Built binary not found at $BIN_PATH" >&2
  exit 1
fi

STAGE_DIR="$DIST_DIR/macos-stage-$ARCH_SLUG"
APP_BUNDLE="$STAGE_DIR/Archipelago.app"
OUT_DMG="$DIST_DIR/Archipelago-1503-macos-$ARCH_SLUG.dmg"

echo "==> Assembling Archipelago.app ($ARCH_SLUG, v$VERSION)..."
rm -rf "$STAGE_DIR" "$OUT_DMG"
mkdir -p "$APP_BUNDLE/Contents/MacOS"
mkdir -p "$APP_BUNDLE/Contents/Resources"

cp "$BIN_PATH" "$APP_BUNDLE/Contents/MacOS/archipelago-1503"
chmod +x "$APP_BUNDLE/Contents/MacOS/archipelago-1503"
strip -x "$APP_BUNDLE/Contents/MacOS/archipelago-1503" 2>/dev/null || true

cp -R "$ROOT_DIR/data" "$APP_BUNDLE/Contents/Resources/data"
if [[ -d "$ROOT_DIR/assets" ]]; then
  cp -R "$ROOT_DIR/assets" "$APP_BUNDLE/Contents/Resources/assets"
fi

sed "s/@VERSION@/${VERSION}/g" "$ROOT_DIR/packaging/macos/Info.plist" \
  > "$APP_BUNDLE/Contents/Info.plist"

# Build Retina .icns from in-repo packaging/archipelago-1503.png via macOS sips + iconutil
if command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  ICONSET="$DIST_DIR/Archipelago-$ARCH_SLUG.iconset"
  rm -rf "$ICONSET"
  mkdir -p "$ICONSET"
  SRC_PNG="$ROOT_DIR/packaging/archipelago-1503.png"
  sips -z 16 16     "$SRC_PNG" --out "$ICONSET/icon_16x16.png"      >/dev/null
  sips -z 32 32     "$SRC_PNG" --out "$ICONSET/icon_16x16@2x.png"   >/dev/null
  sips -z 32 32     "$SRC_PNG" --out "$ICONSET/icon_32x32.png"      >/dev/null
  sips -z 64 64     "$SRC_PNG" --out "$ICONSET/icon_32x32@2x.png"   >/dev/null
  sips -z 128 128   "$SRC_PNG" --out "$ICONSET/icon_128x128.png"    >/dev/null
  sips -z 256 256   "$SRC_PNG" --out "$ICONSET/icon_128x128@2x.png" >/dev/null
  sips -z 256 256   "$SRC_PNG" --out "$ICONSET/icon_256x256.png"    >/dev/null
  sips -z 512 512   "$SRC_PNG" --out "$ICONSET/icon_256x256@2x.png" >/dev/null
  sips -z 512 512   "$SRC_PNG" --out "$ICONSET/icon_512x512.png"    >/dev/null
  sips -z 1024 1024 "$SRC_PNG" --out "$ICONSET/icon_512x512@2x.png" >/dev/null
  iconutil -c icns "$ICONSET" -o "$APP_BUNDLE/Contents/Resources/Archipelago.icns" || true
  rm -rf "$ICONSET"
fi

# Sign the .app bundle (uses MACOS_SIGN_APP_IDENTITY with hardened runtime when set, otherwise ad-hoc '-' for arm64)
SIGN_IDENTITY="${MACOS_SIGN_APP_IDENTITY:--}"
if command -v codesign >/dev/null 2>&1; then
  if [[ "$SIGN_IDENTITY" == "-" ]]; then
    codesign --force --deep --sign - "$APP_BUNDLE"
  else
    codesign --force --deep --options runtime --timestamp --sign "$SIGN_IDENTITY" "$APP_BUNDLE"
  fi
fi

ln -s /Applications "$STAGE_DIR/Applications"

cat > "$STAGE_DIR/FIRST_LAUNCH_MACOS.txt" << 'EOF'
Archipelago for macOS
=====================

1. Drag Archipelago.app into Applications.
2. Because Archipelago is an independent open-source build without an Apple
   Developer ID notarization certificate, macOS Gatekeeper may block the very
   first launch after downloading from a browser.
   To clear the download quarantine flag once in Terminal, run:

     xattr -cr /Applications/Archipelago.app

   (Or open System Settings -> Privacy & Security and click "Open Anyway".)

Saves and settings are stored in:
  ~/Library/Application Support/archipelago-1503/
EOF

echo "==> Creating disk image $OUT_DMG..."
hdiutil create \
  -volname "Archipelago" \
  -srcfolder "$STAGE_DIR" \
  -ov \
  -format UDZO \
  "$OUT_DMG"

rm -rf "$STAGE_DIR"
echo "==> Done: $OUT_DMG ($(du -h "$OUT_DMG" | cut -f1))"
