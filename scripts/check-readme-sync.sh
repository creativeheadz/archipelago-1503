#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
README="$ROOT_DIR/README.md"
CARGO_TOML="$ROOT_DIR/Cargo.toml"

version="$(awk -F'"' '/^version = / { print $2; exit }' "$CARGO_TOML")"
if [[ -z "$version" ]]; then
  echo "ERROR: Could not read workspace version from Cargo.toml"
  exit 1
fi

if ! grep -qF "v${version}" "$README"; then
  echo "ERROR: README.md is out of sync! Expected version v${version} (from Cargo.toml) to appear in README.md."
  exit 1
fi

for pack_dir in "$ROOT_DIR"/data/packs/*/; do
  pack_name="$(basename "$pack_dir")"
  if ! grep -qF "$pack_name" "$README"; then
    echo "ERROR: README.md is missing documentation for pack '$pack_name'."
    exit 1
  fi
done

# Verify every local image linked in README.md actually exists on disk
while IFS= read -r img_path; do
  if [[ ! -f "$ROOT_DIR/$img_path" ]]; then
    echo "ERROR: Screenshot/image referenced in README.md does not exist: $img_path"
    exit 1
  fi
done < <(grep -oE 'assets/[A-Za-z0-9_./-]+\.(png|jpg|jpeg|webp)' "$README" | sort -u || true)

echo "OK: README.md is in sync with v${version} and all packs/images."
