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
    mods: Vec<ModInfo>,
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

/// Accepts the launcher folder, its `bin` folder, or the exe itself, and returns the folder
/// that holds `bin\` (where `mods.ini` and the start scripts live).
fn normalise_root(picked: &Path) -> Result<PathBuf, String> {
    let mut p = picked.to_path_buf();
    if p.is_file() {
        p = p.parent().map(Path::to_path_buf).unwrap_or_default();
    }
    if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")) && launcher_exe_in(&p).is_some() {
        p = p.parent().map(Path::to_path_buf).unwrap_or_default();
    }
    if launcher_exe_in(&p.join("bin")).is_some() {
        Ok(p)
    } else {
        Err("That doesn't look like a launcher folder. Pick the folder that has a \"bin\" folder with the launcher's .exe inside (the same folder your start .cmd files are in).".into())
    }
}

/// The launcher exe in `bin`: the largest .exe there.
fn launcher_exe_in(bin: &Path) -> Option<PathBuf> {
    fs::read_dir(bin)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")))
        .max_by_key(|p| p.metadata().map(|m| m.len()).unwrap_or(0))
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
                .filter(|n| !n.to_ascii_lowercase().starts_with("configure"))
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

/// An AMD release's extra shader (the main releases have no file by this name).
const AMD_ONLY_SHADER: &str = "1aa247ed3653b616.compute.dxil";
/// The second shader set every release since v1.1.6 carries.
const WIDE_SHADERS: &str = "heap-2097152";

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

fn check_launcher(root: &Path, cat: &Catalog) -> LauncherCheck {
    let shaders = root.join("bin").join("shader-replace");
    let wide = shaders.join(WIDE_SHADERS);
    let first_line = fs::read_to_string(root.join("BUILD.txt"))
        .ok()
        .and_then(|t| t.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_owned));
    let version = first_line.as_deref().and_then(version_in);
    let amd = first_line.as_deref().is_some_and(|l| l.to_ascii_lowercase().contains("amd"))
        || wide.join(AMD_ONLY_SHADER).is_file();
    let shown = version.map(|(a, b, c)| format!("{a}.{b}.{c}"));
    let min = cat.min_launcher.as_deref().and_then(parse_version);
    let max = cat.max_launcher.as_deref().and_then(parse_version);
    let want = cat.max_launcher.clone().unwrap_or_else(|| cat.base.trim_start_matches('v').to_owned());
    let fail = |message: String| LauncherCheck { version: shown.clone(), amd, ok: false, message };
    if amd {
        return fail(format!(
            "This is an AMD build of the launcher. Mods aren't available for AMD builds yet: they need the main (NVIDIA) v{want} release."
        ));
    }
    if !wide.is_dir() {
        return fail(format!("Your launcher is too old for mods. Update it to v{want} first (its release page, the FULL or UPDATE zip), then come back."));
    }
    match version {
        Some(v) if min.is_some_and(|m| v < m) => fail(format!(
            "Your launcher is v{}, which is too old for mods. Update it to v{want} first, then come back.",
            shown.clone().unwrap_or_default()
        )),
        Some(v) if max.is_some_and(|m| v > m) => fail(format!(
            "Your launcher is v{}, newer than this mod build (made for v{want}). A mod build for your version isn't out yet.",
            shown.clone().unwrap_or_default()
        )),
        Some(_) => LauncherCheck { version: shown.clone(), amd, ok: true, message: format!("Launcher v{} found: works with mods.", shown.clone().unwrap_or_default()) },
        None => LauncherCheck {
            version: None,
            amd,
            ok: true,
            message: format!("Couldn't read your launcher's version, but its files look new enough. Made for v{want}."),
        },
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

fn ini_path(root: &Path) -> PathBuf {
    root.join("mods.ini")
}

fn read_switches(root: &Path) -> BTreeMap<String, bool> {
    let mut out = BTreeMap::new();
    let Ok(text) = fs::read_to_string(ini_path(root)) else { return out };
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

fn write_switch(root: &Path, group: &str, key: &str, on: bool) -> Result<(), String> {
    let path = ini_path(root);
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
    let root = config.root.filter(|r| launcher_exe_in(&r.join("bin")).is_some());
    let exe = root.as_ref().and_then(|r| launcher_exe_in(&r.join("bin")));
    let hash = exe.as_ref().and_then(|e| exe_hash(app, e));
    let installed = hash.as_ref().and_then(|h| {
        if catalog.package.as_ref().is_some_and(|p| p.exe_sha256.eq_ignore_ascii_case(h)) {
            Some(catalog.version.clone())
        } else {
            catalog.previous.iter().find(|k| k.exe_sha256.eq_ignore_ascii_case(h)).map(|k| k.version.clone())
        }
    });
    let up_to_date = installed.as_deref() == Some(catalog.version.as_str()) && catalog.package.is_some();
    let exe_name = exe.as_ref().and_then(|e| e.file_name()).map(|n| n.to_string_lossy().into_owned());
    let running = exe_name.as_deref().is_some_and(process_running);
    let scripts = root.as_deref().map(start_scripts).unwrap_or_default();
    let start = config
        .start
        .as_ref()
        .filter(|p| p.is_file())
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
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
        switches: root.as_deref().map(read_switches).unwrap_or_default(),
        ini: root.as_ref().map(|r| ini_path(r).display().to_string()),
        launcher: root.as_deref().map(|r| check_launcher(r, &catalog)),
        catalog,
        catalog_source: source,
    }
}

fn root_or_err(app: &App) -> Result<PathBuf, String> {
    app.config
        .lock()
        .unwrap()
        .root
        .clone()
        .filter(|r| launcher_exe_in(&r.join("bin")).is_some())
        .ok_or_else(|| "Pick your launcher folder first.".to_owned())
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
fn install_zip(progress: &dyn Fn(&str, u64, u64), root: &Path, zip_path: &Path) -> Result<(), String> {
    let file = fs::File::open(zip_path).map_err(|e| format!("Could not open the package: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("The package is not a valid zip: {e}"))?;

    // Which entries go where, checked before anything is touched.
    let mut plan: Vec<(usize, PathBuf)> = Vec::new();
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
        plan.push((i, rel));
    }
    if !plan.iter().any(|(_, r)| r.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"))) {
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
        rfd::FileDialog::new().set_parent(&window).set_title("Pick your launcher folder (the one with \"bin\" inside)").pick_folder()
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
    let root = root_or_err(&app)?;
    if !start_scripts(&root).contains(&name) {
        return Err("That start file is not in the launcher folder.".into());
    }
    let mut c = app.config.lock().unwrap();
    c.start = Some(root.join(name));
    save_config(&c)?;
    drop(c);
    Ok(status(&app))
}

#[tauri::command]
async fn set_switch(app: State<'_, App>, key: String, on: bool) -> Result<Status, String> {
    let root = root_or_err(&app)?;
    refuse_if_running(&app)?;
    let (cat, _) = app.catalog.lock().unwrap().clone();
    let group = cat
        .mods
        .iter()
        .find(|m| m.switches.iter().any(|s| s.key == key))
        .map(|m| m.name.clone())
        .ok_or("Unknown switch.")?;
    write_switch(&root, &group, &key, on)?;
    Ok(status(&app))
}

#[tauri::command]
async fn install_online(handle: AppHandle, app: State<'_, App>) -> Result<Status, String> {
    let _busy = begin(&app)?;
    let root = root_or_err(&app)?;
    refuse_if_running(&app)?;
    emit(&handle, "Checking for the newest version", 0, 0);
    let (cat, assets) = tauri::async_runtime::spawn_blocking(fetch_catalog).await.map_err(|e| e.to_string())??;
    *app.catalog.lock().unwrap() = (cat.clone(), "online");
    let check = check_launcher(&root, &cat);
    if !check.ok {
        return Err(check.message);
    }
    let pkg = cat.package.clone().ok_or("This release has no launcher download yet.")?;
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
        install_zip(&|s, d, t| emit(&h2, s, d, t), &root, &t2)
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
    let root = root_or_err(&app)?;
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
    let check = check_launcher(&root, &cat);
    if !check.ok {
        return Err(check.message);
    }
    let zp = zip_path.clone();
    let got = tauri::async_runtime::spawn_blocking(move || sha256_file(&zp)).await.map_err(|e| e.to_string())??;
    let known = cat.package.as_ref().is_some_and(|p| p.sha256.eq_ignore_ascii_case(&got));
    if !known && !force {
        return Ok(serde_json::json!({ "unknown": true, "path": zip_path.display().to_string() }));
    }
    let h2 = handle.clone();
    tauri::async_runtime::spawn_blocking(move || install_zip(&|s, d, t| emit(&h2, s, d, t), &root, &zip_path)).await.map_err(|e| e.to_string())??;
    Ok(serde_json::json!({ "status": status(&app) }))
}

#[tauri::command]
async fn restore(app: State<'_, App>) -> Result<Status, String> {
    let _busy = begin(&app)?;
    let root = root_or_err(&app)?;
    refuse_if_running(&app)?;
    restore_backup(&root)?;
    app.hashes.lock().unwrap().clear();
    Ok(status(&app))
}

#[tauri::command]
async fn play(app: State<'_, App>) -> Result<Status, String> {
    let root = root_or_err(&app)?;
    refuse_if_running(&app).map_err(|_| "The game is already running.".to_owned())?;
    let s = status(&app);
    let name = s.start.ok_or("No start file found in the launcher folder: pick one in Settings.")?;
    let script = root.join(&name);
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    std::process::Command::new(&script)
        .current_dir(&root)
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()
        .map_err(|e| format!("Could not start {name}: {e}"))?;
    Ok(status(&app))
}

#[tauri::command]
async fn open_folder(app: State<'_, App>) -> Result<(), String> {
    let root = root_or_err(&app)?;
    std::process::Command::new("explorer").arg(&root).spawn().map_err(|e| e.to_string())?;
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
            open_releases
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
        write_switch(&dir, "Classic Mode", "classic_mode.free_combat", true).unwrap();
        write_switch(&dir, "Classic Mode", "classic_mode.free_karma", false).unwrap();
        write_switch(&dir, "Classic Mode", "classic_mode.free_combat", false).unwrap();
        write_switch(&dir, "Other", "other.on", true).unwrap();
        let s = read_switches(&dir);
        assert_eq!(s.get("classic_mode.free_combat"), Some(&false));
        assert_eq!(s.get("classic_mode.free_karma"), Some(&false));
        assert_eq!(s.get("other.on"), Some(&true));
        let text = fs::read_to_string(ini_path(&dir)).unwrap();
        assert_eq!(text.matches("; Classic Mode").count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn install_keeps_one_backup_and_restore_puts_it_back() {
        let dir = std::env::temp_dir().join(format!("bbc-mm-inst-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join("bin").join("launcher.exe"), b"ORIGINAL").unwrap();
        assert_eq!(normalise_root(&dir.join("bin").join("launcher.exe")).unwrap(), dir);
        let make_zip = |name: &str, exe: &[u8]| {
            let zp = dir.join(name);
            let mut z = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("bin/launcher.exe", o).unwrap();
            z.write_all(exe).unwrap();
            z.start_file("bin/extra.dll", o).unwrap();
            z.write_all(b"EXTRA").unwrap();
            z.start_file("README.txt", o).unwrap();
            z.write_all(b"not copied").unwrap();
            z.finish().unwrap();
            zp
        };
        let none = |_: &str, _: u64, _: u64| {};
        install_zip(&none, &dir, &make_zip("a.zip", b"MODDED1")).unwrap();
        install_zip(&none, &dir, &make_zip("b.zip", b"MODDED2")).unwrap();
        assert_eq!(fs::read(dir.join("bin").join("launcher.exe")).unwrap(), b"MODDED2");
        assert!(!dir.join("README.txt").exists());
        // The backup still holds the first original, not the first install.
        assert_eq!(fs::read(dir.join(BACKUP_DIR).join("bin").join("launcher.exe")).unwrap(), b"ORIGINAL");
        restore_backup(&dir).unwrap();
        assert_eq!(fs::read(dir.join("bin").join("launcher.exe")).unwrap(), b"ORIGINAL");
        assert!(!dir.join("bin").join("extra.dll").exists());
        assert!(!dir.join(BACKUP_DIR).exists());
        // A package with a path outside its folder is refused before anything changes.
        let zp = dir.join("evil.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
        z.start_file("bin/../../evil.exe", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b"X").unwrap();
        z.finish().unwrap();
        assert!(install_zip(&none, &dir, &zp).is_err());
        assert!(!dir.join(BACKUP_DIR).exists());
        fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn launcher_versions_are_checked() {
        let mut cat = built_in_catalog();
        cat.min_launcher = Some("1.1.8".into());
        cat.max_launcher = Some("1.1.12".into());
        let dir = std::env::temp_dir().join(format!("bbc-mm-ver-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let wide = dir.join("bin").join("shader-replace").join(WIDE_SHADERS);
        fs::create_dir_all(dir.join("bin").join("shader-replace")).unwrap();
        let build = |line: &str| fs::write(dir.join("BUILD.txt"), format!("{line}\nmore\n")).unwrap();
        // Before v1.1.6: no second shader set.
        build("launcher v1.1.5 [Windows NVIDIA / Stable] - main bc11a62");
        assert!(!check_launcher(&dir, &cat).ok);
        fs::create_dir_all(&wide).unwrap();
        build("launcher v1.1.7 [Windows NVIDIA / Stable]");
        assert!(!check_launcher(&dir, &cat).ok);
        build("Launcher v1.1.12 (Windows NVIDIA)");
        let c = check_launcher(&dir, &cat);
        assert!(c.ok, "{c:?}");
        assert_eq!(c.version.as_deref(), Some("1.1.12"));
        build("Launcher v1.1.9 (Windows NVIDIA)");
        assert!(check_launcher(&dir, &cat).ok);
        build("Launcher v1.1.13 (Windows NVIDIA)");
        assert!(!check_launcher(&dir, &cat).ok);
        build("LAUNCHER v1.1.12-amd.2 - Windows (AMD Radeon) [Pre-release Test]");
        let c = check_launcher(&dir, &cat);
        assert!(!c.ok && c.amd);
        // No BUILD.txt: the files decide.
        fs::remove_file(dir.join("BUILD.txt")).unwrap();
        assert!(check_launcher(&dir, &cat).ok);
        fs::write(wide.join(AMD_ONLY_SHADER), b"x").unwrap();
        assert!(!check_launcher(&dir, &cat).ok);
        fs::remove_dir_all(&dir).unwrap();
    }
}
