# BUILD 005 — GPTK and native input ownership

The loader currently reports both a native SDL gamepad path and a live GPTK path. Its log also reports a built-in Android touch injector/cursor. That means a physical button can reach more than one consumer unless ownership is deliberately chosen.

BUILD 005 adds an opt-in evdev exclusive-grab mode:
- `grab_exclusive=false` (default): SDL/native gamepad remains visible; TouchBridge observes the same evdev events.
- `grab_exclusive=true`: EVIOCGRAB gives TouchBridge exclusive ownership of that evdev node while it translates configured buttons/stick movement to virtual touch.

Do not enable exclusive mode by default. It may stop Unity's native gamepad path, which some game screens need. Compare both modes on the R36S after recording the device name and button codes. The process releases EVIOCGRAB when it exits or errors.

The loader strings expose its own `st_inject_touch`, `st_jni_touch_event`, `st_input_set_touch_rect`, and `nxgl_display_map_input` routines. The cursor log's `screen` and `touch` coordinates are different spaces (logical source and panel); do not treat them as a coordinate fault without checking the conversion.
