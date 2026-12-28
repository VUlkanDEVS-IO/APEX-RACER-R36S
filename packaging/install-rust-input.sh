#!/bin/sh
set -eu
HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
BASE="/roms/ports/apexracer/controls/darkz-apex-input-rust"
[ -f "$HERE/darkz-apex-input" ] || { echo "Missing ARM64 binary in package" >&2; exit 2; }
mkdir -p "$BASE"
if [ -f "$BASE/darkz-apex-input" ] && [ ! -f "$BASE/darkz-apex-input.pre-rust-rebuild.bak" ]; then
    cp -p "$BASE/darkz-apex-input" "$BASE/darkz-apex-input.pre-rust-rebuild.bak"
fi
cp "$HERE/darkz-apex-input" "$BASE/darkz-apex-input"
chmod 0755 "$BASE/darkz-apex-input"
cp "$HERE/run-rust-input.sh" "$BASE/run-rust-input.sh"
chmod 0755 "$BASE/run-rust-input.sh"
cp "$HERE/remove-rust-input.sh" "$BASE/remove-rust-input.sh"
chmod 0755 "$BASE/remove-rust-input.sh"
cp "$HERE/nextos_keyboard_overlay.hpp" "$BASE/nextos_keyboard_overlay.hpp"
chmod 0644 "$BASE/nextos_keyboard_overlay.hpp"
cp "$HERE/README.txt" "$BASE/README.txt"
chmod 0644 "$BASE/README.txt"
echo "Rust input test kit installed at $BASE"
echo "Existing Apex launcher, BUILD010 profile, game files and saves were not modified."
echo "Use run-rust-input.sh --probe first; do not run --uinput-self-test while the game is open."
