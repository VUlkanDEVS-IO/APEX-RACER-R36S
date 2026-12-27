# APEX RACER — DARKZ R36S Controls
Independent controller/touch compatibility work for the existing Apex Racer port on R36S / ArkOS.

## Build 001 — input foundation
- Uses evdev device-name discovery instead of assuming event3.
- Reads actual analog-axis ranges through EVIOCGABS unless explicit ranges are configured.
- Clamps pointer coordinates to the configured panel and supports axis inversion/deadzone.
- Emits complete BTN_TOUCH / BTN_TOOL_FINGER and multitouch tracking-ID down/up lifecycles.
- Adds configurable tap duration and double-tap separation.
- Uses an explicitly named virtual direct touchscreen; no proprietary game files or loader are included.

## Important status
This is an engineering build, not yet a verified game fix. The original loader's touch-input path must be confirmed on the R36S. Do not run the bridge at the same time as another input remapper until ownership is understood. Verify the physical button codes and /dev/uinput permissions on the target device.

## Build
Linux native: cmake -S . -B build -DCMAKE_BUILD_TYPE=Release && cmake --build build -j
ARM64 CI: GitHub Actions workflow `Build TouchBridge`.

## Roadmap
002: device/event diagnostics and axis/button calibration.
003: stable pointer and tap/hold/drag state machine.
004: reliable double-tap and debounce tests.
005: GPTK/native input ownership analysis.
006: multi-contact touchscreen protocol.
007: R36S/ArkOS compatibility and libc baseline.
008: in-game mapping profiles and configurable layout.
009: integration, regression and installation validation.
010: final reproducible ZIP and on-device acceptance tests.
