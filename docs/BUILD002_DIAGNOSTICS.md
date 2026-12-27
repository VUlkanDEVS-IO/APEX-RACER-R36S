# BUILD 002 — Input discovery and calibration

Run these commands on the R36S from a terminal/SSH session (not while the game is using the controller):

```sh
./darkz-touchbridge --list-devices
./darkz-touchbridge --probe /dev/input/eventN 10
```

- `--list-devices` prints every event node, device name, VID:PID, analog axis ranges/current values, and supported common face/shoulder/stick buttons.
- `--probe` records raw EV_KEY and EV_ABS events for 1–60 seconds. Press one physical control at a time and move one stick at a time.
- Use the output to set the actual gamepad path, axis codes/ranges, and button codes in `apexracer.ini`.
- Never assume event3 or assume the printed BTN codes correspond to A/B/X/Y without observing the actual events.
- The probe opens the selected evdev node read-only and does not create a virtual device.

Do not publish logs containing unrelated keyboard/touch device events. The probe is intended to run against the identified gamepad event node only.
