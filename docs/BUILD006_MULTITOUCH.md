# BUILD 006 — two-contact touchscreen protocol

The game's embedded Input Actions metadata contains a map named `Touch Controls` with independent primary and secondary finger contact, position, and delta actions. BUILD 006 adds two independent Type-B multitouch slots to TouchBridge.

## Protocol
- Slots 0 and 1 have separate tracking IDs and position streams.
- BTN_TOUCH remains asserted while at least one contact is active.
- BTN_TOOL_FINGER reports one active contact; BTN_TOOL_DOUBLETAP reports two.
- Releasing one slot does not cancel the other.
- Shutdown and error cleanup release every active contact.

## Optional second physical button
Set `[multi_touch] secondary_button` to a Linux evdev button code found with `darkz-touchbridge --probe /dev/input/eventN`. The default is 0 (disabled), because physical button codes must be measured on the target R36S. `secondary_x` and `secondary_y` select the fixed location of the second contact.

The primary contact continues to use the existing tap, double-tap, hold, and right-stick pointer controls. No guessed button mapping is enabled by default.

## Validation boundary
Native tests verify independent contact lifetimes and cleanup. ARM64 CI verifies the binary builds. The game's actual response and the best second-finger location still require acceptance testing on the R36S.
