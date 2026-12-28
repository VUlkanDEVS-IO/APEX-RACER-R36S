# R36S validation — BUILD 009

The hardware capability scan for this device found `GO-Super Gamepad` at `/dev/input/event2`, right-stick axes 3/4 with range -1800..1800, and EV_KEY codes 304, 305, 307, 308, 310 and 311. BTN_THUMBL (317) is not advertised, so the second-contact shortcut is disabled by default.

1. Keep a backup of the working Apex Racer installation.
2. Confirm `/dev/uinput` exists and is writable.
3. Start Apex Racer and confirm `DARKZ Apex Racer TouchBridge` appears in `/proc/bus/input/devices`.
4. Move the right stick over an actionable menu item; the original loader cursor must remain the only visible pointer.
5. Press physical A once. It should create one direct touch at the current cursor position.
6. Press physical B once. It should create one direct touch at the current cursor position.
7. Confirm X/Y produce double-tap if supported by the game's UI; hold R1 while moving the right stick to drag.
8. Confirm R3 only shows/hides the loader cursor and does not create a second cursor or act as the touch click.
9. Confirm native left-stick movement, right-stick look and D-pad remain responsive.
10. Exit the game and confirm the virtual touchscreen disappears and all touch contacts are released.

Host tests prove the gesture state machine and input routing, not runtime acceptance by Unity. The final confirmation is an on-device UI click test.
