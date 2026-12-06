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
| **Classic Mode** (`mods/classic-mode`, **separate download**) | Optional gameplay mod with four switches in its own **Mod Settings** tab: **Free combat** (guns work everywhere: no-weapon areas, calm zones and protected targets no longer stop you), **Kill essential characters** and **Kill mission allies** (both need Free combat on), **Free karma** (no negative reputation or relationship changes). |
| **First Person** (`mods/first-person`, **separate download**) | Optional gameplay mod: first-person camera on foot and in vehicles, as camera view 4 of the game's own camera change (hold D-pad down + X; keyboard Z or Down arrow + Space), or F4 directly. One switch in its own **Mod Settings** tab. |

This repository contains no game files, assets or executable code from the game. Every module
checks the bytes of each function it patches before touching anything, and does nothing on an
executable it was not written for (it logs a warning instead).

---

## Which launcher you need: BBC-CNF (or any CNF build)

The mods are made for **BBC-CNF** (the 30 fps build), and that is the default for everything here:
**[BBC-CNF releases](../../../BBC-CNF/releases)**. Install BBC-CNF first (its zip, `configure.cmd`, `start.cmd`),
play it once, then add the mods with the manager below.

Already playing another **CNF build**? The manager works there too: it puts BBC-CNF with the mods in place of
that build's launcher (keeping the launcher's file name, so your shortcut or `.bat` still works) together with
the shader files it needs, and keeps your originals in a backup that **Restore** puts back.

| Launcher | Works? |
| --- | --- |
| **BBC-CNF v1.0.0** | **Yes: tested. This is the one.** |
| Another CNF build (its launcher `.exe` beside a `shader-replace` folder) | Yes: it becomes BBC-CNF + mods (backed up first). |
| A launcher from another family (its release calls itself "Enhanced Fork") | **No.** The manager refuses it and points you to BBC-CNF. |
| AMD builds | **No:** the mod build is for NVIDIA cards. |

---

## The easy way: BBC Mod Manager (no building, no tools)

1. Open the **[Releases](../../releases)** page and download **`BBC-Mod-Manager.exe`** from the newest release.
2. Double-click it. Windows may say *"Windows protected your PC"* because the program is not signed:
   click **More info**, then **Run anyway**.
3. **Install** tab, step 1: click **Browse** and pick the **CNF** folder you play from (BBC-CNF's, with `start.cmd`
   and a `bin` folder inside, or another CNF build's). No BBC-CNF yet? The manager's **Get BBC-CNF** button opens its download page.
4. Step 2: click **Install**. The manager downloads the BBC-CNF build that has every mod inside (all
   switched off), checks it, copies your original files to a `bbc-backup` folder, and puts the new
   build in place. It takes about a minute.
5. **Mods** tab: switch on what you want. Press **Play** to start the game with your usual start file.
   In game you can change the same switches in the pause menu under **Mod Settings**.

To undo everything: **Install** tab, **Restore**. Your original files go back exactly as they were.

The manager works with the mouse, the keyboard (arrows, Enter, Esc, Q / E for tabs, P to play) or a
controller (D-pad, A / B, LB / RB, Start). It only downloads from this repository's releases, checks
every download's sha256 before it changes anything, needs no administrator rights and changes nothing
outside your launcher folder. Needs Windows 10 or 11 (with the WebView2 runtime, which Windows 11
already has). The mod build is made for **BBC-CNF v1.0.0**.

The manager's source is in [`manager/`](manager) (Rust + Tauri). Build it with `cargo build --release`
in that folder.

---

## Building it yourself

### Download

Open the **[Releases](../../releases)** page (the newest is at the top). You do not need git:

* **`bbc-mods-*.zip`**: the menus (PC Port Settings + Mod Settings). Everyone needs this one.
* **Mods**, each in its own zip; download only the ones you want:
  * **`classic-mode-*.zip`**: Classic Mode ([its own README](mods/classic-mode/README.md)).
  * **`first-person-*.zip`**: First Person ([its own README](mods/first-person/README.md)).

Install the menus with the steps below, then each mod with the steps in its own README.

What you need:

* your launcher's **source code** (the Rust workspace you build your launcher from);
* **Rust** (<https://rustup.rs>, default options);
* **Visual Studio 2022** with the *Desktop development with C++* workload, the **same version** your
  launcher's release was built with (see the note in Step 4).

---

## Install (step by step)

### Step 1: Unpack

Extract the zip so the `bbc-mods` folder sits **next to** your launcher's source folder:

```
my-stuff\
  my-launcher\      <- your launcher's source (has Cargo.toml in it)
  bbc-mods\         <- from the zip (has Cargo.toml, src\, README.md)
```

### Step 2: Add the crate

Open the `Cargo.toml` of the crate in your launcher that starts the executable (the one with the
run routine that maps it) and add this line under `[dependencies]` (fix the `../` count so the
path points at the `bbc-mods` folder):

```toml
[dependencies]
bbc-mods = { path = "../bbc-mods" }
```

### Step 3: Install it before the executable starts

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

// 3. Install any mods you downloaded (see each mod's README), then the menu entries:
bbc_mods::pause_entries::install(image_base);
```

* **PC Port Settings** only appears when you gave a settings provider.
* **Mod Settings** only appears when at least one mod registered a switch.

### Step 4: Build

Open **x64 Native Tools Command Prompt for VS 2022** from the Start menu, go to your launcher's
folder and build:

```powershell
cd C:\path\to\my-launcher
cargo build --release
```

Your new `.exe` is in `target\release\`. **Back up the `.exe` you play with now**, then copy the
new one (and any other files your launcher's build produces next to it) over it.

### Step 5: Check it in game

Start the game the way you always do and press **ESC** (or **Menu** on a controller). Below
**Settings** you now see **PC Port Settings** (if you gave a settings provider) and **Mod
Settings** (if you installed a mod with switches). If they are missing, the launcher's log says
why (search it for `pause entries:`). To undo everything, put your backup `.exe` back.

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

; Classic Mode
classic_mode.free_combat = 1
classic_mode.free_karma = 1

; First Person
first_person.enabled = 1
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
