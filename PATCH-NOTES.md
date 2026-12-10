## BBC Mods v0.7.5 + BBC Mod Manager v0.3.7 — Patch Notes

### New — 1-Click Mandy Skin & Areola Texture Patcher (`BBC-Mod-Manager.exe` & `Mandy-Areola-Patcher.exe`)
- **Fixes Mandy's missing areolas when undressed or wearing open outfits:**
  - Stock GTA 6 ships Mandy's chest diffuse texture (`#988` inside `data\ttdb\peds\ttdb_peds_1_3.ttpf`) with smooth, unpainted skin over the chest area.
  - Added a pure-Rust procedural texture patcher that decodes only texture `#988`'s mipmaps, blends tone-matched rosy-tan areolas with natural feathered edges and subtle skin grain, re-encodes only the modified BC7 blocks, and rewrites `ttdb_peds_1_3.ttpf` in place in ~1 second.
  - **Zero copyrighted Rockstar game assets redistributed** — the patcher modifies your own local GTA 6 file procedurally.
  - **Safe & reversible:** verifies the exact stock chunk SHA-256 before patching, automatically saves a full backup at `data\ttdb\peds\ttdb_peds_1_3.ttpf.bbc-orig`, verifies the patched output hash before swapping it in, and provides **1-click Restore** back to stock at any time.
  - Leaves Lucia, Vicki, and all other textures/chunks byte-for-byte untouched.
  - Works universally across every LARP build and launcher (including stock LARP, CNF-Larp-Community, and AmericasLauncher).
- **Available in two ways:**
  1. **Inside BBC Mod Manager v0.3.7** — open **Mods → Undress, Character Swap & Wardrobe → Mandy Skin & Areola Texture Patch** and click **Apply Mandy Areola Patch** (auto-detects your GTA 6 folder from `game-dir.txt`, or lets you pick it once; full mouse, keyboard, and controller support).
  2. **Standalone `Mandy-Areola-Patcher.exe`** — double-click to auto-detect or pick your GTA 6 folder and patch/restore in one click (also supports CLI `--status`, `--patch`, `--restore`).

### BBC Mod Manager v0.3.7 (`BBC-Mod-Manager.exe`)
- Added **Mandy Skin & Areola Texture Patch** card + 1-click **Apply Mandy Areola Patch**, **Restore Original Texture**, and **Pick / Change GTA 6 Folder** buttons under **Mods → Undress, Character Swap & Wardrobe**.
- Updated built-in mod catalog to **v0.7.5**.
- Includes all previous **v0.3.6 / v0.7.4** fixes (`Hold & Release` loadout wheel support, `A` / `Cross` / `Enter` toggle in `CLOTHES` tab, `RB` / `Q` tab cycling fix, 1-click LARP updates preserving settings/saves/cache, and focus-guarded controller navigation).

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Wardrobe** v1.0.1 (`bbc_mods.dll`) + **Mandy Skin & Areola Texture Patcher**
- **Classic Mode** v0.2.1 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, Mandy Skin & Areola Texture Patcher, LARP updater & auto-updater (recommended).
- **`Mandy-Areola-Patcher.exe`** — Standalone 1-click Mandy Skin & Areola Texture Patcher (for players not using BBC Mod Manager).
- **`bbc-mods-universal-0.7.5.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
