# BUILD 009 — A/B click routing with one visible cursor

## Goal

Make physical A and B activate the game's UI through a direct touch event while preserving the original NextOS loader cursor. Do not create a virtual mouse or a second on-screen pointer.

## Verified R36S input device

- Device: `/dev/input/event2`, `GO-Super Gamepad`, vendor/product `484b:1100`.
- Right-stick axes: ABS code 3 and 4, range -1800..1800.
- Advertised button EV_KEY codes: 304, 305, 307, 308, 310, 311.
- BTN_THUMBL (317) is not advertised by this device, so the secondary-contact shortcut is disabled in the shipped profile.

## Mapping

| Control | Linux code | TouchBridge action |
|---|---:|---|
| A | BTN_SOUTH (304) | Single direct-touch tap |
| B | BTN_EAST (305) | Single direct-touch tap |
| Y | BTN_NORTH (307) | Double-tap |
| X | BTN_WEST (308) | Double-tap |
| R1 | BTN_TR (311) | Hold / drag |
| Right stick | ABS_RX / ABS_RY | Uses the loader cursor's 640x480 coordinates |
| R3 | Loader-owned | Toggles cursor visibility only |

The Linux input capability scan proves that those codes are supported by the GO-Super device. A physical-button probe is still recommended if a customized kernel mapping changes the printed button labels.

## Event pipeline

1. The loader remains the only visible cursor owner.
2. TouchBridge reads the shared gamepad event stream without EVIOCGRAB.
3. A/B key-down events begin a short Type-B direct-touch contact at the matching cursor coordinate; the state machine releases it after tap_ms.
4. X/Y use a two-contact-duration sequence for double-tap; R1 stays down while held and follows right-stick movement.
5. The uinput device only exposes touchscreen events; it does not emit REL_X/REL_Y, BTN_LEFT, or a mouse pointer.
6. On exit, both contacts are released and the virtual device is destroyed.

## R36S acceptance

- Confirm `DARKZ Apex Racer TouchBridge` appears in `/proc/bus/input/devices` while the game is open.
- Confirm `/dev/input/event2` is still shared with Unity and remains responsive.
- Press A and B separately over an actionable menu item; each must activate it once.
- Confirm X/Y double-tap and R1 drag if those actions are supported by the game's UI.
- Confirm R3 only shows/hides the original cursor and never creates another cursor.
- Confirm the virtual touchscreen disappears cleanly after exit.

Automated tests validate the input routing/state machine; only an on-device play test can prove the Unity/NextOS runtime consumes the virtual touch events.
