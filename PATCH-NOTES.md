## BBC Mods v0.7.7 + BBC Mod Manager v0.3.9 — Patch Notes

### Undress, Character Swap & Wardrobe v1.0.2 (`bbc_mods.dll`)
- **Fixed Mandy & Vicki skin-tone-matched genitals (zero seam, exact body skin match):**
  - **Mandy** now equips her exact lower-body diffuse genitals piece (**`0x1EE1_EFB2`**, `packs.rpf@3a60010`, diffuse `0x02c1b0930d8c1f3f` = byte-for-byte match to Mandy's `bodylowers`) instead of Lucia's darker `0x5BA5_864B`.
  - **Vicki** now equips her exact bespoke lower-body diffuse genitals piece (**`0x0D0F_4C0D`**, `packs.rpf@42a1010`, diffuse `0x58bbf89c48a2b1f6` = byte-for-byte match to Vicki's `bodylowers`).
  - **Lucia** continues to wear her own `0x5BA5_864B` untouched.
- **Root-cause engine fix (`req_add` genitals token whitelist):** GTA 6's clothing composer (`0x141D8E120`) rejects any non-protagonist genitals piece whose `0x92f4b557` token isn't registered in the engine's global whitelist (`0x1478A94E0`, where Rockstar only hardcoded Jason and Lucia). Undress now registers Mandy's and Vicki's tokens via the engine's own `0x142776A40` under the clothing lock before applying, and streams all looks of both packs so `0x1EE1_EFB2` and `0x0D0F_4C0D` attach cleanly on the first try with zero drops.
- **Vicki first-takeoff rebase fix:** Taking off Vicki's **Bottoms** or **Underwear** first (before Top/Bra) now also attaches Vicki's `0x0D0F_4C0D` genitals + `0x1058_A252` pubic hair as soon as her nude base rebase finishes.

### VISF — VI Sex Framework (WIP) v0.1.1 (`bbc_mods.dll` + 2 Animation Packs)
- **Standalone repository:** **[github.com/fxceless/VISF](https://github.com/fxceless/VISF)**
- **Fixed Mandy's skin-tone-matched vagina (`0x1EE1_EFB2`) actually rendering during VISF scenes:** Ported the exact same engine token whitelist registration (`0x143E49960` → `0x142776A40` under `RVA_CLOTH_LOCK`) into VISF's atomic undress path so `req_add` no longer silently drops Mandy's `0x1EE1_EFB2` mesh mid-scene.
- **⚠️ Multi-Mod Compatibility Warning (WIP):** VISF is still a Work In Progress — **having other mods enabled alongside VISF may potentially cause bugs or conflicts**. More partners, scenes, animations, and options will be added in future updates.

### BBC Mod Manager v0.3.9 (`BBC-Mod-Manager.exe`)
- Updated built-in mod catalog to **v0.7.7** (`Undress, Character Swap & Wardrobe v1.0.2`, `VISF v0.1.1`).

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Wardrobe** v1.0.2 (`bbc_mods.dll`) + **Mandy Skin & Areola Texture Patcher**
- **Classic Mode** v0.2.1 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)
- **VISF — VI Sex Framework (WIP)** v0.1.1 (`bbc_mods.dll` + 19 bundled `.panim` animations, opt-in)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, Mandy Skin & Areola Texture Patcher, LARP updater & auto-updater (recommended).
- **`Mandy-Areola-Patcher.exe`** — Standalone 1-click Mandy Skin & Areola Texture Patcher.
- **`bbc-mods-universal-0.7.7.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, `mods/intimacy/packs/*`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
