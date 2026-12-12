## BBC Mods v0.7.10 + BBC Mod Manager v0.3.12 — Patch Notes

### Full VODKA Compatibility Layer Support (v0.6.3+) — All Mods Verified!
- **All BBC Mods & VISF now work seamlessly on both [LarpCity (LARP)](https://github.com/larpcity/larp/releases) AND [VODKA](https://github.com/skuza-oss/vodka/releases) v0.6.3+:**
  - Verified live in-game on VODKA v0.6.3: **Custom Radio & Free Spotify**, **Classic Mode**, **Undress / Character Swap / Wardrobe**, **First Person**, **Mod Settings**, and **VISF (VI Sex Framework)**.
  - **BBC Mod Manager v0.3.12** now natively detects VODKA flat-layout folders (`vodka.exe` + `vodka-launcher.exe`), reads VODKA versions from `CHANGELOG.md`, installs `xinput1_4.dll`, `bbc_mods.dll`, `mods\custom_radio.dll`, and `mods\intimacy\packs\*` cleanly without touching `vodka.exe`, stays intact across VODKA's built-in updater, auto-detects `gameDir` from `launcher-config.json` for the 1-click Mandy Areola Patcher, and launches **`vodka-launcher.exe`** seamlessly via **Open VODKA** (never offers to overwrite VODKA with LARP updates).
  - Updated `xinput1_4.dll` (`bbc_loader_active` export + GUI launcher guard skipping `vodka-launcher.exe`), added self-bootstrapping fallback in `bbc_mods.dll`, and updated flat-layout paths across `mods.ini`, `custom-radios\`, `character-swap.ini`, and `logs\`.

### VISF — VI Sex Framework (WIP) v0.1.4 (`bbc_mods.dll` + 2 Animation Packs)
- **Standalone repository:** **[github.com/fxceless/VISF](https://github.com/fxceless/VISF)**
- **Fixed Mandy's broken / mismatched nipple texture during scenes (fixes #10):**
  - Switched Mandy's chest piece in `mods/intimacy/src/undress.rs` from Vicki's pale 3-piece chest (`0xC4F3_ABEA`) to Mandy's own tone-matched `fr1` nipple mesh (`0x768F_20FB`, sharing diffuse `27d85c83d55837f1` with Mandy's `bodyuppers` and `Mandy-Areola-Patcher`).
  - Blends seamlessly on both **LARP** and **VODKA** — anyone who already ran `Mandy-Areola-Patcher.exe` does **not** need to re-run it.
- **Fixed VODKA raw mouse aiming conflict:**
  - Added a non-invasive `GetRawInputData` host IAT tap in `mods/intimacy/src/mouse.rs` when the host runner (`vodka.exe`) already owns raw mouse input, so VISF orbit camera mouse look shares raw mouse deltas cleanly without stealing aiming from VODKA.
- **⚠️ Multi-Mod Compatibility Warning (WIP):** VISF is still a Work In Progress — **having other mods enabled alongside VISF may potentially cause bugs or conflicts**.

### Custom Radio & Free Spotify v0.2.3 (`custom_radio.dll`)
- **Controller RB Chords (PR #6 by @Dedwait):** Control custom radio anytime without opening the Radio Wheel — hold **`RB` + D-Pad Right** (Next Track), **`RB` + D-Pad Left** (Previous Track), **`RB` + D-Pad Down** (Play/Pause), **`RB` + `R3`** (Cycle Volume).
- **Spotify Live Album Art on the Radio Wheel (PR #6 + polish):**
  - Displays the currently playing track's album cover in an anti-aliased rounded frame with a miniature green Spotify badge in the bottom-right corner while Spotify is tuned, and reverts cleanly to the full green Spotify logo whenever any other station is tuned.
  - Supports both color and black-and-white album covers while rejecting Spotify's plain placeholder mark, fixes WIC straight-RGBA decoding, and clears pending/stale cover state cleanly on track changes.

### Classic Mode v0.2.2 (`bbc_mods.dll`)
- **Removed leftover duplicate `Reset relationship & karma` (`1 / 2`) slider row** from **Pause Menu → Mod Settings → Classic Mode**, leaving the working **`Reset karma & relationship to positive max`** On/Off toggle.

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.3 (`custom_radio.dll`)
- **Undress, Character Swap & Wardrobe** v1.0.2 (`bbc_mods.dll`) + **Mandy Skin & Areola Texture Patcher**
- **Classic Mode** v0.2.2 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)
- **VISF — VI Sex Framework (WIP)** v0.1.4 (`bbc_mods.dll` + 19 bundled `.panim` animations, opt-in)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, Mandy Skin & Areola Texture Patcher, LARP & VODKA support, LARP updater & auto-updater (recommended).
- **`Mandy-Areola-Patcher.exe`** — Standalone 1-click Mandy Skin & Areola Texture Patcher.
- **`bbc-mods-universal-0.7.10.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, `mods/intimacy/packs/*`, Custom Radio tools, and `PATCH-NOTES.txt`) for LARP v1.2.2+ and VODKA v0.6.3+.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
