# Change Username - keyboard runtime status

The current Apex Racer helper repository only builds darkz-touchbridge; it does not compile the scaryteacher3d-nextos runtime. The public NextOS runtime source has draw_gamepad_keyboard() in egl.c and the Unity JNI hooks showSoftInput, setSoftInputStr, and hideSoftInput, but the corresponding st_input_keyboard_* functions in input.c are no-op stubs. The renderer therefore receives no visible keyboard model.

A real implementation must provide a bounded text buffer, key layout and selection state, D-pad/stick navigation, A/confirm, B/backspace, X/shift, START/done, updates through st_jni_soft_input_text, and hide/close handling. It must be compiled into the native NextOS runtime. Adding keyboard labels to darkz-touchbridge or changing the .ini cannot make this renderer functional.

This is intentionally tracked separately from BUILD010's menu-click profile so the release does not advertise an unimplemented keyboard.
