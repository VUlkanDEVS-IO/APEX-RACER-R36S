# Input reverse-engineering map

## Input ownership

Potential competing readers: Unity/SDL native gamepad, NextOS/GPTK control profile, and the helper process. Rust must select an explicit ownership mode:
- Shared observer (default): no EVIOCGRAB; do not consume physical keys.
- Exclusive bridge (opt-in only): only after proving the loader/game does not also read the controller.
- Synthetic touchscreen: separate uinput device, direct-touch only, no mouse axes/buttons and no visible pointer.

## Recorded GO-Super mapping

| Physical control | EV_KEY | Linux code | Candidate action |
|---|---:|---|---|
| B | 304 | BTN_SOUTH | tap |
| A | 305 | BTN_EAST | tap |
| X | 307 | BTN_NORTH | double tap |
| Y | 308 | BTN_WEST | double tap |
| L1 | 310 | BTN_TL | keyboard toggle (must verify) |
| R1 | 311 | BTN_TR | hold / drag |
| Right stick X | ABS 3 | ABS_RX | pointer coordinate |
| Right stick Y | ABS 4 | ABS_RY | pointer coordinate |
| R3 | not advertised | BTN_THUMBR | unavailable on recorded device |
| L3 | not advertised | BTN_THUMBL | unavailable on recorded device |

Capability presence does not prove physical labels after firmware remapping. Re-probe raw events before shipping.

## Type-B multitouch lifecycle

For each contact: select ABS_MT_SLOT, assign unique positive ABS_MT_TRACKING_ID, set ABS_MT_POSITION_X/Y, then SYN_REPORT. Release by setting tracking ID to -1 and reporting. Never reuse active IDs. Release all slots on SIGINT/SIGTERM, disconnect, read error or SYN_DROPPED recovery. Do not create a second pointer device.

## High-rate input design

- Drain all available evdev events per poll cycle.
- Preserve key edges; coalesce only redundant MOVE events for the same active slot.
- Batch all changed contacts into one SYN_REPORT per cycle.
- Use CLOCK_MONOTONIC for gesture deadlines; never sleep inside the event handler.
- Bound queues and count dropped/coalesced move events.
- Measure actual device event rate; do not advertise 1000 Hz without hardware evidence.
