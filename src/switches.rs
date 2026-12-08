//! The "Mod Settings" screen's contents: every mod's live on/off switches, registered by the
//! mods themselves at start. A switch acts at once (the mod's own `set`) and the choices are kept
//! in `mods.ini`, read back at the next start. The file is `BBC_MODS_INI` if set, else
//! `mods.ini` in the folder above the launcher's executable.

use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock};

/// One switch of a mod.
#[derive(Clone, Copy)]
pub struct Switch {
    /// The mod's name: its tab on the screen.
    pub group: &'static str,
    /// Unique key, also its `mods.ini` key (e.g. `free_combat.on`).
    pub key: &'static str,
    pub label: &'static str,
    /// One line of help.
    pub help: &'static str,
    /// The switch's value now.
    pub get: fn() -> bool,
    /// Turns it on or off; the mod reacts at once.
    pub set: fn(bool),
}

static SWITCHES: Mutex<Vec<Switch>> = Mutex::new(Vec::new());

/// One multi-value row of a mod (a selector: Left / Right step through `values`). The mod keeps its own value (it is
/// not written to `mods.ini`); the screen reads `values` and `get` each time it is built, so the list may change.
#[derive(Clone, Copy)]
pub struct Choice {
    /// The mod's name: its tab on the screen (shared with its switches, if any).
    pub group: &'static str,
    /// Unique key.
    pub key: &'static str,
    pub label: &'static str,
    /// One line of help.
    pub help: &'static str,
    /// The values shown, in order.
    pub values: fn() -> Vec<String>,
    /// The index of the value now.
    pub get: fn() -> usize,
    /// Sets the value by index; the mod reacts at once.
    pub set: fn(usize),
}

static CHOICES: Mutex<Vec<Choice>> = Mutex::new(Vec::new());
/// The groups (tabs) in the order their first switch or choice was registered.
static ORDER: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn note_group(group: &'static str) {
    let mut order = ORDER.lock().unwrap_or_else(|e| e.into_inner());
    if !order.contains(&group) {
        order.push(group);
    }
}

/// Registers a mod's multi-value row (call from the mod's install).
pub fn register_choice(choice: Choice) {
    note_group(choice.group);
    let mut list = CHOICES.lock().unwrap_or_else(|e| e.into_inner());
    if !list.iter().any(|c| c.key == choice.key) {
        list.push(choice);
    }
}

/// Every tab: (group, its switches, its choices), groups in registration order.
pub fn tabs() -> Vec<(&'static str, Vec<Switch>, Vec<Choice>)> {
    let order = ORDER.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let switches = switches().clone();
    let choices = CHOICES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    order
        .into_iter()
        .map(|g| {
            (
                g,
                switches.iter().filter(|s| s.group == g).copied().collect(),
                choices.iter().filter(|c| c.group == g).copied().collect(),
            )
        })
        .collect()
}

/// Sets a choice by key; false for an unknown key or index.
pub fn set_choice(key: &str, index: usize) -> bool {
    let found = CHOICES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|c| c.key == key).copied();
    let Some(c) = found else {
        return false;
    };
    if index >= (c.values)().len() {
        return false;
    }
    if (c.get)() != index {
        (c.set)(index);
        tracing::info!("mod settings: {key} = {index}");
    }
    true
}

fn switches() -> std::sync::MutexGuard<'static, Vec<Switch>> {
    SWITCHES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Registers a mod's switch (call from the mod's install), applying its `mods.ini` value if any.
pub fn register(switch: Switch) {
    note_group(switch.group);
    if let Some(on) = saved_value(switch.key) {
        (switch.set)(on);
    }
    let mut list = switches();
    if !list.iter().any(|s| s.key == switch.key) {
        list.push(switch);
    }
    start_saver();
}

/// The switches, grouped by mod in registration order: (mod name, its switches).
pub fn groups() -> Vec<(&'static str, Vec<Switch>)> {
    let mut out: Vec<(&'static str, Vec<Switch>)> = Vec::new();
    for s in switches().iter() {
        match out.iter_mut().find(|(g, _)| *g == s.group) {
            Some((_, v)) => v.push(*s),
            None => out.push((s.group, vec![*s])),
        }
    }
    out
}

/// Sets a switch by key; false for an unknown key. Cheap: the file is written later, off this thread.
pub fn set(key: &str, on: bool) -> bool {
    let found = switches().iter().find(|s| s.key == key).copied();
    let Some(s) = found else {
        return false;
    };
    if (s.get)() != on {
        (s.set)(on);
        tracing::info!("mod settings: {key} = {}", if on { "on" } else { "off" });
        wake_saver();
    }
    true
}

fn ini_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("BBC_MODS_INI").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p));
    }
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.parent()?.join("mods.ini"))
}

fn saved_value(key: &str) -> Option<bool> {
    let text = std::fs::read_to_string(ini_path()?).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            let v = v.trim();
            return Some(v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"));
        }
    }
    None
}

fn text() -> String {
    let mut out = String::from("; Mod Settings (pause menu > Mod Settings). 1 = on, 0 = off. Written by the game.\n");
    for (group, list) in groups() {
        out.push_str(&format!("\n; {group}\n"));
        for s in list {
            out.push_str(&format!("{} = {}\n", s.key, u8::from((s.get)())));
        }
    }
    out
}

struct Saver {
    dirty: Mutex<bool>,
    wake: Condvar,
}

static SAVER: OnceLock<&'static Saver> = OnceLock::new();

fn start_saver() {
    SAVER.get_or_init(|| {
        let saver: &'static Saver = Box::leak(Box::new(Saver { dirty: Mutex::new(false), wake: Condvar::new() }));
        let _ = std::thread::Builder::new().name("bbc-mods-save".into()).spawn(move || {
            loop {
                let mut dirty = saver.dirty.lock().unwrap_or_else(|e| e.into_inner());
                while !*dirty {
                    dirty = saver.wake.wait(dirty).unwrap_or_else(|e| e.into_inner());
                }
                *dirty = false;
                drop(dirty);
                // A burst of changes is written once.
                std::thread::sleep(std::time::Duration::from_millis(300));
                if let Some(path) = ini_path() {
                    match std::fs::write(&path, text()) {
                        Ok(()) => tracing::info!("mod settings: saved {}", path.display()),
                        Err(e) => tracing::warn!("mod settings: {} not saved: {e}", path.display()),
                    }
                }
            }
        });
        saver
    });
}

fn wake_saver() {
    if let Some(saver) = SAVER.get() {
        // try_lock: the UI thread never waits on the saver.
        if let Ok(mut d) = saver.dirty.try_lock() {
            *d = true;
            saver.wake.notify_one();
        } else {
            let _ = std::thread::Builder::new().name("bbc-mods-mark".into()).spawn(|| {
                if let Some(s) = SAVER.get() {
                    *s.dirty.lock().unwrap_or_else(|e| e.into_inner()) = true;
                    s.wake.notify_one();
                }
            });
        }
    }
}
