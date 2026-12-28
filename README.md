# APEX RACER - DARKZ R36S Controls

## BUILD010 - native pointer click

BUILD010 corrects the menu click route for the GO-Super gamepad used by this R36S. The previous owner profile left every menu control native and did not bind any available face button to the runtime's cursor-click sink. This controller does not report a physical R3/thumb-stick button.

- Right stick moves the one native NextOS cursor in menus.
- **Physical B** (logical Xbox A/south on this R36S) clicks at the native cursor position in menus.
- **Physical A** (logical Xbox B/east) remains Back/Cancel.
- Gameplay mappings remain native; the menu click override does not leak into gameplay.
- The TouchBridge helper is disabled by the installer to avoid a second touch path that is not synchronized with the native cursor. Its files are not deleted.
- Installer and rollback scripts preserve the pre-build profile and environment files.

Install the package by running sh install-build010.sh from the extracted folder. Restart Apex Racer from EmulationStation to reload the NextOS owner profile. To revert, run sh restore-build010.sh.

## Change Username keyboard

The virtual keyboard is **not yet included** in BUILD010. The current NextOS runtime source has a keyboard renderer, but its input-state functions are no-op stubs. Making text entry work requires rebuilding the native scaryteacher3d-nextos runtime, not changing the TouchBridge configuration. See docs/KEYBOARD_RUNTIME_STATUS.md.

## CI

The workflow validates the owner profile and installer scripts, runs the existing C++ helper tests, and packages the BUILD010 profile installer. The helper binary is not started by the BUILD010 installer.
