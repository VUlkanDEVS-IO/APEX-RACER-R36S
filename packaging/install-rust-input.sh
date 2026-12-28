#!/bin/sh
set -eu
HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
BASE="/roms/ports/apexracer/controls/darkz-apex-input-rust"
[ -f "$HERE/darkz-apex-input" ] || { echo "Missing ARM64 binary in package" >&2; exit 2; }
mkdir -p "$BASE"
if [ -f "$BASE/darkz-apex-input" ] && [ ! -f "$BASE/darkz-apex-input.pre-rust-rebuild.bak" ]; then
    cp -p "$BASE/darkz-apex-input" "$BASE/darkz-apex-input.pre-rust-rebuild.bak"
fi
install -m 0755 "$HERE/darkz-apex-input" "$BASE/darkz-apex-input"
install -m 0755 "$HERE/run-rust-input.sh" "$BASE/run-rust-input.sh"
install -m 0755 "$HERE/remove-rust-input.sh" "$BASE/remove-rust-input.sh"
install -m 0644 "$HERE/nextos_keyboard_overlay.hpp" "$BASE/nextos_keyboard_overlay.hpp"
install -m 0644 "$HERE/README.txt" "$BASE/README.txt"
echo "Rust input test kit installed at $BASE"
echo "Existing Apex launcher, BUILD010 profile, game files and saves were not modified."
echo "Use run-rust-input.sh --probe first; do not run --uinput-self-test while the game is open."
