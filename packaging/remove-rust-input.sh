#!/bin/sh
set -eu
BASE="/roms/ports/apexracer/controls/darkz-apex-input-rust"
rm -f "$BASE/darkz-apex-input" "$BASE/run-rust-input.sh" "$BASE/remove-rust-input.sh" "$BASE/nextos_keyboard_overlay.hpp" "$BASE/README.txt"
if [ -f "$BASE/darkz-apex-input.pre-rust-rebuild.bak" ]; then
    mv "$BASE/darkz-apex-input.pre-rust-rebuild.bak" "$BASE/darkz-apex-input"
    chmod 0755 "$BASE/darkz-apex-input"
fi
rmdir "$BASE" 2>/dev/null || true
echo "Rust input test kit removed; Apex game and BUILD010 files were not touched."
