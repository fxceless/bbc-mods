# bbc-mods

In-game menus and pick-your-own gameplay mods, written as drop-in Rust modules for a Windows
compatibility layer (a launcher that maps the executable and runs it on PC).

What you get:

| Module | What it does |
| --- | --- |
| **Pause entries** (`src/pause_entries.rs`) | Adds **PC Port Settings** and **Mod Settings** to the pause menu (ESC), directly below **Settings**. |
| **Native settings screen** (`src/native_screen.rs`) | Both entries open the executable's *own* Settings screen (the same one its Settings entry opens), with real tabs, sliders and toggles, controller and keyboard, and changes take effect immediately with no restart. |
| **Mod switches** (`src/switches.rs`) | The contents of **Mod Settings**: every installed mod gets its own tab of on/off switches. Your choices are saved to `mods.ini` and come back at the next start. |
| **Settings bridge** (`src/settings.rs`) | The contents of **PC Port Settings**: your launcher's own settings (graphics, upscaler, frame rate, …), shown as native rows. |
| **Gameplay mods** | Free combat, kill essential characters, kill mission allies, free karma: each is its **own** module, so you install only the ones you want. *(Arriving in the next update.)* |

This repository contains no game files, assets or executable code from the game. Every module
checks the bytes of each function it patches before touching anything, and does nothing on an
executable it was not written for (it logs a warning instead).

---

## Option 1: Ready-made download (no programming needed)

1. Open the **[Releases](../../releases)** page and download the newest `bbc-mods-*.zip`.
2. Close the game if it is running.
3. Open the folder where your launcher is installed (the folder holding your launcher's `.exe`).
   **Make a backup copy of that `.exe` first** (for example rename it to `launcher-backup.exe`).
4. Extract the zip **into that same folder** and allow it to replace the existing file.
5. Start the game the way you always do.
6. In game, press **ESC** (or **Menu** on a controller). Below **Settings** you now see
   **PC Port Settings** and **Mod Settings**.

To undo everything, put your backup `.exe` back.

> If the two entries do not appear: your executable version is not the one these mods were made
> for. Nothing was changed; the launcher's log says `pause entries: ... nothing installed`.

---

## Option 2: Build it into your own launcher (Rust)

### Step 1: Add the crate

Clone this repository next to your launcher's source and add it to the `Cargo.toml` of the crate
that starts the executable:

```toml
[dependencies]
bbc-mods = { path = "../bbc-mods" }
```

### Step 2: Install it before the executable starts

In your launcher's run routine, right after the executable is mapped and its imports are bound,
and **before** jumping to its entry point:

```rust
use std::sync::atomic::AtomicUsize;

// 1. Hand over your loader's inline-detour helper.
fn detour(target: usize, entry: &[u8], rip_rel: &[usize], hook: usize, orig: &AtomicUsize) -> Result<(), String> {
    unsafe { your_loader::detour(target, entry, rip_rel, hook, orig) }.map_err(|e| e.to_string())
}
bbc_mods::host::set_detour(detour);

// 2. (Optional) Hand over your launcher's own settings: this turns on "PC Port Settings".
bbc_mods::settings::set_provider(bbc_mods::settings::SettingsProvider {
    tabs: my_settings_as_tabs,   // fn() -> Vec<bbc_mods::settings::SettingsTab>
    set: my_settings_set,        // fn(tab: usize, row: usize, value_index: usize)
});

// 3. Install your mods (each registers its switches; see "Writing a mod" below), then:
bbc_mods::pause_entries::install(image_base);
```

* **PC Port Settings** only appears when you gave a settings provider.
* **Mod Settings** only appears when at least one mod registered a switch.

### Step 3: Build

```powershell
cargo build --release
```

> **Important:** build with the **same C++ compiler version** your launcher's official release
> was built with (if your launcher compiles any C++ through `build.rs`). A different compiler
> version can change how textures are handled and make the picture blocky. On Windows, open the
> matching *x64 Native Tools Command Prompt for Visual Studio* and run `cargo build --release`
> from there.

---

## The settings file (`mods.ini`)

Mod Settings saves its switches to `mods.ini` in the folder **above** the launcher's `.exe`
(set `BBC_MODS_INI` to a full path to keep it somewhere else). You can edit it by hand while the
game is closed:

```ini
; Mod Settings (pause menu > Mod Settings). 1 = on, 0 = off. Written by the game.

; Free Combat
free_combat.on = 1
```

## Environment switches

| Variable | Effect |
| --- | --- |
| `BBC_PAUSE_ENTRIES=0` | Leaves the pause menu alone (no new entries). |
| `BBC_MODS_INI=<path>` | Where Mod Settings keeps its choices. |

---

## Writing a mod

A mod is any code that registers one or more switches; it gets its own tab in **Mod Settings**:

```rust
use std::sync::atomic::{AtomicBool, Ordering};
use bbc_mods::switches::{register, Switch};

static ON: AtomicBool = AtomicBool::new(false);

pub fn install(base: usize) {
    // ... check and place your hooks here ...
    register(Switch {
        group: "My Mod",                 // the tab's name
        key: "my_mod.on",                // unique; also its mods.ini key
        label: "Enabled",
        help: "What this switch does, in one line.",
        get: || ON.load(Ordering::Acquire),
        set: |on| ON.store(on, Ordering::Release),   // react at once: no restart
    });
}
```

`register` applies the saved `mods.ini` value right away, so your mod starts in the state the
player left it.

---

## How it works (short version)

* Each new entry is a **clone of the stock Settings entry**, made with the executable's own widget
  clone routine. Before the clone is inserted, every pointer it could share with the original is
  checked: shared lists are given back empty in the clone (otherwise the pause page would free
  them twice when it closes), and a clone that would share anything else is thrown away.
* Which entry was pressed is read from the menu's own focus record at the moment it launches the
  Settings screen.
* The Settings screen is then filled with our tabs and rows, built from the executable's own
  slider and toggle items, and every change goes straight to the provider or mod switch.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
