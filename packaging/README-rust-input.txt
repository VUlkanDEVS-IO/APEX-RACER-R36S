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

This is deliberately not wired into the existing Apex launcher yet. BUILD010 native input and the current game launch remain untouched until the Rust bridge is validated on the actual R36S. The visual keyboard header is a NextOS GLES render-loop integration hook; the prebuilt proprietary runtime is not patched by this package.

Rollback:
  sh remove-rust-input.sh

The installer does not delete game data, saves, assets, or the BUILD010 profile.
