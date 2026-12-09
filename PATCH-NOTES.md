## BBC Mods v0.7.3 + BBC Mod Manager v0.3.5 — Patch Notes

### Classic Mode v0.2.1 (`bbc_mods.dll`)
- **NEW — `Reset karma & relationship to positive max` switch in BBC Mod Manager & In-Game Mod Settings:**
  - Now available directly as a toggle under **BBC Mod Manager → Mods → Classic Mode** (`classic_mode.reset_karma_positive`) **and** in **Pause Menu → Mod Settings → Classic Mode**.
  - When enabled, automatically maxes Jason & Lucia's Relationship score (`100/100`, clearing broken/permanent-lock flags and restoring both meters) and resets all characters' Reputation/Temperament stats to positive max (clearing Irredeemable) on save load and live in-game.
  - Also keeps the live one-shot **Reset relationship & karma** status row in **Pause Menu → Mod Settings → Classic Mode** showing your current `Rel XX/100` score.
- **Steal Any Car (including neighborhood & locked cars) with Vanilla Mechanics:**
  - Removed neighborhood/calm-zone vehicle theft VolumeLock restrictions (`0x12`, `0x13`, `0x14`, `0x15`, `0x53`) and `CannotBreakIntoLockedVehicles` ped flags so neighborhood cars and normally un-stealable locked cars can be stolen.
  - Hard-locked vehicles (`CARLOCK_LOCKED`, `CARLOCK_LOCKOUT_PLAYER_ONLY`, `CARLOCK_CANNOT_ENTER`, and hard-locked individual doors) are converted to GTA 6's standard `CARLOCK_CAN_BE_BROKEN_INTO` (`7`), preserving **100% vanilla GTA 6 car stealing** (break-in, slim-jim, steal-vehicle minigame, missing key prompts, car alarms, and police alerts).
  - Dedicated **Steal any car** switch (`classic_mode.steal_any_car`) in BBC Mod Manager and Pause Menu → Mod Settings → Classic Mode (also automatically active when **Free combat** is on).

### Custom Radio & Free Spotify v0.2.2 (`custom_radio.dll`)
- **Fixed audio playing before entering the game:** Custom Radio, Spotify, and local media stations stay paused until the player is spawned in-world (no audio on loading screens or menus).
- **Fixed background hotkey bleed:** Keyboard and controller radio hotkeys (`[`, `]`, `PgUp`, `PgDn`, `F6`, media keys) are ignored while loading, paused, or when another app has OS focus.

### BBC Mod Manager v0.3.5 (`BBC-Mod-Manager.exe`)
- **Added `Reset karma & relationship to positive max` and `Steal any car` switches** directly under **Mods → Classic Mode**.
- **Preserves Build Folder Settings on LARP Updates:** 1-click **Update LARP** preserves existing `options.ini`, `controls.ini`, `data\7952987A\settings.ini`, `series-x.cmd`, `series-s.cmd`, `start.cmd`, saves, mods, custom radios, and shader cache, and smart-merges custom `$env:` / flags in `bin\launch.ps1`.
- **Fixed Background Folder Spam While Playing:** Controller navigation only responds when BBC Mod Manager has OS focus, and all folder/editor/release openers check window focus so playing GTA 6 with a controller never opens Explorer windows in the background.

### Included Mods
- **Mod Settings** v0.2.0 (`Pause Menu → Mod Settings`)
- **Custom Radio & Free Spotify** v0.2.2 (`custom_radio.dll`)
- **Undress, Character Swap & Mandy/Vicki Wardrobe** v1.0.0 (`bbc_mods.dll`)
- **Classic Mode** v0.2.1 (`bbc_mods.dll`)
- **First Person** v0.1.0 (`bbc_mods.dll`)

### Downloads
- **`BBC-Mod-Manager.exe`** — 1-click installer, mod switcher, LARP updater & auto-updater (recommended).
- **`bbc-mods-universal-0.7.3.zip`** — Universal DLL package (`bin/xinput1_4.dll`, `bin/bbc_mods.dll`, `bin/mods/custom_radio.dll`, Custom Radio tools, and `PATCH-NOTES.txt`) for any stock LARP v1.2.2+ release.
- **`PATCH-NOTES.txt`** — Full patch notes for this release.
- **`catalog.json`** — Update manifest used automatically by BBC Mod Manager.
