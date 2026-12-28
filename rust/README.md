# DARKZ Apex Input — Rust reconstruction

A clean Rust implementation track for the R36S input/compatibility layer. It does not redistribute the Unity game, its assets, or the proprietary NextOS loader. The existing Unity IL2CPP game remains an external runtime until a lawful source-level integration point is available.

## Reverse-engineering facts

- Target: ArkOS / RK3326 / ARM64 / 640x480 / Mali-G31.
- Supplied game runtime: Unity 2021.3.16f1 IL2CPP ARM64, SDL2, OpenGL ES.
- Controller: GO-Super Gamepad (484b:1100), observed at /dev/input/event2.
- Observed Linux buttons: 304, 305, 307, 308, 310, 311. Right stick ABS axes: 3 and 4, approximately -1800..1800.
- Earlier logs exposed a coordinate-space mismatch: one screen Y value exceeded 480. Calibration, origin, scale, rotation and clamping must be proven on device.
- The BUILD010 profile is not proof that Unity accepts synthetic touch.
- Existing native keyboard hooks were no-op stubs. A Rust keyboard model alone cannot draw or type into Unity; it needs a NextOS overlay/IME or supported JNI/SDL bridge.

## Rust core in this first stage

- Explicit GO-Super Linux key mapping, separate from SDL indices.
- Coordinate normalization and panel clamping.
- Independent Type-B contact lifecycle with unique tracking IDs (up to 10 logical contacts).
- Linux uinput sink that creates one direct touchscreen, batches contact events into a single SYN_REPORT, and does not create a mouse pointer.
- Bounded keyboard text/edit/shift/submit model.
- Deterministic tests for mapping, contacts and text editing.

## Remaining Linux backend

1. Enumerate /dev/input/event* and query device name, vendor/product, EV_KEY and EV_ABS capabilities.
2. Read without EVIOCGRAB by default; handle SYN_DROPPED by resynchronizing state.
3. Feed the existing uinput Type-B touchscreen sink from the evdev event loop; no mouse pointer device.
4. Drain evdev promptly, coalesce only redundant MOVE events, preserve press/release edges and batch changed contacts into one SYN_REPORT.
5. Implement tap, double tap, hold/drag, pinch, two-finger gestures and guaranteed release on exit/disconnect.
6. Integrate keyboard rendering and text delivery through NextOS overlay/IME or a supported JNI hook.

## Build

    cd rust
    cargo fmt --check
    cargo test
    cargo build --release

ARM64 packaging follows after Linux backend and hardware event tests pass. Keep existing C++ TouchBridge and game data untouched while this parallel Rust track is developed.
