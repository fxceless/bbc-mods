## BBC Mods v0.7.8 + BBC Mod Manager v0.3.10 — Patch Notes

### VISF — VI Sex Framework (WIP) v0.1.2 (`bbc_mods.dll` + 2 Animation Packs)
- **Standalone repository:** **[github.com/fxceless/VISF](https://github.com/fxceless/VISF)**
- **Fixed keyboard/mouse & custom `controls.ini` activation on Mandy's native safehouse prompts (*Spend Time With Mandy* / *Send Mandy Home*):**
  - Replaced hardcoded `E` / `G` and raw XInput polling with native reading of each registered `CUiPrompt`'s own `CStandardPromptMode` (`[prompt + 0xC40]`, pressed bit `+0x10` bit 0 & progress `+0x14`) updated directly by GTA 6's `CControl`.
  - Pressing whatever keycap or button GTA 6 displays on screen (e.g. `F` / `E`, `B` / `MOUSE3`, custom `controls.ini`, default keyboard, Xbox `Y`/`X`, or PlayStation DualSense) now triggers natively, with a release-armed latch so exiting a car never accidentally fires the prompt.
- **Live-verified Mandy skin-tone-matched vagina (`0x1EE1_EFB2`):** Confirmed in live runtime logs (`fem_gen=true(item=0x1ee1efb2)`, nipples + areolas attached, zero drops, clean outfit restore on exit).
- **⚠️ Multi-Mod Compatibility Warning (WIP):** VISF is still a Work In Progress — **having other mods enabled alongside VISF may potentially cause bugs or conflicts**. More partners, scenes, animations, and options will be added in future updates.

### Undress, Character Swap & Wardrobe v1.0.2 (`bbc_mods.dll`)
- Includes the verified **Mandy (`0x1EE1_EFB2`) & Vicki (`0x0D0F_4C0D`) skin-tone-matched genitals + engine token whitelist fix** and Vicki first-takeoff rebase fix from v0.7.7.

### BBC Mod Manager v0.3.10 (`BBC-Mod-Manager.exe`)
- Updated built-in mod catalog to **v0.7.8** (`VISF v0.1.2`, `Undress, Character Swap & Wardrobe v1.0.2`).

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Wardrobe** v1.0.2 (`bbc_mods.dll`) + **Mandy Skin & Areola Texture Patcher**
- **Classic Mode** v0.2.1 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)
- **VISF — VI Sex Framework (WIP)** v0.1.2 (`bbc_mods.dll` + 19 bundled `.panim` animations, opt-in)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, Mandy Skin & Areola Texture Patcher, LARP updater & auto-updater (recommended).
- **`Mandy-Areola-Patcher.exe`** — Standalone 1-click Mandy Skin & Areola Texture Patcher.
- **`bbc-mods-universal-0.7.8.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, `mods/intimacy/packs/*`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
