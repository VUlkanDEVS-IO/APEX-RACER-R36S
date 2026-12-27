# APEX RACER — DARKZ R36S Controls
Independent controller/touch compatibility work for the existing Apex Racer port on R36S / ArkOS.

## BUILD 001 — input foundation
- Auto-discovery by configured gamepad name; no hardcoded event3.
- Reads real analog axis ranges using EVIOCGABS.
- Pointer clamping, axis inversion and deadzone.
- Complete single-contact BTN_TOUCH/BTN_TOOL_FINGER and MT tracking lifecycle.
- ARM64 static binary verified in CI.

## BUILD 002 — diagnostics and calibration
- `--list-devices`: enumerate evdev nodes, names, VID:PID, axis ranges and common button capabilities.
- `--probe /dev/input/eventN [seconds]`: record raw key/axis events read-only.

## BUILD 003 — pointer math regression
- Axis-to-panel mapping extracted into a tested module.
- Covers extrema, center/deadzone, inversion, clamping and invalid ranges.

## BUILD 004 — gesture state machine
- Non-blocking tap/double-tap timing; analog events continue during gestures.
- Hold/release, drag, debounce and cancel paths tested with a fake touch device.

## BUILD 005 — input ownership
- Optional EVIOCGRAB exclusive mode to prevent duplicate native/GPTK consumers.
- Shared mode remains the safe default.
- Documents the loader's built-in Android touch injection and coordinate spaces.

## BUILD 006 - two-contact touchscreen protocol
- Two independent Type-B multitouch slots with unique tracking IDs.
- Correct aggregate BTN_TOUCH and one-/two-finger tool key transitions.
- Optional second physical button at a configurable fixed screen position; disabled until its evdev code is measured.
- Independent release and release-all cleanup; regression tests added.

## Important status
These are development builds, not yet a verified in-game fix. The original loader's touch-input path must be confirmed on the R36S. Do not run the bridge alongside another input remapper until ownership is understood. Verify physical button codes and /dev/uinput permissions on the target device.

## Roadmap
006: multi-contact touchscreen protocol (implemented; awaiting R36S validation).
007: R36S/ArkOS kernel and runtime compatibility.
008: in-game mapping profiles and configurable layout.
009: integration, regression and installation validation.
010: final reproducible ZIP and on-device acceptance tests.
