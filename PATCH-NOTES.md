## BBC Mods v0.7.6 + BBC Mod Manager v0.3.8 — Patch Notes

### NEW — VISF (VI Sex Framework) v0.1.0 — Work In Progress (`bbc_mods.dll` + 2 Animation Packs)
- **Standalone repository:** **[github.com/fxceless/VISF](https://github.com/fxceless/VISF)**
- **Work In Progress (WIP):** Opt-in (off by default) under **BBC Mod Manager → Mods → VISF — VI Sex Framework (WIP)** and **Pause Menu → Mod Settings → Intimacy**. More partners, scenes, animations, and options will be added in future updates.
- **⚠️ Multi-Mod Compatibility Warning:** Because VISF is currently a WIP, **having other mods enabled alongside VISF may potentially cause bugs or conflicts**. If you run into issues, disable other mods while using VISF (or try the standalone VISF-only package at **[fxceless/VISF Releases](https://github.com/fxceless/VISF/releases)**).
- **What's Included in v0.1.0 (WIP):**
  - **Mandy — *Pipework* (`COM_KBOS_NEIGHB`) Mission Hook:** Native in-game choice modal to stay with Mandy after fixing her sink instead of Jason rejecting her.
  - **Mandy — Native Contacts & WhatUp! Bootycall (Post-Pipework Free-Roam):** Unlocks automatically after *Pipework* while playing as Jason (hidden on pre-Pipework saves). Text Mandy natively in WhatUp! to either pick her up outside her Key Lento house (Mode A — she joins Jason's native `CPedGroup`, boards cars, and rides home) or have her walk right up to Jason's crib (Mode B — ~5 s walk up the stairs). At any safehouse on foot near Mandy, press **`Y` / `E`** (*Spend Time With Mandy*) or **`X` / `G`** (*Send Mandy Home*); prompts hide automatically while inside vehicles so `Y` always exits cars cleanly.
  - **19 Paired Positions Included Automatically:** Bundles `mods/intimacy/packs/mandy_bedroom_core` (11 positions) and `mods/intimacy/packs/billyy_extended` (8 positions) directly in `bbc-mods-universal-0.7.6.zip`, with smooth cross-fades, breast & booty spring-damper physics, dynamic facial expressions, native GTA 6 VOFX voice audio, and orbit/POV scene camera.
- **Mandy Complete Body Setup (Areolas + Nipples + Skin-Tone-Matched Vagina):**
  - **Skin-tone-matched vagina (`0x1EE1_EFB2`) & nipples (`0x768F_20FB`):** Equipped **automatically at runtime** by VISF during scenes (zero game-file edits needed for her vagina) and restored cleanly on exit.
  - **Matching rosy-tan chest areolas:** Click **Apply Mandy Areola Patch** right on the **VISF** tab (or **Undress, Character Swap & Wardrobe** tab) in **BBC Mod Manager v0.3.8**, or run standalone **`Mandy-Areola-Patcher.exe`**. Automatically backs up `data\ttdb\peds\ttdb_peds_1_3.ttpf` (`ttdb_peds_1_3.ttpf.bbc-orig`) with 1-click Restore anytime.

### BBC Mod Manager v0.3.8 (`BBC-Mod-Manager.exe`)
- Added **VISF — VI Sex Framework (WIP)** tab with master toggle (off by default), all VISF sub-toggles, prominent WIP & multi-mod compatibility notice, and the **1-click Mandy Skin & Areola Texture Patch** card right on the VISF tab.
- Automatically installs both bundled VISF `.panim` animation packs (`mods\intimacy\packs\`) when installing/updating the universal mod package.
- Updated built-in mod catalog to **v0.7.6**.

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Wardrobe** v1.0.1 (`bbc_mods.dll`) + **Mandy Skin & Areola Texture Patcher**
- **Classic Mode** v0.2.1 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)
- **VISF — VI Sex Framework (WIP)** v0.1.0 (`bbc_mods.dll` + 19 bundled `.panim` animations, opt-in)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, Mandy Skin & Areola Texture Patcher, LARP updater & auto-updater (recommended).
- **`Mandy-Areola-Patcher.exe`** — Standalone 1-click Mandy Skin & Areola Texture Patcher.
- **`bbc-mods-universal-0.7.6.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, `mods/intimacy/packs/*`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
