DARKZ APEX RACER — Rust input test kit

Install from EmulationStation/SSH after extracting the package:
  sh install-rust-input.sh

Installed path:
  /roms/ports/apexracer/controls/darkz-apex-input-rust/

Safe first checks:
  sh run-rust-input.sh --probe
  sh run-rust-input.sh --uinput-probe
  sh run-rust-input.sh --capture 15

Kernel uinput test (CLOSE APEX RACER FIRST):
  sh run-rust-input.sh --uinput-self-test

Start the input bridge (manual test only):
  sh run-rust-input.sh

This is deliberately not wired into the existing Apex launcher yet. Do not run the Rust bridge and BUILD010 native click mapping together during gameplay because they can trigger the same UI action twice. For Unity testing, start Rust before the game so SDL can enumerate the virtual devices, and disable the old click mapping for that test session. BUILD010 and the current game launcher remain untouched by the installer. The visual keyboard header is a NextOS GLES render-loop integration hook; the prebuilt proprietary runtime is not patched by this package.

Rollback:
  sh remove-rust-input.sh

The installer does not delete game data, saves, assets, or the BUILD010 profile.
