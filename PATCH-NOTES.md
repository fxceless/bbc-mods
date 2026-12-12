## BBC Mods v0.7.9 + BBC Mod Manager v0.3.11 — Patch Notes

### VISF — VI Sex Framework (WIP) v0.1.3 (`bbc_mods.dll` + 2 Animation Packs)
- **Standalone repository:** **[github.com/fxceless/VISF](https://github.com/fxceless/VISF)**
- **Gamepad & Keyboard Whole-Scene Positioning (fixes #8):**
  - Move, raise/lower, and rotate both actors together cleanly out of furniture/walls during any scene:
    - **Controller:** Hold **`RB` + Left Stick** (move Left / Right / Forward / Back, camera-relative), **`RB` + Right Stick Up/Down** or **D-Pad Up/Down** (move Up / Down), **`RB` + Right Stick Left/Right** or **D-Pad Left/Right** (rotate), **`RB` + `L3`/`R3`** (reset).
    - **Keyboard:** `Numpad 0` cycles `Whole Scene (Both)` / `Partner (Mandy)` / `Player (Jason)` (`Shift + Numpad` always moves whole scene), `Numpad 4/6/8/2/7/9` move, `Numpad /` & `*` rotate, `Numpad 5` resets.
  - Preserves your moved position across stage/pack switches and keeps Orbit camera steady in world space while rotating.
- **Hide In-Scene UI / Status Notifications toggle (fixes #9):**
  - Added **`Scene Status Notifications`** (`intimacy.scene_toasts`, default ON) in **Pause Menu → Mod Settings → Intimacy** and **BBC Mod Manager** — turn OFF to remove all camera/POV/stage/speed/outfit popups during scenes.
- **Pack Discovery & T-Pose Safeguard:**
  - Expanded `.panim` pack lookup to support both standard (`bin\larp.exe`) and flat (`larp.exe` in root) folder layouts plus DLL-relative `mods\intimacy\packs\` paths, skipping empty folders.
  - Removed the broken 5-bone T-pose placeholder fallback — missing animation packs now log the exact expected path and show a clear notification instead of T-posing.
- **⚠️ Multi-Mod Compatibility Warning (WIP):** VISF is still a Work In Progress — **having other mods enabled alongside VISF may potentially cause bugs or conflicts**. More partners, scenes, animations, and options will be added in future updates.

### BBC Mod Manager v0.3.11 (`BBC-Mod-Manager.exe`)
- **Missing VISF Animation Pack Verification:** `detect_install()` now checks that `mods\intimacy\packs\mandy_bedroom_core\pack.json` and `billyy_extended\pack.json` exist on disk, flagging incomplete installs as `(missing animation packs)` so 1-click Install/Update repairs them automatically.
- Updated built-in mod catalog to **v0.7.9** (`VISF v0.1.3` with `Scene Status Notifications` toggle).

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Wardrobe** v1.0.2 (`bbc_mods.dll`) + **Mandy Skin & Areola Texture Patcher**
- **Classic Mode** v0.2.1 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)
- **VISF — VI Sex Framework (WIP)** v0.1.3 (`bbc_mods.dll` + 19 bundled `.panim` animations, opt-in)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, Mandy Skin & Areola Texture Patcher, LARP updater & auto-updater (recommended).
- **`Mandy-Areola-Patcher.exe`** — Standalone 1-click Mandy Skin & Areola Texture Patcher.
- **`bbc-mods-universal-0.7.9.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, `mods/intimacy/packs/*`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
