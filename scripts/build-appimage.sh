#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
APPDIR="$DIST_DIR/Archipelago1503.AppDir"
OUT_APPIMAGE="$DIST_DIR/Archipelago-1503-x86_64.AppImage"
TOOL="$DIST_DIR/appimagetool-x86_64.AppImage"

cd "$ROOT_DIR"

echo "==> Building release binary..."
cargo build --release -p game_client

echo "==> Assembling AppDir..."
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
mkdir -p "$APPDIR/usr/lib"
mkdir -p "$APPDIR/usr/share/archipelago-1503"
mkdir -p "$APPDIR/usr/share/icons/hicolor/256x256/apps"
mkdir -p "$APPDIR/usr/share/icons/hicolor/scalable/apps"

cp "$ROOT_DIR/target/release/game_client" "$APPDIR/usr/bin/archipelago-1503"
strip "$APPDIR/usr/bin/archipelago-1503" || true
cp -r "$ROOT_DIR/data" "$APPDIR/usr/share/archipelago-1503/data"
if [[ -d "$ROOT_DIR/assets" ]]; then
  cp -r "$ROOT_DIR/assets" "$APPDIR/usr/share/archipelago-1503/assets"
fi
cp "$ROOT_DIR/packaging/archipelago-1503.desktop" "$APPDIR/archipelago-1503.desktop"
cp "$ROOT_DIR/packaging/archipelago-1503.png" "$APPDIR/archipelago-1503.png"
cp "$ROOT_DIR/packaging/archipelago-1503.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/archipelago-1503.png"
cp "$ROOT_DIR/packaging/archipelago-1503.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/archipelago-1503.svg"

# Bundle non-driver runtime helpers (never bundle libc, libGL, or libvulkan)
for lib in libxkbcommon.so.0 libxkbcommon-x11.so.0; do
  path="$(ldconfig -p | awk -v l="$lib" '$1 == l && $2 ~ /x86-64/ {print $NF; exit}')"
  if [[ -n "${path:-}" && -f "$path" ]]; then
    cp -L "$path" "$APPDIR/usr/lib/$lib"
  fi
done

cat > "$APPDIR/AppRun" << 'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="${HERE}/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# Bundled content is the fallback: packs synced by the in-game updater, or an explicit
# ARCHIPELAGO_PACKS_DIR / ARCHIPELAGO_ASSETS_DIR set by the player, take precedence.
export ARCHIPELAGO_BUNDLED_PACKS_DIR="${HERE}/usr/share/archipelago-1503/data/packs"
export ARCHIPELAGO_BUNDLED_ASSETS_DIR="${HERE}/usr/share/archipelago-1503/assets"
exec "${HERE}/usr/bin/archipelago-1503" "$@"
EOF
chmod +x "$APPDIR/AppRun"

if [[ ! -x "$TOOL" ]]; then
  echo "==> Downloading appimagetool..."
  curl -fsSL -o "$TOOL" "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
  chmod +x "$TOOL"
fi

echo "==> Packaging $OUT_APPIMAGE..."
rm -f "$OUT_APPIMAGE"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" "$APPDIR" "$OUT_APPIMAGE"
chmod +x "$OUT_APPIMAGE"

echo "==> Done: $OUT_APPIMAGE ($(du -h "$OUT_APPIMAGE" | cut -f1))"
