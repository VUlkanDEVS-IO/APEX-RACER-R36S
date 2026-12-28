# APEX RACER — DARKZ R36S Controls

Input compatibility for the existing Apex Racer Unity/NextOS port on R36S / ArkOS.

## BUILD 009 — reliable A/B touch click, single cursor

- The original NextOS loader remains the sole owner of the visible cursor; R3 still toggles cursor visibility as before.
- TouchBridge shares the physical GO-Super Gamepad with Unity and creates one virtual Type-B direct-touch device. It never creates a mouse or a second visible pointer.
- **A and B both generate one direct-touch click** at the current right-stick cursor position.
- X and Y generate double-tap; R1 holds the primary touch for drag.
- The detected R36S gamepad exposes EV_KEY codes 304, 305, 307, 308, 310 and 311. The profile uses the standard BTN_* positional mapping below.
- Secondary contact is disabled by default because this controller firmware does not advertise BTN_THUMBL (317). Do not assume a working L3/finger action on this hardware.
- Native gamepad access remains shared; exclusive grabbing is disabled. Native movement and look remain available.
- Shutdown and cancellation release active touch contacts.

## Controls

| Physical control | Linux EV_KEY | Action |
|---|---:|---|
| A | BTN_SOUTH (304) | Single touch / click |
| B | BTN_EAST (305) | Single touch / click |
| Y | BTN_NORTH (307) | Double-tap |
| X | BTN_WEST (308) | Double-tap |
| R1 | BTN_TR (311) | Hold / drag |
| Right stick | ABS_RX / ABS_RY | Position at loader cursor coordinates |
| R3 | Loader-owned | Cursor visibility toggle; not a click |

## Validation

Host tests cover both A/B click aliases, X/Y double-tap aliases, R1 hold/drag, routing, multitouch slot lifecycle and cancellation. The R36S input capability scan confirmed the controller name and available button codes; the final acceptance test must still confirm that the virtual touchscreen is enumerated by the running game and that taps activate its UI. Host tests alone cannot prove Unity runtime delivery.
