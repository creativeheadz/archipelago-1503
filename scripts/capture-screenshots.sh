#!/usr/bin/env bash
# Renders the README screenshots on a hidden virtual display, so no game window
# opens on the desktop. Needs xvfb-run and Mesa's software Vulkan driver (lavapipe).
#
#   ./scripts/capture-screenshots.sh            # all README shots into assets/screenshots/
#   ./scripts/capture-screenshots.sh /tmp/shots # into another folder
#   SIEGE_ONLY=1 ./scripts/capture-screenshots.sh /tmp/shots   # only the staged siege
#   MENUS_ONLY=1 ./scripts/capture-screenshots.sh /tmp/shots   # every menu and panel, late realm and new one
#   MENUS_ONLY=saves,feast ./scripts/capture-screenshots.sh /tmp/shots   # only the menus with these words in their names
#   README_MENUS=1 ./scripts/capture-screenshots.sh            # only the README's pictures of menus
#   ERA_ONLY=1 ./scripts/capture-screenshots.sh /tmp/shots     # only the Age of Manufactories quarter
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$ROOT_DIR/assets/screenshots}"
LAVAPIPE_ICD="${LAVAPIPE_ICD:-/usr/share/vulkan/icd.d/lvp_icd.json}"

# The README's pictures of menus: the shot in `menu_shots.rs`, and its name in the README.
README_MENU_SHOTS=(
  "late_22_feast_day:a_feast_at_the_marketplace"
  "late_11_saves:saved_realms"
  "late_05_goods:the_stores"
  "early_05_new_age:a_new_age"
  "late_28_neighbour_asks:our_neighbours"
)

command -v xvfb-run >/dev/null || { echo "ERROR: xvfb-run is not installed (apt install xvfb)"; exit 1; }
[[ -f "$LAVAPIPE_ICD" ]] || { echo "ERROR: lavapipe ICD not found at $LAVAPIPE_ICD (apt install mesa-vulkan-drivers)"; exit 1; }

cd "$ROOT_DIR"
cargo build --release -p game_client

mkdir -p "$OUT_DIR"
SCRATCH="$(mktemp -d)"
trap 'rm -rf "$SCRATCH"' EXIT

# capture <folder> <menus: 0, 1 or words from their names>
# A throwaway data folder keeps the run away from real saves and settings.
capture() {
  mkdir -p "$1"
  XDG_DATA_HOME="$SCRATCH/data" \
  ARCHIPELAGO_SCREENSHOT_DIR="$1" \
  ARCHIPELAGO_SCREENSHOT_SIEGE_ONLY="${SIEGE_ONLY:-0}" \
  ARCHIPELAGO_SCREENSHOT_ERA_ONLY="${ERA_ONLY:-0}" \
  ARCHIPELAGO_SCREENSHOT_MENUS_ONLY="$2" \
  VK_ICD_FILENAMES="$LAVAPIPE_ICD" \
    timeout 600 xvfb-run -a -s "-screen 0 1440x900x24" "$ROOT_DIR/target/release/game_client" >"$SCRATCH/run.log" 2>&1 \
    || { echo "ERROR: capture run failed; last lines of its log:"; tail -n 20 "$SCRATCH/run.log"; exit 1; }
}

if [[ "${README_MENUS:-0}" == 0 ]]; then
  capture "$OUT_DIR" "${MENUS_ONLY:-0}"
fi

if [[ "${MENUS_ONLY:-0}${SIEGE_ONLY:-0}${ERA_ONLY:-0}" == 000 ]]; then
  words="$(printf '%s,' "${README_MENU_SHOTS[@]%%:*}")"
  capture "$SCRATCH/menus" "$words"
  for pair in "${README_MENU_SHOTS[@]}"; do
    cp "$SCRATCH/menus/${pair%%:*}.png" "$OUT_DIR/${pair##*:}.png"
  done
fi

echo "OK: screenshots written to $OUT_DIR"
ls -1 "$OUT_DIR"/*.png
