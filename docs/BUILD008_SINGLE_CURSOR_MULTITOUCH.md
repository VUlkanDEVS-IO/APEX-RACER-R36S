# BUILD 008 — single-cursor multitouch routing

## One visible cursor, one touch device

The existing NextOS loader owns the visible cursor. Its R36S log records right-stick cursor movement, R3 click down/up, and a 640x480 touch panel. BUILD 008 keeps that visible cursor path and does not create a mouse, virtual mouse pointer, or duplicate overlay.

TouchBridge opens the same physical gamepad in shared mode. It reads the right-stick axes and maps the normalized axes directly to the 640x480 virtual touchscreen. Touch coordinates are emitted only while a gesture is active. The existing loader remains responsible for drawing and moving the cursor; TouchBridge contributes touch contacts at the corresponding position.

The gamepad is not exclusively grabbed, so Unity retains native movement/look/navigation. grab_exclusive=false is intentional.

## Pointer appears but does not activate UI

There are two distinct paths:
- The loader cursor is the visible pointer. R3 remains its original click control.
- X/Y/R1 are explicit direct-touch actions emitted through /dev/uinput, positioned from the same right-stick axes. This provides a second activation route through Unity's Touch Controls map without creating a competing mouse cursor.

Use X to tap the visible cursor position; use Y for a double-tap; hold R1 while moving the right stick to drag. The R36S log showed the cursor's converted touch coordinates within the 640x480 panel, so the bridge uses that panel's normalized axis range rather than generating a separate pointer coordinate space.

If the visible cursor moves but X/Y/R1 do not activate UI on the actual device, check /dev/uinput permissions and the virtual device's events first, then check whether the loader/Unity receives the virtual touchscreen. The R36S acceptance test remains required.

## Mapping

| Control | Action |
|---|---|
| Right stick | Loader cursor movement; updates active touch positions |
| R3 | Original loader click |
| X (BTN_WEST, 308) | Primary direct-touch tap |
| Y (BTN_NORTH, 307) | Primary direct-touch double-tap |
| R1 (BTN_TR, 311) | Primary hold/drag |
| L3 (BTN_THUMBL, 317) | Hold second contact |
| L3 + X | Two-finger tap |
| L3 + Y | Two-finger double-tap |
| L3 + R1 | Two-finger hold/drag |
| A / B | Native Unity Submit / Cancel |

These are standard Linux gamepad EV_KEY values, not SDL button indexes. L3 is the provisional secondary contact because it is not used by the loader cursor path in the supplied R36S log. Verify all four raw codes with --probe on the actual R36S before treating the mapping as physically confirmed.

## Second-finger modes

- fixed: slot 1 stays at secondary_x / secondary_y.
- follow: slot 1 follows the cursor with a configurable offset for two-finger translation.
- mirror: slot 1 moves opposite the cursor around its initial offset for pinch/spread-style movement.

Default is mirror, with a 140 px horizontal separation.

## Automated validation

control_router_test verifies the one-cursor routing policy, two-contact chords, fixed/follow/mirror behavior, independent contact lifetimes, and cleanup. multitouch_test verifies Type-B slots. gesture_test verifies tap, double-tap, hold, drag, debounce, and cancellation. Host tests do not prove the physical event codes or Unity's runtime acceptance.

## R36S acceptance

1. Run darkz-touchbridge --list-devices and identify GO-Super Gamepad by name.
2. Run darkz-touchbridge --probe /dev/input/eventN 10, pressing X, Y, R1, and L3 individually.
3. Confirm codes 308, 307, 311, and 317. Adjust controls/apexracer.ini if the pad differs.
4. Confirm right-stick movement and R3 click still work in the loader.
5. Confirm X tap, Y double-tap, R1 drag, and L3 combinations activate the intended UI/game actions.
6. Confirm the virtual device is present in /proc/bus/input/devices and its events reach Unity.
7. Confirm native left-stick movement, right-stick look, D-pad, A and B remain responsive.

The R36S has no built-in capacitive screen. This port uses a virtual touchscreen via /dev/uinput.
