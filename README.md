# APEX RACER — DARKZ R36S Edition

Independent input compatibility work for the existing Apex Racer port on R36S / ArkOS (RK3326, 640x480).

**Status:** initial repository bootstrap and TouchBridge prototype. The supplied port is reported to boot and render; this project targets its controls. No game APK, proprietary Unity assets, or third-party loader binaries are included.

## Targets
- Calibrated pointer coordinates and clamping to the 640x480 panel.
- Physical gamepad to Linux virtual touchscreen events.
- Configurable tap, double tap, hold, drag, and multi-contact design.
- Per-game profiles, diagnostics, ARM64 CI artifacts.

## Findings from the supplied archive
- Unity 2021.3.16f1, IL2CPP, ARM64; Mali-G31 / OpenGL ES 3.2; SDL2; 640x480.
- SDL detects GO-Super Gamepad (484b:1100).
- Runtime log: native gamepad + GPTK; cursor on (right stick moves, R3 clicks); virtual pad off.
- A click log includes screen=(611.6,597.6) for a 640x480 panel, while another logged touch coordinate is (305.8,398.4). Coordinate-space mismatch/clamping is a primary lead.
- TouchControlsValue=Physical is persisted. GUI contract reports unavailable. These facts do not yet prove the game rejects all touch input.
- FMOD5_Memory_GetStats missing-symbol errors are separate from input until evidence links them.

## Build
Native Linux: cmake -S . -B build -DCMAKE_BUILD_TYPE=Release && cmake --build build -j
ARM64 build is provided by GitHub Actions.

## Test carefully
The prototype requires access to /dev/uinput and an explicit evdev gamepad path. Verify device capabilities and event codes on the actual ArkOS unit before running. Back up the original port. Do not start the bridge alongside another process that consumes the same controller until input ownership is understood.

Apex Racer and its game data belong to their owners. Use your own lawful game copy. The original port's loader redistribution licence is unclear and is not redistributed here.