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

## BUILD 003 — pointer math regression
- Extracts axis-to-panel mapping into a reusable, tested module.
- Tests minimum/maximum, center/deadzone, inversion, clamping and invalid ranges.
- Native CI runs CTest before publishing the ARM64 package.

## Important status
These are development builds, not yet a verified in-game fix. The original loader's touch-input path must be confirmed on the R36S. Do not run the bridge alongside another input remapper until ownership is understood. Verify physical button codes and /dev/uinput permissions on the target device.

## Roadmap
004: double-tap debounce, tap/hold/drag regression tests.
005: GPTK/native input ownership and event routing.
006: multi-contact touchscreen protocol.
007: R36S/ArkOS kernel and runtime compatibility.
008: in-game mapping profiles and configurable layout.
009: integration, regression and installation validation.
010: final reproducible ZIP and on-device acceptance tests.
