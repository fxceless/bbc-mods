# bbc-mods

In-game pause-menu **Mod Settings**, gameplay mods, a universal DLL mod loader, and **BBC Mod Manager** for **[LarpCity (LARP)](https://github.com/larpcity/larp/releases)**.

## Included Mods

| Module | What it does |
| --- | --- |
| **Mod Settings** (`src/pause_entries.rs`, `src/native_screen.rs`, `src/switches.rs`) | Adds a native **Mod Settings** entry to the pause menu (ESC), directly below **Settings**. Every installed mod gets its own tab with toggles and choices, controller and keyboard support, instant live changes (no restart), and persistence in `mods.ini`. |
| **Custom Radio & Free Spotify** (`mods/custom-radio`) | Adds native **Spotify**, **YouTube**, and **Local Music / Web Stream** stations straight into GTA 6's Radio Wheel with custom 128×128 icons, live song & artist display, car-radio loudness calibration, and dynamic ducking during phone calls, dialogue, and cutscenes. Works with **Free Spotify** (`open.spotify.com` or Desktop app), YouTube playlists/videos, and local MP3/WAV/FLAC/M4A/OGG folders. Includes the noob-friendly **`Edit-Radio-Stations.cmd`** GUI Station Editor (also launchable with 1 click inside BBC Mod Manager). |
| **Classic Mode** (`mods/classic-mode`) | Play it the old-school way. Four independent switches in **Mod Settings**: **Free combat** (guns work everywhere — no-weapon areas, calm zones, and protected targets no longer stop you), **Kill essential characters**, **Kill mission allies**, and **Free karma** (no negative reputation or relationship changes). |
| **First Person** (`mods/first-person`) | First-person camera on foot and in vehicles as camera view 4 of the game's own camera selector (hold D-pad down + X, or keyboard Z / Down arrow + Space), or press **F4** directly. Stays on while aiming, shooting, and entering/exiting vehicles. |

This repository contains no game files, assets, or executable code from the game. Every module verifies the target function bytes before patching anything and cleanly skips if bytes do not match.

---

## Launcher Support: LarpCity (LARP)

Mods are loaded via a **universal, version-independent DLL loader** (`bin\xinput1_4.dll` + `bin\bbc_mods.dll`):

- **Never replaces or modifies `bin\larp.exe`** — you keep the official stock executable straight from **[larpcity/larp releases](https://github.com/larpcity/larp/releases)**.
- **Works across LARP updates** (`v1.2.2`, `v1.2.3`, `v1.2.4`, `v1.2.5+`, both **NVIDIA** and **AMD** builds) without waiting for a launcher rebuild.
- **Supports extra drop-in DLL plugins** in `<LARP folder>\mods\*.dll` exporting `extern "C" fn bbc_mod_init(base: usize, tls_index: u32)`.

---

## The Easy Way: BBC Mod Manager (No Building Needed)

1. Open **[Releases](../../releases)** and download **`BBC-Mod-Manager.exe`** from the latest release.
2. Run it. *(If Windows SmartScreen warns because the exe is unsigned, click **More info → Run anyway**.)*
3. **Install** tab, Step 1: Click **Browse** and pick your **LARP** folder (the folder containing `bin\larp.exe` and `BUILD.txt`). No LARP yet? Click **Get LARP**.
   - When a newer upstream release is out on **[larpcity/larp](https://github.com/larpcity/larp/releases)**, Step 1 shows an **Update to vX.Y.Z** button that updates LARP in place while keeping your mods, `mods.ini`, saves (`data\`), and shader cache (`cache\`) intact.
4. Step 2: Click **Install**. The manager downloads the universal mod package (`bbc-mods-universal-*.zip`), verifies its SHA-256 checksum, and installs `bin\xinput1_4.dll` and `bin\bbc_mods.dll`.
5. **Mods** tab: Toggle the mods you want and click **Play**. You can also toggle them live in-game under **Pause Menu → Mod Settings**.

- **Automatic updates**: On launch, BBC Mod Manager checks `fxceless/bbc-mods` for newer mod packs (toggleable under **Settings → Updates → Auto-update mods**) and notifies you if a newer `BBC-Mod-Manager.exe` is out (1-click self-update).
- **Undo anytime**: Click **Restore** on Step 4 to cleanly remove `bin\xinput1_4.dll` and `bin\bbc_mods.dll`. Your `mods.ini` stays saved.
- **Controls**: Mouse, keyboard (`↑`/`↓`/`←`/`→`, `Enter`, `Esc`, `Q`/`E` for tabs, `P` to play), or controller (D-pad / stick, `A`/`B`, `LB`/`RB`, `Start`).
- **Requirements**: Windows 10 or 11 (WebView2 runtime, pre-installed on Windows 11). Needs no administrator rights and modifies nothing outside your LARP folder.

---

## Building from Source

Requires Rust stable (MSVC toolchain) on Windows:

```powershell
# 1. Universal xinput1_4.dll proxy & mod loader -> loader/target/release/xinput1_4.dll
cargo build --release --manifest-path loader/Cargo.toml

# 2. Standalone mod payload DLL -> payload/target/release/bbc_mods.dll
cargo build --release --manifest-path payload/Cargo.toml

# 3. Custom Radio & Free Spotify plugin -> mods/custom-radio/target/release/custom_radio.dll
cargo build --release --manifest-path mods/custom-radio/Cargo.toml

# 4. BBC Mod Manager -> manager/target/release/bbc-mod-manager.exe
cargo build --release --manifest-path manager/Cargo.toml
```

To package a release zip and update `manager/catalog.json`:

```powershell
python tools/make-release.py `
  --universal `
  --loader loader/target/release/xinput1_4.dll `
  --payload payload/target/release/bbc_mods.dll `
  --plugin mods/custom-radio/target/release/custom_radio.dll `
  --radio-tools mods/custom-radio/tools `
  --manager manager/target/release/bbc-mod-manager.exe `
  --manager-version 0.3.0 `
  --version 0.6.0 `
  --out dist
```

Automated builds and GitHub Releases are configured in [`.github/workflows/release.yml`](.github/workflows/release.yml) and [`.github/workflows/ci.yml`](.github/workflows/ci.yml).

---

## The Settings File (`mods.ini`)

Mod Settings saves its choices to `mods.ini` in your LARP root folder (the folder above `bin\larp.exe`; override with `BBC_MODS_INI`). You can edit it while the game is closed:

```ini
; Mod Settings (pause menu > Mod Settings). 1 = on, 0 = off. Written by the game.

; Classic Mode
classic_mode.free_combat = 1
classic_mode.free_karma = 1

; First Person
first_person.enabled = 1
```

### Environment Variables

| Variable | Effect |
| --- | --- |
| `BBC_PAUSE_ENTRIES=0` | Leaves the pause menu untouched (no new entries). |
| `BBC_MODS_INI=<path>` | Custom path for `mods.ini`. |

---

## Writing a Mod

Any mod that registers switches or choices gets its own tab in **Mod Settings**:

```rust
use std::sync::atomic::{AtomicBool, Ordering};
use bbc_mods::switches::{register, Switch};

static ON: AtomicBool = AtomicBool::new(false);

pub fn install(base: usize) {
    // ... verify bytes and place hooks ...
    register(Switch {
        group: "My Mod",                 // tab name in Mod Settings
        key: "my_mod.on",                // unique mods.ini key
        label: "Enabled",
        help: "What this switch does, in one line.",
        get: || ON.load(Ordering::Acquire),
        set: |on| ON.store(on, Ordering::Release),
    });
}
```

`register` immediately applies the saved `mods.ini` value so the mod starts in the exact state the player left it.

To distribute a standalone plugin DLL that works with the universal loader, compile a `cdylib` exporting:

```rust
#[unsafe(no_mangle)]
pub extern "C" fn bbc_mod_init(base: usize, tls_index: u32) {
    // Runs on the title's main thread right before the title's entry point executes.
}
```

and drop the `.dll` into `<LARP folder>\mods\`.

---

## How It Works (Short Version)

- **`loader/` (`xinput1_4.dll`)**: Forwards all XInput calls to `<System32>\xinput1_4.dll` and swaps only the host `larp.exe` IAT slot for `LoadLibraryExW` to detect the mapped title image, capture its static TLS index before redirection, and arm a one-shot entry trampoline that loads `bin\bbc_mods.dll` (and `mods\*.dll`) right before the title executes its first instruction.
- **`src/pause_entries.rs` & `src/native_screen.rs`**: Clones the stock Settings pause entry with the title's own widget clone routine (safely clearing shared lists to prevent double-frees), detects focus when launched, and populates native tabs, toggles, and choice sliders directly from registered mods.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
