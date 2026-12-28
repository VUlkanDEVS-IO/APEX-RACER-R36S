# R36S validation — BUILD 008

The handheld is currently without battery. The host tests can be completed first, but the physical checks below must remain pending until the R36S has power.

1. Keep a backup of the working Apex Racer installation.
2. Confirm /dev/uinput exists and is writable.
3. Run darkz-touchbridge --list-devices; identify GO-Super Gamepad by name, not by an assumed event number.
4. Run darkz-touchbridge --probe /dev/input/eventN 10; press X, Y, R1, and L3 separately and record the raw EV_KEY values.
5. Confirm the configured Linux codes (X 308, Y 307, R1 311, L3 317); change controls/apexracer.ini if the actual codes differ.
6. Confirm the original loader cursor is still the only visible cursor: right stick moves it, R3 clicks it.
7. Confirm X activates a direct touch at the visible cursor position, Y double-taps, and R1 holds/drags.
8. Confirm L3 holds the second finger, including L3+X/Y/R1, and both contacts release independently.
9. Confirm the virtual touchscreen appears in /proc/bus/input/devices and Unity receives its events.
10. Confirm left-stick movement, right-stick look, D-pad, A Submit, and B Cancel remain native.
11. Only after successful acceptance should the user regard the control map as calibrated for their R36S.

Do not interpret the PC test suite as proof of R36S hardware acceptance. Key codes, uinput permissions, cursor/touch alignment, and Unity delivery remain device-dependent.
