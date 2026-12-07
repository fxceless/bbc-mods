//! BBC Mod Manager: installs the bbc-mods launcher build (every mod inside, all off) into the
//! player's launcher folder, keeps a backup of what it replaces, switches mods on and off in
//! `mods.ini`, and starts the game. Downloads come only from this repository's GitHub releases
//! and are checked against the sha256 in the release's `catalog.json`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, State};

const OWNER: &str = concat!("fx", "celess");
const REPO: &str = "bbc-mods";
const CATALOG_ASSET: &str = "catalog.json";
const BACKUP_DIR: &str = "bbc-backup";
const BACKUP_LIST: &str = "backup.json";
const BUILT_IN_CATALOG: &str = include_str!("../catalog.json");
const INI_HEADER: &str = "; Mod Settings (pause menu > Mod Settings). 1 = on, 0 = off. Written by the game.\n";

// ---------------------------------------------------------------------------------------------
// Catalog (what the release offers)

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Catalog {
    version: String,
    #[serde(default)]
    base: String,
    package: Option<Package>,
    #[serde(default)]
    previous: Vec<Known>,
    /// Oldest and newest launcher versions the build may go into (e.g. "1.1.8", "1.1.12").
    #[serde(default)]
    min_launcher: Option<String>,
    #[serde(default)]
    max_launcher: Option<String>,
    /// "Launcher + all mods" builds for other launchers, one per launcher version (e.g. LARP v1.2.2): the manager
    /// picks the one matching the player's BUILD.txt.
    #[serde(default)]
    builds: Vec<LauncherBuild>,
    mods: Vec<ModInfo>,
}

/// One "launcher + all mods" build for one launcher release.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct LauncherBuild {
    /// The launcher's name as its BUILD.txt starts, e.g. "LARP".
    family: String,
    /// The launcher release it is built from, e.g. "1.2.2".
    launcher: String,
    package: Package,
    /// Earlier mod builds for the same launcher release (recognised as installed, offered an update).
    #[serde(default)]
    previous: Vec<Known>,
}

/// The launcher build: one zip whose `bin/` files go into the player's `bin\`.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Package {
    file: String,
    sha256: String,
    #[serde(default)]
    size: u64,
    /// sha256 of the launcher exe inside: how an installed copy is recognised.
    exe_sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Known {
    version: String,
    exe_sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct ModInfo {
    id: String,
    name: String,
    version: String,
    #[serde(default)]
    tag: String,
    #[serde(default)]
    always_on: bool,
    description: String,
    switches: Vec<SwitchInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct SwitchInfo {
    key: String,
    label: String,
    help: String,
    needs: Option<String>,
}

// ---------------------------------------------------------------------------------------------
// Saved settings

#[derive(Serialize, Deserialize, Default, Clone)]
struct Config {
    root: Option<PathBuf>,
    start: Option<PathBuf>,
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("bbc-mod-manager").join("config.json")
}

fn load_config() -> Config {
    fs::read_to_string(config_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save_config(c: &Config) -> Result<(), String> {
    let p = config_path();
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| format!("Could not save settings: {e}"))?;
    }
    fs::write(&p, serde_json::to_string_pretty(c).unwrap_or_default()).map_err(|e| format!("Could not save settings: {e}"))
}

struct App {
    config: Mutex<Config>,
    catalog: Mutex<(Catalog, &'static str)>,
    /// Exe path -> (size, modified, sha256): hashing a large exe on every refresh is slow.
    hashes: Mutex<HashMap<PathBuf, (u64, SystemTime, String)>>,
    busy: Mutex<bool>,
}

fn built_in_catalog() -> Catalog {
    serde_json::from_str(BUILT_IN_CATALOG).expect("built-in catalog.json parses")
}

// ---------------------------------------------------------------------------------------------
// The launcher folder

/// Where things are in a CNF-style folder. BBC-CNF keeps the launcher in `<home>\bin`; other CNF
/// variants often keep it right in the folder, beside its `shader-replace` folder.
#[derive(Clone, Debug, PartialEq)]
struct Layout {
    /// The folder the player picked (start files, BUILD.txt, the backup).
    home: PathBuf,
    /// The folder that holds the launcher exe and its `shader-replace` folder.
    dir: PathBuf,
    /// The launcher exe, under whatever name this variant gives it.
    exe: PathBuf,
}

impl Layout {
    /// Same place the mods' own code keeps it: beside the launcher's folder (`<exe dir>\..\mods.ini`).
    fn ini(&self) -> PathBuf {
        self.dir.parent().unwrap_or(&self.dir).join("mods.ini")
    }
}

/// The name CNF builds often give their launcher.
const CNF_EXE: &str = concat!("vic", "tory.exe");

/// The launcher exe in a folder: a known launcher name first, else the largest .exe.
fn launcher_exe_in(dir: &Path) -> Option<PathBuf> {
    let exes: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")))
        .collect();
    let named = |n: &str| exes.iter().find(|p| p.file_name().is_some_and(|f| f.eq_ignore_ascii_case(n))).cloned();
    named("larp.exe")
        .or_else(|| named(CNF_EXE))
        .or_else(|| exes.iter().max_by_key(|p| p.metadata().map(|m| m.len()).unwrap_or(0)).cloned())
}

fn find_layout(home: &Path) -> Option<Layout> {
    let bin = home.join("bin");
    if let Some(exe) = launcher_exe_in(&bin) {
        return Some(Layout { home: home.to_path_buf(), dir: bin, exe });
    }
    // Launcher right in the folder: only with its replacement shaders beside it (else any folder with an exe would do).
    if home.join("shader-replace").is_dir() {
        let exe = launcher_exe_in(home)?;
        return Some(Layout { home: home.to_path_buf(), dir: home.to_path_buf(), exe });
    }
    None
}

/// Accepts the CNF folder, its `bin` folder, or the exe itself, and returns the folder to keep.
fn normalise_root(picked: &Path) -> Result<PathBuf, String> {
    let mut p = picked.to_path_buf();
    if p.is_file() {
        p = p.parent().map(Path::to_path_buf).unwrap_or_default();
    }
    if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin"))
        && let Some(up) = p.parent()
        && find_layout(up).is_some_and(|l| l.dir == p)
    {
        p = up.to_path_buf();
    }
    if find_layout(&p).is_some() {
        Ok(p)
    } else {
        Err("That does not look like a launcher folder. Pick the folder you play from: LARP's or BBC-CNF's (with a \"bin\" folder holding larp.exe), or another CNF build's (with its launcher .exe and a \"shader-replace\" folder).".into())
    }
}

fn start_scripts(root: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(root)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.is_file()
                        && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cmd") || x.eq_ignore_ascii_case("bat"))
                })
                .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                // The folder-setup script is not a way to start the game.
                .filter(|n| {
                    let l = n.to_ascii_lowercase();
                    !l.starts_with("configure")
                        && !l.starts_with("import-cache")
                        // LARP's administrator helpers (Defender exclusion, driver shader heap) start no game.
                        && !l.contains("defender")
                        && !l.contains("runasadmin")
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|n| n.to_ascii_lowercase());
    v
}

/// What the manager can tell about the player's launcher.
#[derive(Serialize, Clone, Debug, PartialEq)]
struct LauncherCheck {
    /// e.g. "1.1.12", from the release's BUILD.txt.
    version: Option<String>,
    amd: bool,
    ok: bool,
    message: String,
}

fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let t = text.trim().trim_start_matches(['v', 'V']);
    let mut it = t.split('.').map(|p| p.trim().parse::<u32>().ok());
    Some((it.next()??, it.next()??, it.next().flatten().unwrap_or(0)))
}

/// The first "vX.Y.Z" in a line.
fn version_in(line: &str) -> Option<(u32, u32, u32)> {
    let b = line.as_bytes();
    for i in 0..b.len() {
        if (b[i] == b'v' || b[i] == b'V') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
            let rest: String = line[i + 1..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if rest.matches('.').count() >= 1 {
                return parse_version(rest.trim_end_matches('.'));
            }
        }
    }
    None
}

/// The first line of the folder's BUILD.txt ("" when there is none).
fn build_line(layout: &Layout) -> String {
    fs::read_to_string(layout.home.join("BUILD.txt"))
        .ok()
        .and_then(|t| t.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_owned))
        .unwrap_or_default()
}

/// A LARP release names itself on BUILD.txt's first line: "LARP v1.2.2 (FULL — Windows NVIDIA (main))".
fn larp_version(line: &str) -> Option<(u32, u32, u32)> {
    if line.trim_start().to_ascii_uppercase().starts_with("LARP V") { version_in(line) } else { None }
}

fn larp_build(cat: &Catalog, v: (u32, u32, u32)) -> Option<&LauncherBuild> {
    cat.builds.iter().find(|b| b.family.eq_ignore_ascii_case("LARP") && parse_version(&b.launcher) == Some(v))
}

/// The mod build for this folder's launcher: the LARP build of its version, else the CNF build.
fn package_for(layout: &Layout, cat: &Catalog) -> Option<Package> {
    match larp_version(&build_line(layout)) {
        Some(v) => larp_build(cat, v).map(|b| b.package.clone()),
        None => cat.package.clone(),
    }
}

/// The second shader set only the other launcher family's releases (v1.1.6 and later) carry.
const OTHER_FAMILY_SHADERS: &str = "heap-2097152";

/// Which CNF variant this is. The mod build (BBC-CNF + mods) brings its own runtime files, so it
/// goes into any CNF variant: BBC-CNF itself, or another CNF build. The other launcher family
/// (its releases name themselves "Enhanced Fork" and carry a second shader set) is refused.
fn check_launcher(layout: &Layout, cat: &Catalog) -> LauncherCheck {
    let want = cat.max_launcher.clone().unwrap_or_else(|| cat.base.clone());
    let line = build_line(layout);
    let is_bbc_cnf = line.to_ascii_uppercase().contains("BBC-CNF");
    let amd = line.to_ascii_lowercase().contains("amd");
    let version = version_in(&line);
    let shown = version.map(|(a, b, c)| format!("{a}.{b}.{c}"));
    let exe_name = layout.exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let fail = |message: String| LauncherCheck { version: shown.clone(), amd, ok: false, message };
    if amd {
        return fail("This is an AMD build. The mods are made for the NVIDIA builds.".into());
    }
    if let Some(v) = larp_version(&line) {
        let v_text = format!("{}.{}.{}", v.0, v.1, v.2);
        if larp_build(cat, v).is_some() {
            return LauncherCheck {
                version: shown.clone(),
                amd,
                ok: true,
                message: format!(
                    "LARP v{v_text} found: works with mods. Installing puts LARP v{v_text} with the mods in its place (your files are backed up)."
                ),
            };
        }
        let out: Vec<String> =
            cat.builds.iter().filter(|b| b.family.eq_ignore_ascii_case("LARP")).map(|b| format!("v{}", b.launcher)).collect();
        let now = if out.is_empty() { String::new() } else { format!(" (out now for LARP {})", out.join(", ")) };
        return fail(format!("Your launcher is LARP v{v_text}. A mod build for it isn't out yet{now}."));
    }
    if !is_bbc_cnf {
        let other_family = line.to_ascii_lowercase().contains("enhanced fork")
            || layout.dir.join("shader-replace").join(OTHER_FAMILY_SHADERS).is_dir();
        if other_family {
            return fail(format!(
                "This is a different launcher, not a CNF build. The mods need CNF: get BBC-CNF v{want} with the button below, set it up, then pick its folder here."
            ));
        }
        return LauncherCheck {
            version: None,
            amd,
            ok: true,
            message: format!(
                "CNF launcher found ({exe_name}): installing puts BBC-CNF v{want} with the mods in its place (your files are backed up)."
            ),
        };
    }
    let min = cat.min_launcher.as_deref().and_then(parse_version);
    let max = cat.max_launcher.as_deref().and_then(parse_version);
    let v_text = shown.clone().unwrap_or_else(|| "?".into());
    match version {
        Some(v) if min.is_some_and(|m| v < m) => fail(format!("Your BBC-CNF is v{v_text}: update it to v{want} first, then come back.")),
        Some(v) if max.is_some_and(|m| v > m) => fail(format!("Your BBC-CNF is v{v_text}, newer than this mod build (made for v{want}). A mod build for it isn't out yet.")),
        Some(_) => LauncherCheck { version: shown.clone(), amd, ok: true, message: format!("BBC-CNF v{v_text} found: works with mods.") },
        None => fail("Couldn't read the BBC-CNF version from BUILD.txt: download BBC-CNF again.".into()),
    }
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = fs::File::open(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn exe_hash(app: &App, exe: &Path) -> Option<String> {
    let meta = exe.metadata().ok()?;
    let key = (meta.len(), meta.modified().ok()?);
    if let Some((len, when, h)) = app.hashes.lock().unwrap().get(exe)
        && (*len, *when) == key
    {
        return Some(h.clone());
    }
    let h = sha256_file(exe).ok()?;
    app.hashes.lock().unwrap().insert(exe.to_path_buf(), (key.0, key.1, h.clone()));
    Some(h)
}

/// Is a program with this file name running (the launcher holds the game in its own process)?
fn process_running(file_name: &str) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    // SAFETY: a process snapshot read with its own sized entry, closed at the end.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        let mut ok = Process32FirstW(snap, &mut e) != 0;
        while ok {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            if String::from_utf16_lossy(&e.szExeFile[..len]).eq_ignore_ascii_case(file_name) {
                found = true;
                break;
            }
            ok = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
        found
    }
}

// ---------------------------------------------------------------------------------------------
// mods.ini (same file and format the in-game Mod Settings uses: <launcher>\mods.ini)

fn read_switches(ini: &Path) -> BTreeMap<String, bool> {
    let mut out = BTreeMap::new();
    let Ok(text) = fs::read_to_string(ini) else { return out };
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim();
            out.insert(k.trim().to_owned(), v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"));
        }
    }
    out
}

fn write_switch(path: &Path, group: &str, key: &str, on: bool) -> Result<(), String> {
    let path = path.to_path_buf();
    let text = fs::read_to_string(&path).unwrap_or_else(|_| INI_HEADER.to_owned());
    let value = u8::from(on);
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut done = false;
    for l in lines.iter_mut() {
        let t = l.trim();
        if t.starts_with(';') || t.starts_with('#') {
            continue;
        }
        if let Some((k, _)) = t.split_once('=')
            && k.trim() == key
        {
            *l = format!("{key} = {value}");
            done = true;
        }
    }
    if !done {
        let header = format!("; {group}");
        if let Some(i) = lines.iter().position(|l| l.trim() == header) {
            // After the group's last key line.
            let mut at = i + 1;
            while at < lines.len() && !lines[at].trim().is_empty() && !lines[at].trim().starts_with(';') {
                at += 1;
            }
            lines.insert(at, format!("{key} = {value}"));
        } else {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(header);
            lines.push(format!("{key} = {value}"));
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    let tmp = path.with_extension("ini.tmp");
    fs::write(&tmp, out).map_err(|e| format!("Could not write mods.ini: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Could not write mods.ini: {e}"))
}

// ---------------------------------------------------------------------------------------------
// State for the window

#[derive(Serialize)]
struct Status {
    root: Option<String>,
    exe_name: Option<String>,
    scripts: Vec<String>,
    start: Option<String>,
    /// The catalog version whose launcher exe is in place, if any.
    installed: Option<String>,
    /// The installed one is the newest the catalog offers.
    up_to_date: bool,
    backup: bool,
    running: bool,
    switches: BTreeMap<String, bool>,
    catalog: Catalog,
    catalog_source: &'static str,
    ini: Option<String>,
    launcher: Option<LauncherCheck>,
}

fn status(app: &App) -> Status {
    let config = app.config.lock().unwrap().clone();
    let (catalog, source) = app.catalog.lock().unwrap().clone();
    let layout = config.root.as_deref().and_then(find_layout);
    let root = layout.as_ref().map(|l| l.home.clone());
    let exe = layout.as_ref().map(|l| l.exe.clone());
    let hash = exe.as_ref().and_then(|e| exe_hash(app, e));
    let installed = hash.as_ref().and_then(|h| {
        let current = catalog.package.iter().chain(catalog.builds.iter().map(|b| &b.package));
        if current.into_iter().any(|p| p.exe_sha256.eq_ignore_ascii_case(h)) {
            return Some(catalog.version.clone());
        }
        catalog
            .previous
            .iter()
            .chain(catalog.builds.iter().flat_map(|b| b.previous.iter()))
            .find(|k| k.exe_sha256.eq_ignore_ascii_case(h))
            .map(|k| k.version.clone())
    });
    let has_build = layout.as_ref().is_some_and(|l| package_for(l, &catalog).is_some());
    let up_to_date = installed.as_deref() == Some(catalog.version.as_str()) && has_build;
    let exe_name = exe.as_ref().and_then(|e| e.file_name()).map(|n| n.to_string_lossy().into_owned());
    let running = exe_name.as_deref().is_some_and(process_running);
    let scripts = layout.as_ref().map(scripts_of).unwrap_or_default();
    let start = config
        .start
        .as_ref()
        .filter(|p| p.is_file())
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .or_else(|| scripts.iter().find(|n| n.eq_ignore_ascii_case("start.cmd")).cloned())
        .or_else(|| scripts.iter().find(|n| n.eq_ignore_ascii_case("series-x.cmd")).cloned())
        .or_else(|| scripts.first().cloned());
    Status {
        root: root.as_ref().map(|r| r.display().to_string()),
        exe_name,
        scripts,
        start,
        installed,
        up_to_date,
        backup: root.as_ref().is_some_and(|r| r.join(BACKUP_DIR).join(BACKUP_LIST).is_file()),
        running,
        switches: layout.as_ref().map(|l| read_switches(&l.ini())).unwrap_or_default(),
        ini: layout.as_ref().map(|l| l.ini().display().to_string()),
        launcher: layout.as_ref().map(|l| check_launcher(l, &catalog)),
        catalog,
        catalog_source: source,
    }
}

fn layout_or_err(app: &App) -> Result<Layout, String> {
    app.config
        .lock()
        .unwrap()
        .root
        .as_deref()
        .and_then(find_layout)
        .ok_or_else(|| "Pick your CNF folder first.".to_owned())
}

/// Start files: in the picked folder, and beside the launcher when it is somewhere else.
fn scripts_of(l: &Layout) -> Vec<String> {
    let mut v = start_scripts(&l.home);
    if l.dir != l.home {
        for n in start_scripts(&l.dir) {
            if !v.contains(&n) {
                v.push(n);
            }
        }
    }
    v
}

fn script_path(l: &Layout, name: &str) -> PathBuf {
    let here = l.home.join(name);
    if here.is_file() { here } else { l.dir.join(name) }
}

// ---------------------------------------------------------------------------------------------
// Downloads (this repository's releases only)

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(15))
        .timeout_read(std::time::Duration::from_secs(60))
        .user_agent("bbc-mod-manager")
        .build()
}

fn allowed_download(url: &str) -> bool {
    url.starts_with(&format!("https://github.com/{OWNER}/{REPO}/releases/download/"))
}

/// The newest release that carries a catalog: (catalog, release assets name -> url).
fn fetch_catalog() -> Result<(Catalog, HashMap<String, String>), String> {
    let url = format!("https://api.github.com/repos/{OWNER}/{REPO}/releases?per_page=15");
    let releases: serde_json::Value = agent()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Could not reach GitHub: {e}"))?
        .into_json()
        .map_err(|e| format!("GitHub sent something unexpected: {e}"))?;
    for rel in releases.as_array().into_iter().flatten() {
        if rel["draft"].as_bool() == Some(true) || rel["prerelease"].as_bool() == Some(true) {
            continue;
        }
        let assets: HashMap<String, String> = rel["assets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| Some((a["name"].as_str()?.to_owned(), a["browser_download_url"].as_str()?.to_owned())))
            .filter(|(_, u)| allowed_download(u))
            .collect();
        let Some(cat_url) = assets.get(CATALOG_ASSET) else { continue };
        let text = agent()
            .get(cat_url)
            .call()
            .map_err(|e| format!("Could not download the mod list: {e}"))?
            .into_string()
            .map_err(|e| format!("Could not download the mod list: {e}"))?;
        let cat: Catalog = serde_json::from_str(&text).map_err(|e| format!("The mod list is damaged: {e}"))?;
        return Ok((cat, assets));
    }
    Err("No release with a mod list was found yet.".into())
}

#[derive(Serialize, Clone)]
struct Progress {
    stage: String,
    done: u64,
    total: u64,
}

fn emit(handle: &AppHandle, stage: &str, done: u64, total: u64) {
    let _ = handle.emit("progress", Progress { stage: stage.into(), done, total });
}

fn download(handle: &AppHandle, url: &str, to: &Path, expect_size: u64) -> Result<(), String> {
    if !allowed_download(url) {
        return Err("Refused a download from outside the mods' own release page.".into());
    }
    let resp = agent().get(url).call().map_err(|e| format!("Download failed: {e}"))?;
    let total = resp.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(expect_size);
    let mut reader = resp.into_reader();
    let mut out = fs::File::create(to).map_err(|e| format!("Could not save the download: {e}"))?;
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Download broke off: {e}"))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| format!("Could not save the download: {e}"))?;
        done += n as u64;
        emit(handle, "Downloading", done, total);
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Install / restore

#[derive(Serialize, Deserialize, Default)]
struct BackupList {
    /// Files (relative to the launcher folder) that were there before: their originals are kept.
    replaced: Vec<String>,
    /// Files the install added: removed on restore.
    added: Vec<String>,
}

fn safe_rel(name: &str) -> Option<PathBuf> {
    let p = Path::new(name);
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(s) => out.push(s),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

/// Puts the zip's `bin/` files into `<root>\bin`, keeping each original once in `bbc-backup`.
fn install_zip(progress: &dyn Fn(&str, u64, u64), layout: &Layout, zip_path: &Path) -> Result<(), String> {
    let root = layout.home.as_path();
    let file = fs::File::open(zip_path).map_err(|e| format!("Could not open the package: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("The package is not a valid zip: {e}"))?;

    // Which entries go where, checked before anything is touched.
    let mut plan: Vec<(usize, PathBuf)> = Vec::new();
    let mut has_exe = false;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| format!("The package is damaged: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let rel = safe_rel(entry.name()).ok_or("The package holds a file outside its own folder: refused.")?;
        let mut parts = rel.components();
        let first = parts.next().map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase());
        if first.as_deref() != Some("bin") {
            continue;
        }
        // bin/<rest> goes to the launcher's folder; the launcher exe takes this variant's own name.
        let rest: PathBuf = parts.collect();
        let is_launcher = rest.components().count() == 1
            && rest.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"));
        let dest = if is_launcher { layout.exe.clone() } else { layout.dir.join(&rest) };
        let rel_home = dest.strip_prefix(root).map(Path::to_path_buf).map_err(|_| "The launcher is outside the picked folder.".to_owned())?;
        plan.push((i, rel_home));
        if is_launcher {
            has_exe = true;
        }
    }
    if !has_exe {
        return Err("The package has no launcher .exe in its bin folder.".into());
    }

    let backup = root.join(BACKUP_DIR);
    let list_path = backup.join(BACKUP_LIST);
    let mut list: BackupList =
        fs::read_to_string(&list_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    fs::create_dir_all(&backup).map_err(|e| format!("Could not make the backup folder: {e}"))?;

    let total = plan.len() as u64;
    for (n, (i, rel)) in plan.iter().enumerate() {
        progress("Installing", n as u64, total);
        let key = rel.to_string_lossy().replace('\\', "/");
        let dest = root.join(rel);
        let known = list.replaced.contains(&key) || list.added.contains(&key);
        if !known {
            if dest.is_file() {
                let b = backup.join(rel);
                if let Some(d) = b.parent() {
                    fs::create_dir_all(d).map_err(|e| format!("Backup failed: {e}"))?;
                }
                // Never overwrite a backup: the first original is the one kept.
                if !b.exists() {
                    fs::copy(&dest, &b).map_err(|e| format!("Backup of {key} failed: {e}"))?;
                }
                list.replaced.push(key.clone());
            } else {
                list.added.push(key.clone());
            }
            fs::write(&list_path, serde_json::to_string_pretty(&list).unwrap_or_default())
                .map_err(|e| format!("Backup list not saved: {e}"))?;
        }
        if let Some(d) = dest.parent() {
            fs::create_dir_all(d).map_err(|e| format!("Could not make {}: {e}", d.display()))?;
        }
        let mut entry = zip.by_index(*i).map_err(|e| format!("The package is damaged: {e}"))?;
        let tmp = dest.with_extension("bbc-new");
        {
            let mut out = fs::File::create(&tmp).map_err(|e| format!("Could not write {key}: {e}"))?;
            std::io::copy(&mut entry, &mut out).map_err(|e| format!("Could not write {key}: {e}"))?;
        }
        fs::rename(&tmp, &dest).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Could not replace {key} (is the game still open?): {e}")
        })?;
    }
    progress("Done", total, total);
    Ok(())
}

/// Puts back every file the install replaced, removes the ones it added, and drops the backup.
fn restore_backup(root: &Path) -> Result<(), String> {
    let backup = root.join(BACKUP_DIR);
    let list: BackupList = fs::read_to_string(backup.join(BACKUP_LIST))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .ok_or("There is no backup to restore.")?;
    for key in &list.replaced {
        let rel = safe_rel(key).ok_or("The backup list is damaged.")?;
        fs::copy(backup.join(&rel), root.join(&rel)).map_err(|e| format!("Could not restore {key}: {e}"))?;
    }
    for key in &list.added {
        if let Some(rel) = safe_rel(key) {
            let _ = fs::remove_file(root.join(rel));
        }
    }
    fs::remove_dir_all(&backup).map_err(|e| format!("Restored, but the backup folder could not be removed: {e}"))?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Commands

struct BusyGuard<'a>(&'a Mutex<bool>);
impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = false;
    }
}
fn begin(app: &App) -> Result<BusyGuard<'_>, String> {
    let mut b = app.busy.lock().unwrap();
    if *b {
        return Err("Still working on the last job.".into());
    }
    *b = true;
    Ok(BusyGuard(&app.busy))
}

fn refuse_if_running(app: &App) -> Result<(), String> {
    if status(app).running {
        Err("Close the game first.".into())
    } else {
        Ok(())
    }
}

#[tauri::command]
async fn get_status(app: State<'_, App>) -> Result<Status, String> {
    Ok(status(&app))
}

#[tauri::command]
async fn refresh_catalog(app: State<'_, App>) -> Result<Status, String> {
    let fetched = tauri::async_runtime::spawn_blocking(fetch_catalog).await.map_err(|e| e.to_string())?;
    match fetched {
        // An online list older than the one built into this manager (a release made before it) does not replace it.
        Ok((cat, _)) if parse_version(&cat.version) < parse_version(&built_in_catalog().version) => {
            *app.catalog.lock().unwrap() = (built_in_catalog(), "built-in")
        }
        Ok((cat, _)) => *app.catalog.lock().unwrap() = (cat, "online"),
        Err(e) => {
            *app.catalog.lock().unwrap() = (built_in_catalog(), "built-in");
            return Err(e);
        }
    }
    Ok(status(&app))
}

#[tauri::command]
async fn pick_folder(window: tauri::WebviewWindow, app: State<'_, App>) -> Result<Status, String> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new().set_parent(&window).set_title("Pick the CNF folder you play from").pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(p) = picked else { return Ok(status(&app)) };
    let root = normalise_root(&p)?;
    {
        let mut c = app.config.lock().unwrap();
        if c.root.as_ref() != Some(&root) {
            c.start = None;
        }
        c.root = Some(root);
        save_config(&c)?;
    }
    Ok(status(&app))
}

#[tauri::command]
async fn set_start(app: State<'_, App>, name: String) -> Result<Status, String> {
    let layout = layout_or_err(&app)?;
    if !scripts_of(&layout).contains(&name) {
        return Err("That start file is not in the CNF folder.".into());
    }
    let mut c = app.config.lock().unwrap();
    c.start = Some(script_path(&layout, &name));
    save_config(&c)?;
    drop(c);
    Ok(status(&app))
}

#[tauri::command]
async fn set_switch(app: State<'_, App>, key: String, on: bool) -> Result<Status, String> {
    let layout = layout_or_err(&app)?;
    refuse_if_running(&app)?;
    let (cat, _) = app.catalog.lock().unwrap().clone();
    let group = cat
        .mods
        .iter()
        .find(|m| m.switches.iter().any(|s| s.key == key))
        .map(|m| m.name.clone())
        .ok_or("Unknown switch.")?;
    write_switch(&layout.ini(), &group, &key, on)?;
    Ok(status(&app))
}

#[tauri::command]
async fn install_online(handle: AppHandle, app: State<'_, App>) -> Result<Status, String> {
    let _busy = begin(&app)?;
    let layout = layout_or_err(&app)?;
    refuse_if_running(&app)?;
    emit(&handle, "Checking for the newest version", 0, 0);
    let (cat, assets) = tauri::async_runtime::spawn_blocking(fetch_catalog).await.map_err(|e| e.to_string())??;
    *app.catalog.lock().unwrap() = (cat.clone(), "online");
    let check = check_launcher(&layout, &cat);
    if !check.ok {
        return Err(check.message);
    }
    let pkg = package_for(&layout, &cat).ok_or("This release has no launcher download for your launcher yet.")?;
    let url = assets.get(&pkg.file).cloned().ok_or("The release is missing its launcher download.")?;
    let tmp = std::env::temp_dir().join(format!("bbc-mod-manager-{}.zip", std::process::id()));
    let h2 = handle.clone();
    let t2 = tmp.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        download(&h2, &url, &t2, pkg.size)?;
        emit(&h2, "Checking the download", 0, 0);
        let got = sha256_file(&t2)?;
        if !got.eq_ignore_ascii_case(&pkg.sha256) {
            return Err("The download doesn't match its checksum, so nothing was changed. Try again.".into());
        }
        install_zip(&|s, d, t| emit(&h2, s, d, t), &layout, &t2)
    })
    .await
    .map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&tmp);
    result?;
    Ok(status(&app))
}

/// Install from a zip the player already has. `force` installs one whose checksum is not in
/// the catalog (the window asks first).
#[tauri::command]
async fn install_file(window: tauri::WebviewWindow, handle: AppHandle, app: State<'_, App>, path: Option<String>, force: bool) -> Result<serde_json::Value, String> {
    let _busy = begin(&app)?;
    let layout = layout_or_err(&app)?;
    refuse_if_running(&app)?;
    let zip_path = match path {
        Some(p) => PathBuf::from(p),
        None => {
            let picked = tauri::async_runtime::spawn_blocking(move || {
                rfd::FileDialog::new().set_parent(&window).set_title("Pick the launcher package (.zip)").add_filter("Zip", &["zip"]).pick_file()
            })
            .await
            .map_err(|e| e.to_string())?;
            match picked {
                Some(p) => p,
                None => return Ok(serde_json::json!({ "cancelled": true })),
            }
        }
    };
    let (cat, _) = app.catalog.lock().unwrap().clone();
    let check = check_launcher(&layout, &cat);
    if !check.ok {
        return Err(check.message);
    }
    let zp = zip_path.clone();
    let got = tauri::async_runtime::spawn_blocking(move || sha256_file(&zp)).await.map_err(|e| e.to_string())??;
    let known = package_for(&layout, &cat).is_some_and(|p| p.sha256.eq_ignore_ascii_case(&got));
    if !known && !force {
        return Ok(serde_json::json!({ "unknown": true, "path": zip_path.display().to_string() }));
    }
    let h2 = handle.clone();
    tauri::async_runtime::spawn_blocking(move || install_zip(&|s, d, t| emit(&h2, s, d, t), &layout, &zip_path)).await.map_err(|e| e.to_string())??;
    Ok(serde_json::json!({ "status": status(&app) }))
}

#[tauri::command]
async fn restore(app: State<'_, App>) -> Result<Status, String> {
    let _busy = begin(&app)?;
    let layout = layout_or_err(&app)?;
    let root = layout.home.clone();
    refuse_if_running(&app)?;
    restore_backup(&root)?;
    app.hashes.lock().unwrap().clear();
    Ok(status(&app))
}

#[tauri::command]
async fn play(app: State<'_, App>) -> Result<Status, String> {
    let layout = layout_or_err(&app)?;
    let root = layout.home.clone();
    refuse_if_running(&app).map_err(|_| "The game is already running.".to_owned())?;
    let s = status(&app);
    let name = s.start.ok_or("No start file (.cmd or .bat) found in the CNF folder: pick one in Settings.")?;
    let script = script_path(&layout, &name);
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    std::process::Command::new(&script)
        .current_dir(script.parent().unwrap_or(&root))
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()
        .map_err(|e| format!("Could not start {name}: {e}"))?;
    Ok(status(&app))
}

#[tauri::command]
async fn open_folder(app: State<'_, App>) -> Result<(), String> {
    let layout = layout_or_err(&app)?;
    let root = layout.home.clone();
    std::process::Command::new("explorer").arg(&root).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn open_cnf() -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg("https://github.com/larpcity/larp/releases")
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn open_releases() -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg(format!("https://github.com/{OWNER}/{REPO}/releases"))
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    let app = App {
        config: Mutex::new(load_config()),
        catalog: Mutex::new((built_in_catalog(), "built-in")),
        hashes: Mutex::new(HashMap::new()),
        busy: Mutex::new(false),
    };
    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            get_status,
            refresh_catalog,
            pick_folder,
            set_start,
            set_switch,
            install_online,
            install_file,
            restore,
            play,
            open_folder,
            open_releases,
            open_cnf
        ])
        .run(tauri::generate_context!())
        .expect("the manager window could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_catalog_parses() {
        let c = built_in_catalog();
        assert!(c.mods.iter().any(|m| m.id == "classic-mode"));
    }

    #[test]
    fn zip_names_outside_the_folder_are_refused() {
        assert!(safe_rel("../evil.exe").is_none());
        assert!(safe_rel("C:/Windows/x.dll").is_none());
        assert!(safe_rel("/abs").is_none());
        assert_eq!(safe_rel("bin/x.exe"), Some(PathBuf::from("bin").join("x.exe")));
    }

    #[test]
    fn switches_are_written_and_read_back() {
        let dir = std::env::temp_dir().join(format!("bbc-mm-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let ini = dir.join("mods.ini");
        write_switch(&ini, "Classic Mode", "classic_mode.free_combat", true).unwrap();
        write_switch(&ini, "Classic Mode", "classic_mode.free_karma", false).unwrap();
        write_switch(&ini, "Classic Mode", "classic_mode.free_combat", false).unwrap();
        write_switch(&ini, "Other", "other.on", true).unwrap();
        let s = read_switches(&ini);
        assert_eq!(s.get("classic_mode.free_combat"), Some(&false));
        assert_eq!(s.get("classic_mode.free_karma"), Some(&false));
        assert_eq!(s.get("other.on"), Some(&true));
        let text = fs::read_to_string(&ini).unwrap();
        assert_eq!(text.matches("; Classic Mode").count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    fn make_zip(dir: &Path, name: &str, exe: &[u8]) -> PathBuf {
        let zp = dir.join(name);
        let mut z = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("bin/larp.exe", o).unwrap();
        z.write_all(exe).unwrap();
        z.start_file("bin/shader-replace/a.dxil", o).unwrap();
        z.write_all(b"OURS").unwrap();
        z.start_file("bin/D3D12/D3D12Core.dll", o).unwrap();
        z.write_all(b"CORE").unwrap();
        z.start_file("README.txt", o).unwrap();
        z.write_all(b"not copied").unwrap();
        z.finish().unwrap();
        zp
    }

    #[test]
    fn install_keeps_one_backup_and_restore_puts_it_back() {
        let dir = std::env::temp_dir().join(format!("bbc-mm-inst-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin").join("shader-replace")).unwrap();
        fs::write(dir.join("bin").join("larp.exe"), b"ORIGINAL").unwrap();
        fs::write(dir.join("bin").join("shader-replace").join("a.dxil"), b"THEIRS").unwrap();
        assert_eq!(normalise_root(&dir.join("bin").join("larp.exe")).unwrap(), dir);
        let l = find_layout(&dir).unwrap();
        assert_eq!(l.ini(), dir.join("mods.ini"));
        let none = |_: &str, _: u64, _: u64| {};
        install_zip(&none, &l, &make_zip(&dir, "a.zip", b"MODDED1")).unwrap();
        install_zip(&none, &l, &make_zip(&dir, "b.zip", b"MODDED2")).unwrap();
        assert_eq!(fs::read(dir.join("bin").join("larp.exe")).unwrap(), b"MODDED2");
        assert_eq!(fs::read(dir.join("bin").join("shader-replace").join("a.dxil")).unwrap(), b"OURS");
        assert!(!dir.join("README.txt").exists());
        assert_eq!(fs::read(dir.join(BACKUP_DIR).join("bin").join("larp.exe")).unwrap(), b"ORIGINAL");
        restore_backup(&dir).unwrap();
        assert_eq!(fs::read(dir.join("bin").join("larp.exe")).unwrap(), b"ORIGINAL");
        assert_eq!(fs::read(dir.join("bin").join("shader-replace").join("a.dxil")).unwrap(), b"THEIRS");
        assert!(!dir.join("bin").join("D3D12").join("D3D12Core.dll").exists());
        assert!(!dir.join(BACKUP_DIR).exists());
        let zp = dir.join("evil.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
        z.start_file("bin/../../evil.exe", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b"X").unwrap();
        z.finish().unwrap();
        assert!(install_zip(&none, &l, &zp).is_err());
        assert!(!dir.join(BACKUP_DIR).exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_cnf_variant_with_its_launcher_in_the_folder_keeps_its_exe_name() {
        let dir = std::env::temp_dir().join(format!("bbc-mm-flat-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("shader-replace")).unwrap();
        fs::write(dir.join(CNF_EXE), b"THEIRS").unwrap();
        fs::write(dir.join("helper.exe"), b"a much bigger helper program than the launcher").unwrap();
        fs::write(dir.join("play.bat"), b"@echo off").unwrap();
        let l = find_layout(&dir).unwrap();
        assert_eq!(l.exe, dir.join(CNF_EXE));
        assert_eq!(l.dir, dir);
        assert_eq!(scripts_of(&l), vec!["play.bat".to_owned()]);
        let mut cat = built_in_catalog();
        cat.max_launcher = Some("1.0.0".into());
        let c = check_launcher(&l, &cat);
        assert!(c.ok, "{c:?}");
        let none = |_: &str, _: u64, _: u64| {};
        install_zip(&none, &l, &make_zip(&dir, "a.zip", b"MODDED")).unwrap();
        assert_eq!(fs::read(dir.join(CNF_EXE)).unwrap(), b"MODDED");
        assert!(!dir.join("larp.exe").exists());
        assert_eq!(fs::read(dir.join("shader-replace").join("a.dxil")).unwrap(), b"OURS");
        restore_backup(&dir).unwrap();
        assert_eq!(fs::read(dir.join(CNF_EXE)).unwrap(), b"THEIRS");
        assert!(!dir.join("shader-replace").join("a.dxil").exists());
        // A plain folder with some program in it is not a CNF folder.
        let other = dir.join("not-cnf");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("tool.exe"), b"x").unwrap();
        assert!(find_layout(&other).is_none());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn larp_releases_get_the_build_of_their_version() {
        let mut cat = built_in_catalog();
        let pkg = |s: &str| Package { file: format!("{s}.zip"), sha256: s.into(), size: 1, exe_sha256: format!("exe-{s}") };
        cat.builds = vec![LauncherBuild { family: "LARP".into(), launcher: "1.2.2".into(), package: pkg("v122"), previous: vec![] }];
        let dir = std::env::temp_dir().join(format!("bbc-mm-larp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin").join("shader-replace")).unwrap();
        fs::write(dir.join("bin").join("larp.exe"), b"x").unwrap();
        for s in ["series-x.cmd", "series-s.cmd", "configure.cmd", "2b-Optional-Defender-Exclusion-RunAsAdmin.bat"] {
            fs::write(dir.join(s), b"@echo off").unwrap();
        }
        let l = find_layout(&dir).unwrap();
        assert_eq!(scripts_of(&l), vec!["series-s.cmd".to_owned(), "series-x.cmd".to_owned()]);
        let build = |line: &str| fs::write(dir.join("BUILD.txt"), format!("{line}\r\nBranch: main\r\n")).unwrap();
        build("LARP v1.2.2 (FULL \u{2014} Windows NVIDIA (main))");
        let c = check_launcher(&l, &cat);
        assert!(c.ok, "{c:?}");
        assert_eq!(c.version.as_deref(), Some("1.2.2"));
        assert_eq!(package_for(&l, &cat).map(|p| p.file), Some("v122.zip".to_owned()));
        build("LARP v1.2.3 (FULL \u{2014} Windows NVIDIA (main))");
        let c = check_launcher(&l, &cat);
        assert!(!c.ok && c.message.contains("v1.2.2"), "{c:?}");
        assert!(package_for(&l, &cat).is_none());
        build("LARP v1.2.2 (FULL \u{2014} Windows AMD (amd-test))");
        assert!(!check_launcher(&l, &cat).ok, "AMD");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn cnf_variants_pass_and_the_other_launcher_family_does_not() {
        let mut cat = built_in_catalog();
        cat.min_launcher = Some("1.0.0".into());
        cat.max_launcher = Some("1.0.0".into());
        let dir = std::env::temp_dir().join(format!("bbc-mm-ver-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin").join("shader-replace")).unwrap();
        fs::write(dir.join("bin").join("larp.exe"), b"x").unwrap();
        let l = find_layout(&dir).unwrap();
        let build = |line: &str| fs::write(dir.join("BUILD.txt"), format!("{line}\r\nSource: x\r\n")).unwrap();
        assert!(check_launcher(&l, &cat).ok, "a CNF build without BUILD.txt");
        build("BBC-CNF v1.0.0 (Windows NVIDIA)");
        let c = check_launcher(&l, &cat);
        assert!(c.ok, "{c:?}");
        assert_eq!(c.version.as_deref(), Some("1.0.0"));
        build("BBC-CNF v1.1.0 (Windows NVIDIA)");
        assert!(!check_launcher(&l, &cat).ok, "newer than the mod build");
        build("BBC-CNF v0.9.0 (Windows NVIDIA)");
        assert!(!check_launcher(&l, &cat).ok, "older");
        build("Launcher Community Enhanced Fork v1.1.12 (Windows NVIDIA)");
        assert!(!check_launcher(&l, &cat).ok, "the other family by its BUILD.txt");
        fs::remove_file(dir.join("BUILD.txt")).unwrap();
        fs::create_dir_all(dir.join("bin").join("shader-replace").join(OTHER_FAMILY_SHADERS)).unwrap();
        assert!(!check_launcher(&l, &cat).ok, "the other family by its second shader set");
        fs::remove_dir_all(&dir).unwrap();
    }
}
