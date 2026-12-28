# APEX RACER — DARKZ R36S Controls

Input compatibility work for the existing Apex Racer Unity/NextOS port on R36S / ArkOS.

## BUILD 008 — single-cursor multitouch routing

- The original NextOS loader remains the sole owner of the visible cursor.
- The loader's right stick cursor and R3 click stay intact.
- TouchBridge reads the same right-stick axes only to position active contacts. It creates one virtual Type-B touchscreen, never a mouse or second pointer.
- X sends a direct touch tap at the cursor position; Y sends a double-tap; R1 holds the primary contact for drag.
- L3 (BTN_THUMBL, Linux code 317) holds contact slot 1 by default. Combine L3 with X, Y, or R1 for two-finger tap, double-tap, or drag.
- Secondary contact motion supports fixed, follow, and mirror (pinch/spread-style movement).
- Physical gamepad ownership remains shared with Unity; exclusive grabbing is off.
- Cancellation and process shutdown release both contact slots.

## Controls

| Control | Action |
|---|---|
| Right stick | Move original loader cursor; positions active touch contacts |
| R3 | Original loader cursor click |
| X | Direct virtual touch click |
| Y | Virtual double-tap |
| R1 | Hold/drag primary touch |
| L3 | Hold second finger |
| L3 + X / Y / R1 | Two-finger tap / double-tap / drag |
| A / B | Remain native Unity Submit / Cancel |

## Important hardware note

The profile uses standard Linux EV_KEY assignments, not SDL button indices. L3 is provisionally set to BTN_THUMBL (317); verify X, Y, R1, and L3 with darkz-touchbridge --probe /dev/input/eventN 10 on the actual R36S. If the second-finger code differs, change secondary_button in controls/apexracer.ini. The two-finger button mapping has not been physically verified.

The R36S has no built-in capacitive touchscreen. The helper emulates touch through /dev/uinput; it does not add physical touch hardware.

## Validation status

Host tests verify axis math, tap/double/hold timing, independent Type-B contacts, combined two-finger gestures, and cleanup. Host tests do not prove device kernel permissions, raw key values, or Unity event delivery. See docs/BUILD008_SINGLE_CURSOR_MULTITOUCH.md and docs/TEST_ON_R36S.md.
