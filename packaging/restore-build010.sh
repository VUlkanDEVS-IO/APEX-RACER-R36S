#!/bin/sh
set -eu
PORT="/roms/ports/apexracer"
STAMP="pre-build010-20261228.bak"
restore_one() {
    dst="$1"
    backup="$dst.$STAMP"
    [ -f "$backup" ] || { echo "Backup not found: $backup" >&2; return 1; }
    tmp="$dst.restore.tmp"
    cp -p "$backup" "$tmp"
    mv -f "$tmp" "$dst"
    echo "Restored: $dst"
}
restore_one "$PORT/NEXTOSCONTROLLERS.gptk"
restore_one "$PORT/port-env.sh"
echo "BUILD010 configuration rolled back."
