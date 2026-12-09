## BBC Mods v0.7.2 + BBC Mod Manager v0.3.4 — Patch Notes

### Classic Mode v0.2.0 (`bbc_mods.dll`)
- **Steal Any Car (including neighborhood & locked cars) with Vanilla Mechanics:**
  - Removed neighborhood/calm-zone vehicle theft VolumeLock restrictions (`0x12`, `0x13`, `0x14`, `0x15`, `0x53`) and `CannotBreakIntoLockedVehicles` ped flags so neighborhood cars and normally un-stealable locked cars can be stolen.
  - Hard-locked vehicles (`CARLOCK_LOCKED`, `CARLOCK_LOCKOUT_PLAYER_ONLY`, `CARLOCK_CANNOT_ENTER`, and hard-locked individual doors) are converted to GTA 6's standard `CARLOCK_CAN_BE_BROKEN_INTO` (`7`), preserving **100% vanilla GTA 6 car stealing** (break-in, slim-jim, steal-vehicle minigame, missing key prompts, car alarms, and police alerts).
  - Added a dedicated **Steal any car** switch (`classic_mode.steal_any_car`) in both BBC Mod Manager and Pause Menu → Mod Settings → Classic Mode (also automatically active when **Free combat** is on).
- **Reset Relationship & Reputation / Karma to Positive Max:**
  - Added **Reset relationship & karma** live under **Pause Menu → Mod Settings → Classic Mode** (`classic_mode.reset_karma`).
  - Switch it to **Apply Positive / Max Now** to restore Jason & Lucia's Relationship score to `100/100` (clearing broken/permanent-lock flags and restoring both meters) and set reputation/Temperament across all characters to positive max (clearing Irredeemable) on saves with bad reputation.

### Custom Radio & Free Spotify v0.2.2 (`custom_radio.dll`)
- **Fixed audio playing before entering the game:** Custom Radio, Spotify, and local media stations now stay paused until the player is actually spawned in-world (no more audio starting on loading screens or menus).
- **Fixed background hotkey bleed:** Keyboard and controller radio hotkeys (`[`, `]`, `PgUp`, `PgDn`, `F6`, media keys) are now ignored while loading, paused, or when another app is in the foreground.

### BBC Mod Manager v0.3.4 (`BBC-Mod-Manager.exe`)
- **Preserves Build Folder Settings on LARP Updates:** 1-click **Update LARP** now preserves your existing `options.ini`, `controls.ini`, `data\7952987A\settings.ini`, `series-x.cmd`, `series-s.cmd`, `start.cmd`, saves, mods, custom radios, and shader cache, and smart-merges custom `$env:` lines / launch flags in `bin\launch.ps1` (backing up the previous script to `bbc-backup\launch.ps1.prev`).
- **Fixed Background Folder Spam While Playing:** Controller navigation in BBC Mod Manager now only responds when the manager window actually has OS focus, and all folder/editor/release openers check window focus — fixing the bug where playing GTA 6 with a controller (especially after turning Custom Radio off) repeatedly opened `custom-radios` / launcher Explorer windows in the background.
- **Added `Steal any car` switch** in the Mods tab under Classic Mode.

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Mandy/Vicki Wardrobe** v1.0.0 (`bbc_mods.dll`)
- **Classic Mode** v0.2.0 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, LARP updater & auto-updater (recommended).
- **`bbc-mods-universal-0.7.2.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
