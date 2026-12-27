# R36S validation — developer kit only

This first ARM64 package is a TouchBridge diagnostic prototype, not a replacement Apex Racer port and not yet a validated fix. It does not include the game, Unity assets, or the original loader, and it does not patch the original port launcher.

1. Keep a backup of the working Apex Racer installation.
2. Confirm the controller event node and axis/button codes with evtest. Never assume event3.
3. Ensure /dev/uinput exists and is writable (ArkOS may require root).
4. Edit apexracer.ini with the correct event path and actual ABS/BTN codes.
5. Run run-touchbridge.sh in a controlled test session.
6. Confirm a virtual touchscreen appears in /proc/bus/input/devices and inspect its events with evtest.
7. Only after the OS sees correct events, test whether the Unity loader forwards them to the game.

Current prototype supports one virtual contact: tap, double-tap, hold/release, and movement while held. It does not yet implement independent multi-touch contacts, a visual overlay, or a configurable per-button coordinate editor. Do not treat it as a finished port.