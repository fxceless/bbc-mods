//! The host's own settings, for the "PC Port Settings" screen. A host with an in-game settings
//! menu of its own hands over its tabs (with each row's text, values and help) and a setter;
//! the screen shows them as native rows and changes them through that setter. Without a
//! provider the "PC Port Settings" entry is not added.

use std::sync::OnceLock;

/// One row: a list of values (a slider) or an off/on switch.
#[derive(Clone, Debug)]
pub struct SettingsRow {
    /// The row's index in its tab, passed back to the setter.
    pub row: usize,
    pub label: String,
    /// What it does (shown as the row's description).
    pub help: String,
    /// Its values in order; empty or one value when it cannot be changed.
    pub values: Vec<String>,
    /// The value it has (an index into `values`).
    pub current: usize,
    /// An off/on row rather than a list.
    pub switch: bool,
    /// For a switch: which of `values` means on.
    pub on_index: usize,
    /// False when it cannot be changed here.
    pub enabled: bool,
}

#[derive(Clone, Debug)]
pub struct SettingsSection {
    pub title: String,
    pub rows: Vec<SettingsRow>,
}

#[derive(Clone, Debug)]
pub struct SettingsTab {
    pub title: String,
    pub sections: Vec<SettingsSection>,
}

/// The host's settings: read them all, set one (`tab`, `row`, value index).
#[derive(Clone, Copy)]
pub struct SettingsProvider {
    pub tabs: fn() -> Vec<SettingsTab>,
    pub set: fn(tab: usize, row: usize, to: usize),
}

static PROVIDER: OnceLock<SettingsProvider> = OnceLock::new();

/// Hands over the host's settings (once, before the executable runs).
pub fn set_provider(provider: SettingsProvider) {
    let _ = PROVIDER.set(provider);
}

pub(crate) fn provider() -> Option<SettingsProvider> {
    PROVIDER.get().copied()
}
