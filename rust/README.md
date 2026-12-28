# DARKZ Apex Input — Rust recreation track

This branch reconstructs the R36S input compatibility layer in Rust while preserving the existing game/runtime and game data. It does not redistribute the Unity title or claim access to its proprietary source.

## Implemented in this stage

- GO-Super discovery by device name and USB ID; full EV_KEY / EV_ABS capability probe.
- Non-grabbing evdev input reader with nonblocking drain and SYN_DROPPED handling.
- Runtime pipeline: evdev -> coordinate transform -> gesture engine -> one Type-B uinput touchscreen.
- Two independent touch slots with tracking IDs; press/release edges are preserved and move bursts are coalesced.
- Tap, timed double tap, hold/drag, two-finger contact and independent second-finger movement.
- Right stick drives the primary pointer; while holding physical B, physical A adds a second contact. Left stick positions the second contact, producing pinch/zoom input when moved relative to the first.
- Calibration uses EVIOCGABS min/max, center normalization, inversion, rotation, axis swap and strict 640x480 clamping.
- Virtual keyboard model plus a uinput keyboard sink for ASCII, shifted letters and common symbols (@, ., _, etc.).
- UNIX datagram state channel for the NextOS overlay at /tmp/darkz-apex-keyboard.sock.
- GLES2 overlay renderer in integration/nextos_keyboard_overlay.hpp, designed to be called by the NextOS render loop after the game frame and before eglSwapBuffers.
- Monotonic event-age, event rate, batch rate and max batch telemetry. SIGINT/SIGTERM release all virtual contacts.

## Controller mapping

| GO-Super control | Rust action |
|---|---|
| Right stick axes 3/4 | Primary touch pointer |
| Left stick axes 0/1 | Second touch position while active |
| B / BTN_SOUTH 304 | Primary touch down/up |
| A / BTN_EAST 305 | Tap alone; second contact while B is held |
| X / BTN_NORTH 307 | Timed double tap |
| Y / BTN_WEST 308 | Timed double tap |
| R1 / BTN_TR 311 | Continuous hold/drag |
| L1 / BTN_TL 310 | Toggle keyboard overlay |
| D-pad | Navigate keyboard while visible |
| B | Activate selected key |
| A | Cancel keyboard |
| Select | Backspace |
| Start | Submit text to the focused Unity input field |

All codes are re-probed on the device; the table is a provisional mapping based on the GO-Super identity and earlier event logs. The gamepad is not EVIOCGRABbed, so the game continues receiving its native controller events. This is intentional for the initial diagnostic stage; do not run the Rust touch bridge together with the BUILD010 native click mapping during gameplay, or both paths may activate the same UI control. The test kit is not auto-started by the game launcher.

## NextOS keyboard overlay integration

The Rust process publishes KBD1|visible|row|column|text datagrams. The NextOS process must instantiate darkz::NextOSKeyboardOverlay once while its GLES2 context is current, then call:

    keyboardOverlay.draw(screenWidth, screenHeight);

Call it after rendering the Unity/NextOS scene and immediately before eglSwapBuffers(). This is a render-loop integration hook, not a separate fullscreen SDL process; that avoids creating a second display context on the R36S.

The current repository contains the integration header, not the proprietary NextOS runtime source. Therefore the header is ready for inclusion, but the existing prebuilt NextOS binary has not been patched to call it yet. The Rust uinput keyboard can send text to the currently focused Unity text field, but a visible overlay requires this one render-loop hook.

## Runtime calibration environment

The default calibration is 640x480, right stick axes 3/4, with Y inverted and the flat value from EVIOCGABS used as the deadzone. Override without rebuilding:

- DARKZ_TOUCH_ORIGIN_X / DARKZ_TOUCH_ORIGIN_Y: integer viewport origin offsets.
- DARKZ_TOUCH_SCALE_X / DARKZ_TOUCH_SCALE_Y: floating-point scale, clamped to 0.1..3.0.
- DARKZ_TOUCH_ROTATION: 0, 90, 180 or 270.
- DARKZ_TOUCH_SWAP_XY: 1 to swap axes.
- DARKZ_TOUCH_INVERT_X / DARKZ_TOUCH_INVERT_Y: 1 to invert the selected axis.

All final coordinates are clamped to the 640x480 virtual panel. The default configuration should be measured on the device before changing these values.

## Device requirements and safety

- /dev/input/event* read access.
- /dev/uinput write access.
- Linux Type-B multitouch and uinput support.
- GLES2 NextOS render loop for the visual keyboard.
- The process is shared-input by default (does not EVIOCGRAB the gamepad).
- On SYN_DROPPED or shutdown, virtual contacts are released to avoid stuck touches.

## Build and test

    cd rust
    cargo fmt
    cargo test
    cargo build --release
    cargo build --release --target aarch64-unknown-linux-gnu

For actual Unity testing, start the Rust bridge before launching the game so SDL/Unity can enumerate its virtual devices. First disable the old click mapping for that test session; the installer deliberately does not change it. Run darkz-apex-input --probe on the R36S to print the detected controller, every supported key/axis code and axis ranges. Run darkz-apex-input --uinput-probe to verify device creation without injecting touch. Run darkz-apex-input --capture 15 to record raw physical input events for 15 seconds without grabbing the controller. Run darkz-apex-input --uinput-self-test only while the game is closed; it creates a temporary virtual touchscreen and emits a synthetic down/move/up sequence. Run without arguments to start the bridge.

## Hardware validation still required

CI can verify compilation and deterministic state-machine tests, but only the actual R36S can validate kernel uinput permissions, Unity's acceptance of the virtual touchscreen, physical control mapping, visible overlay timing, and measured on-device event age / throughput. Do not replace the stable BUILD010 installation until these checks pass.
