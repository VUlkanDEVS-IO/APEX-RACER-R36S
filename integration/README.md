# NextOS keyboard hook

## NextOS keyboard overlay integration

The Rust process publishes KBD1|visible|row|column|text datagrams. The NextOS process must instantiate darkz::NextOSKeyboardOverlay once while its GLES2 context is current, then call:

    keyboardOverlay.draw(screenWidth, screenHeight);

Call it after rendering the Unity/NextOS scene and immediately before eglSwapBuffers(). This is a render-loop integration hook, not a separate fullscreen SDL process; that avoids creating a second display context on the R36S.

The current repository contains the integration header, not the proprietary NextOS runtime source. Therefore the header is ready for inclusion, but the existing prebuilt NextOS binary has not been patched to call it yet. The Rust uinput keyboard can send text to the currently focused Unity text field, but a visible overlay requires this one render-loop hook.

