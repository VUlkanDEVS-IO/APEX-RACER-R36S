# BUILD010 - Native menu pointer click

## What this build changes

The previous setup showed the native cursor but did not bind an available physical button to the runtime's cursor-click action. The R36S GO-Super capability scan did not report a physical R3 button, so a profile that expects R3 cannot be used on this controller.

BUILD010 ships a NextOS NEXTOS_CONTROLLERS/4 owner profile with a menu-only override:

- Logical Xbox A (the user's physical B/south confirm button) calls partyhard.click while the runtime is in the menu context.
- The native partyhard.click sink injects an Android touch at the native cursor's current coordinates. This is the same position used to render the visible arrow; no absolute-stick-to-screen conversion or second pointer is involved.
- The right stick calls partyhard.cursor in menus and remains native in gameplay.
- Logical Xbox B (physical A/east) remains native for Back/Cancel.
- R3 is not required. The GO-Super device profile does not advertise a physical R3/thumb-stick click.

The TouchBridge helper is disabled by the installer because it creates a separate uinput touch route that is not synchronized with the native cursor. It is preserved on disk and is not deleted.

## Install

1. Extract the BUILD010 ZIP on the R36S or copy its files to a folder on the device.
2. Run sh install-build010.sh from the extracted package directory.
3. The installer backs up the existing owner profile and port-env.sh before changing either file. Existing backups are never overwritten.
4. Restart Apex Racer from EmulationStation so NextOS reloads NEXTOSCONTROLLERS.gptk.
5. Move the right stick over a normal menu button and press the physical B button. The menu item under the arrow should activate. Physical A remains Back/Cancel.

To undo the change, run sh restore-build010.sh from the package directory. The original files are restored from the backups.

## Important limitation - Change Username keyboard

BUILD010 fixes menu pointer clicks; it does not yet deliver the virtual keyboard. The current public runtime source contains the EGL keyboard renderer, but its st_input_keyboard_open, st_input_keyboard_set, st_input_keyboard_hide, and st_input_keyboard_snapshot implementations are no-op stubs. Therefore this profile-only build cannot make Change Username type text. That feature requires rebuilding the native scaryteacher3d-nextos/NextOS runtime with a real keyboard state machine and controller navigation. The build deliberately does not claim otherwise.

## Validation boundary

The profile syntax and packaging/backup behavior are covered by automated checks. The final confirmation that Unity responds to the native touch sink still requires an on-device menu click test after installation.
