#!/usr/bin/env bash
# Renders the README screenshots on a hidden virtual display, so no game window
# opens on the desktop. Needs xvfb-run and Mesa's software Vulkan driver (lavapipe).
#
#   ./scripts/capture-screenshots.sh            # all README shots into assets/screenshots/
#   ./scripts/capture-screenshots.sh /tmp/shots # into another folder
#   SIEGE_ONLY=1 ./scripts/capture-screenshots.sh /tmp/shots   # only the staged siege
#   ERA_ONLY=1 ./scripts/capture-screenshots.sh /tmp/shots     # only the Age of Manufactories quarter
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$ROOT_DIR/assets/screenshots}"
LAVAPIPE_ICD="${LAVAPIPE_ICD:-/usr/share/vulkan/icd.d/lvp_icd.json}"

command -v xvfb-run >/dev/null || { echo "ERROR: xvfb-run is not installed (apt install xvfb)"; exit 1; }
[[ -f "$LAVAPIPE_ICD" ]] || { echo "ERROR: lavapipe ICD not found at $LAVAPIPE_ICD (apt install mesa-vulkan-drivers)"; exit 1; }

cd "$ROOT_DIR"
cargo build --release -p game_client

mkdir -p "$OUT_DIR"
SCRATCH="$(mktemp -d)"
trap 'rm -rf "$SCRATCH"' EXIT

# A throwaway data folder keeps the run away from real saves and settings.
XDG_DATA_HOME="$SCRATCH/data" \
ARCHIPELAGO_SCREENSHOT_DIR="$OUT_DIR" \
ARCHIPELAGO_SCREENSHOT_SIEGE_ONLY="${SIEGE_ONLY:-0}" \
ARCHIPELAGO_SCREENSHOT_ERA_ONLY="${ERA_ONLY:-0}" \
VK_ICD_FILENAMES="$LAVAPIPE_ICD" \
  timeout 600 xvfb-run -a -s "-screen 0 1440x900x24" "$ROOT_DIR/target/release/game_client" >"$SCRATCH/run.log" 2>&1 \
  || { echo "ERROR: capture run failed; last lines of its log:"; tail -n 20 "$SCRATCH/run.log"; exit 1; }

echo "OK: screenshots written to $OUT_DIR"
ls -1 "$OUT_DIR"/*.png
