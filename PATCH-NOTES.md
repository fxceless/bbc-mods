## BBC Mods v0.7.4 + BBC Mod Manager v0.3.6 — Patch Notes

### Bug Fixes — Undress, Character Swap & Wardrobe v1.0.1 (`bbc_mods.dll`)
- **Fixed `Hold & Release` (toggle) loadout wheel support:**
  - When **Pause Menu → Settings → Gameplay → Accessibility → Loadout** is set to **`Hold & Release`** instead of **`Hold`**, the **CLOTHES** tab no longer requires `LB` / `Tab` to stay physically held down.
  - Replaced `WHEEL_HELD`-only gating with live open-wheel detection (`WeaponWheelRoot._focusedIndex` + native `HUD_QUICK_SELECT` state), fixing the 400 ms auto-exit timeout, tab entry, and live checkmark/prompt redraws while the wheel stays open hands-free.
  - Also handles worker-thread migration for pending redraws and controller/KB+M pad handoff while the wheel stays open.
- **Fixed taking off / putting on clothing with `A` / `Cross` / `Enter`:**
  - Wired `PAD_BTN_A` (`INPUT_HUD_QUICK_SELECT_QUICK_USE_RDOWN` — GTA 6's native in-wheel **Take Off / Put On** prompt button on Xbox `A`, PlayStation `Cross`, and keyboard `Enter`) alongside D-pad Down / Down Arrow, swallowing the button press cleanly while on **CLOTHES** so pieces toggle live with immediate checkmark and prompt updates.
- **Fixed `RB` / `Q` tab cycling out of and back into the `CLOTHES` tab:**
  - Pressing `RB` / `Q` while on **CLOTHES** now releases `HUD_QUICK_SELECT` event swallowing cleanly so the game switches **CLOTHES → WEAPONS → ITEMS → CLOTHES** instead of getting stuck on **CLOTHES**.
- **Prevented accidental double-toggle or cancel-toggle on wheel close:**
  - Closing the wheel (pressing `LB` in **Hold & Release** or releasing `LB` in **Hold**) after already toggling the focused piece with `A` no longer toggles that piece back; pressing `B` (Cancel) dismisses the wheel without toggling the hovered slot.
  - Hovering a slot and closing the wheel directly without pressing `A` continues to toggle it as before.

### BBC Mod Manager v0.3.6 (`BBC-Mod-Manager.exe`)
- Updated built-in mod catalog to **v0.7.4** (**Undress, Character Swap & Wardrobe v1.0.1**) with cleaned-up description and updated `Hold & Release` / `A` control documentation.
- Includes all previous **v0.3.5** features (**Reset karma & relationship to positive max** & **Steal any car** switches, 1-click LARP updates preserving settings/saves/cache, and focus-guarded controller navigation).

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Wardrobe** v1.0.1 (`bbc_mods.dll`)
- **Classic Mode** v0.2.1 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, LARP updater & auto-updater (recommended).
- **`bbc-mods-universal-0.7.4.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
