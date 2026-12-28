#!/bin/sh
set -eu
HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
PORT="/roms/ports/apexracer"
PROFILE_SRC="$HERE/NEXTOSCONTROLLERS.gptk"
PROFILE_DST="$PORT/NEXTOSCONTROLLERS.gptk"
ENV_FILE="$PORT/port-env.sh"
STAMP="pre-build010-20261228.bak"

[ -d "$PORT" ] || { echo "Apex Racer not found: $PORT" >&2; exit 2; }
[ -f "$PROFILE_SRC" ] || { echo "Missing package profile: $PROFILE_SRC" >&2; exit 2; }
[ -f "$ENV_FILE" ] || { echo "Missing port environment: $ENV_FILE" >&2; exit 2; }

backup_once() {
    src="$1"
    backup="$2.$STAMP"
    if [ -f "$src" ] && [ ! -e "$backup" ]; then
        cp -p "$src" "$backup"
        echo "Backup created: $backup"
    elif [ -e "$backup" ]; then
        echo "Backup preserved: $backup"
    fi
}

backup_once "$PROFILE_DST" "$PROFILE_DST"
backup_once "$ENV_FILE" "$ENV_FILE"

profile_tmp="$PROFILE_DST.build010.tmp"
cp "$PROFILE_SRC" "$profile_tmp"
chmod 0644 "$profile_tmp"
mv -f "$profile_tmp" "$PROFILE_DST"

env_tmp="$ENV_FILE.build010.tmp"
awk '
/^export ST_CURSOR=/ { print "export ST_CURSOR=1"; cursor=1; next }
/^export ST_CURSOR_HIDE=/ { print "export ST_CURSOR_HIDE=3.0"; hide=1; next }
/^export APEX_ENABLE_TOUCHBRIDGE=/ { print "export APEX_ENABLE_TOUCHBRIDGE=0"; bridge=1; next }
{ print }
END {
    if (!cursor) print "export ST_CURSOR=1"
    if (!hide) print "export ST_CURSOR_HIDE=3.0"
    if (!bridge) print "export APEX_ENABLE_TOUCHBRIDGE=0"
}' "$ENV_FILE" > "$env_tmp"
bash -n "$env_tmp"
mv -f "$env_tmp" "$ENV_FILE"
bash -n "$ENV_FILE"

echo "BUILD010 installed. Right stick moves the native pointer; physical B (logical A) clicks in menus; physical A (logical B) remains back."
echo "TouchBridge is disabled to prevent a second, unsynchronized touch path. Restart Apex Racer from EmulationStation to load the owner profile."
