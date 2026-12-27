# Reverse-engineering notes

## Evidence from supplied archive/logs
- Unity 2021.3.16f1, IL2CPP, ARM64.
- 640x480 drawable; Mali-G31; OpenGL ES 3.2; SDL major version 2.
- Game reaches its render loop and scene INITV2.
- SDL controller: GO-Super Gamepad (484b:1100).
- Log reports: native gamepad + GPTK active; cursor on; right stick moves; R3 clicks; virtual pad off.
- Cursor mode toggles on R3. CLICK DOWN and CLICK UP are logged.
- One click reports screen=(611.6,597.6), outside a 640x480 panel, and touch=(305.8,398.4). Audit coordinate origin, scaling, rotation, conversion, and clamping first.
- TouchControlsValue=Physical is loaded from persisted settings.
- GUI contract unavailable (storage invalid, GameScreen=-1, GamePauseScreen=-1).
- FMOD repeatedly reports missing FMOD5_Memory_GetStats; track separately.

## Hypotheses — not yet proven
1. Cursor and touch use inconsistent coordinate spaces.
2. Click may generate mouse events but not a complete finger/touch lifecycle.
3. Physical-control mode may hide the game's virtual touch controls.
4. Loader may log a touch coordinate without delivering SDL finger or Android MotionEvent input to Unity.
5. GPTK and native gamepad paths may compete or consume events.

## Investigation sequence
1. Capture evdev capabilities, axis ranges, button codes, and raw events.
2. Determine loader input path: SDL mouse, SDL finger, Android MotionEvent, or Linux evdev.
3. Verify coordinate origin, scale, panel bounds, and rotation.
4. Compare a real touchscreen event (if available) with generated virtual events.
5. Verify BTN_TOUCH and ABS_MT down/move/up lifecycle and tracking IDs.
6. Only then choose standalone uinput, SDL integration, or a licensed/open loader patch.

## Acceptance criteria
- Pointer remains within x=[0,639], y=[0,479].
- Tap emits one down/up contact; double tap emits two separate contacts.
- Hold remains down until release; exit/disconnect releases all contacts.
- Drag moves while contact is active.
- Multi-touch uses independent tracking IDs and lifetimes.
- No proprietary game files or unlicensed loader binary in this repository.