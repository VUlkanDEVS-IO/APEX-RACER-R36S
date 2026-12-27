# BUILD 004 — Gesture state machine

The input loop no longer sleeps to simulate taps. Tap and double-tap transitions are scheduled against a monotonic clock while the event loop continues reading analog movement and releases.

Tested transitions:
- Tap: DOWN for configured duration, then UP.
- Double-tap: DOWN/UP, configured gap, DOWN/UP.
- Hold: remains down until the matching physical key-up.
- Drag: pointer movement continues while contact is held.
- Debounce: repeated same-button down events inside the debounce interval are ignored.
- Cancel: releases an active contact during shutdown/error cleanup.

The automated test uses a fake touchscreen sink; it validates the gesture state machine without requiring Linux uinput or physical hardware.
