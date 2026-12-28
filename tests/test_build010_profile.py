from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
profile = (ROOT / "config/NEXTOSCONTROLLERS.gptk").read_text(encoding="utf-8")
installer = (ROOT / "packaging/install-build010.sh").read_text(encoding="utf-8")
rollback = (ROOT / "packaging/restore-build010.sh").read_text(encoding="utf-8")
docs = (ROOT / "docs/BUILD010_NATIVE_MENU_CLICK.md").read_text(encoding="utf-8")
keyboard = (ROOT / "docs/KEYBOARD_RUNTIME_STATUS.md").read_text(encoding="utf-8")

assert "format = NEXTOS_CONTROLLERS/4" in profile
assert "port = partyhard" in profile
base = profile.split("[base]", 1)[1].split("[override.menu]", 1)[0]
menu = profile.split("[override.menu]", 1)[1].split("[stick.left]", 1)[0]
assert "A = native" in base and "B = native" in base
assert "A = action:partyhard.click" in menu
assert "stick.right.vector = action:partyhard.cursor" in menu
assert "R3 = action:" not in profile
assert "B = action:partyhard.click" not in menu
assert "APEX_ENABLE_TOUCHBRIDGE=0" in installer
assert "ST_CURSOR=1" in installer and "ST_CURSOR_HIDE=3.0" in installer
assert "mv -f" in installer and "cp -p" in installer
assert "pre-build010-20261228.bak" in installer
assert "pre-build010-20261228.bak" in rollback and "mv -f" in rollback
assert "does not yet deliver the virtual keyboard" in docs
assert "no-op stubs" in keyboard
print("BUILD010 profile/package checks: PASS")
