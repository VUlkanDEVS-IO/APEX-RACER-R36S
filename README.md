# APEX RACER — DARKZ R36S Controls
Independent controller/touch compatibility work for the existing Apex Racer port on R36S / ArkOS.

## BUILD 001 — input foundation
- Auto-discovery by configured gamepad name; no hardcoded event3.
- Reads real analog axis ranges using EVIOCGABS.
- Pointer clamping, axis inversion and deadzone.
- Complete single-contact BTN_TOUCH/BTN_TOOL_FINGER and MT tracking lifecycle.
- Configurable tap duration and double-tap gap.
- ARM64 static binary verified in CI.

## BUILD 002 — diagnostics and calibration
- `--list-devices`: enumerate evdev nodes, names, VID:PID, axis ranges and common button capabilities.
- `--probe /dev/input/eventN [seconds]`: record raw key/axis events for calibration.
- Diagnostics do not create a virtual touchscreen and open the selected controller read-only.

## Important status
These are development builds, not yet a verified in-game fix. The original loader's touch-input path must be confirmed on the R36S. Do not run the bridge alongside another input remapper until ownership is understood. Verify physical button codes and /dev/uinput permissions on the target device.

## Build
Linux native: cmake -S . -B build -DCMAKE_BUILD_TYPE=Release && cmake --build build -j
ARM64 static artifact: GitHub Actions workflow `Build TouchBridge`.

## Roadmap
003: pointer calibration, deadzone and gesture state-machine tests.
004: double-tap debounce, tap/hold/drag regression tests.
005: GPTK/native input ownership and event routing.
006: multi-contact touchscreen protocol.
007: R36S/ArkOS kernel and runtime compatibility.
008: in-game mapping profiles and configurable layout.
009: integration, regression and installation validation.
010: final reproducible ZIP and on-device acceptance tests.
