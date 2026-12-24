//! Display translations only. English keys, saved identifiers and user data stay unchanged.
use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

use crate::lang_table::{ZH_EN, ZH_EN_TEMPLATES};
use crate::lang_table_ru::{RU_EN, RU_EN_TEMPLATES};

/// Automatic follows the game's live language (Russian -> RU, Chinese -> ZH, otherwise EN).
const AUTO: u8 = 0;
const ZH: u8 = 1;
const EN: u8 = 2;
const RU: u8 = 3;

static LANG: AtomicU8 = AtomicU8::new(AUTO);

/// `GetCurrentLanguage` (`0x14195FAC0`) reads the language set in game settings (`0x1471B8C70`),
/// else the Windows language cached at `0x1471B8C74`, else `en`.
const RVA_LANG_SET_READ: usize = 0x0221_7510;
const ENTRY_LANG_SET_READ: &[u8] = &[0x8B, 0x05, 0x5A, 0x17, 0xFA, 0x04, 0x89, 0x01, 0xC3];
const RVA_LANG_SET: usize = 0x071B_8C70;
const RVA_LANG_SYSTEM_CMP: usize = 0x0221_7538;
const ENTRY_LANG_SYSTEM_CMP: &[u8] = &[
    0x3B, 0x05, 0x36, 0x17, 0xFA, 0x04, 0x74, 0x06, 0x89, 0x05, 0x2E, 0x17, 0xFA, 0x04,
];
const RVA_LANG_SYSTEM: usize = 0x071B_8C74;

const fn joaat(s: &[u8]) -> u32 {
    let mut h: u32 = 0;
    let mut i = 0;
    while i < s.len() {
        h = h.wrapping_add(s[i] as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

const LANG_EN: u32 = joaat(b"en");
const LANG_RU: u32 = joaat(b"ru");
const LANG_ZH_HANS: u32 = joaat(b"zh-hans");
const LANG_ZH_HANT: u32 = joaat(b"zh-hant");

static GAME_BASE: AtomicUsize = AtomicUsize::new(0);
/// 0 = not checked yet, 1 = verified 1.0.2.1 layout, 2 = unsupported layout.
static GAME_LANG_STATE: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ActiveLang {
    En = 0,
    Zh = 1,
    Ru = 2,
}

pub fn install(base: usize) {
    GAME_BASE.store(base, Ordering::Release);
}

fn read_checked<T: Copy>(addr: usize) -> Option<T> {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
        PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE,
        PAGE_WRITECOPY, VirtualQuery,
    };
    if addr < 0x10000 {
        return None;
    }
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let queried = unsafe {
        VirtualQuery(
            addr as *const _,
            &mut mbi,
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if queried == 0 || mbi.State != MEM_COMMIT {
        return None;
    }
    let p = mbi.Protect;
    if (p & (PAGE_NOACCESS | PAGE_GUARD)) != 0 {
        return None;
    }
    let readable = (p
        & (PAGE_READONLY
            | PAGE_READWRITE
            | PAGE_WRITECOPY
            | PAGE_EXECUTE_READ
            | PAGE_EXECUTE_READWRITE
            | PAGE_EXECUTE_WRITECOPY))
        != 0;
    if !readable {
        return None;
    }
    let region_end = (mbi.BaseAddress as usize).saturating_add(mbi.RegionSize);
    if addr.saturating_add(std::mem::size_of::<T>()) > region_end {
        return None;
    }
    Some(unsafe { std::ptr::read_volatile(addr as *const T) })
}

fn game_lang_hash() -> u32 {
    let base = GAME_BASE.load(Ordering::Acquire);
    if base == 0 || GAME_LANG_STATE.load(Ordering::Acquire) == 2 {
        return LANG_EN;
    }
    if GAME_LANG_STATE.load(Ordering::Acquire) == 0 {
        let same = |rva: usize, entry: &[u8]| {
            entry
                .iter()
                .enumerate()
                .all(|(i, &b)| read_checked::<u8>(base + rva + i) == Some(b))
        };
        if !(same(RVA_LANG_SET_READ, ENTRY_LANG_SET_READ)
            && same(RVA_LANG_SYSTEM_CMP, ENTRY_LANG_SYSTEM_CMP))
        {
            GAME_LANG_STATE.store(2, Ordering::Release);
            return LANG_EN;
        }
        GAME_LANG_STATE.store(1, Ordering::Release);
    }
    let set = read_checked::<u32>(base + RVA_LANG_SET).unwrap_or(0);
    if set != 0 {
        set
    } else {
        read_checked::<u32>(base + RVA_LANG_SYSTEM)
            .filter(|&h| h != 0)
            .unwrap_or(LANG_EN)
    }
}

pub fn mode() -> u8 {
    LANG.load(Ordering::Relaxed)
}

pub fn active() -> ActiveLang {
    match mode() {
        ZH => ActiveLang::Zh,
        EN => ActiveLang::En,
        RU => ActiveLang::Ru,
        _ => match game_lang_hash() {
            LANG_RU => ActiveLang::Ru,
            LANG_ZH_HANS | LANG_ZH_HANT => ActiveLang::Zh,
            _ => ActiveLang::En,
        },
    }
}

pub fn active_id() -> u8 {
    active() as u8
}

pub fn is_translated() -> bool {
    active() != ActiveLang::En
}

pub fn is_zh() -> bool {
    active() == ActiveLang::Zh
}

pub fn is_ru() -> bool {
    active() == ActiveLang::Ru
}

pub fn mod_settings_title() -> &'static CStr {
    match active() {
        ActiveLang::Zh => c"模组设置",
        ActiveLang::Ru => c"Настройки модов",
        ActiveLang::En => c"Mod Settings",
    }
}

pub fn mod_settings_header() -> &'static CStr {
    match active() {
        ActiveLang::Zh => c"模组设置",
        ActiveLang::Ru => c"НАСТРОЙКИ МОДОВ",
        ActiveLang::En => c"MOD SETTINGS",
    }
}

fn lang_file() -> Option<PathBuf> {
    Some(crate::switches::resolved_ini_path()?.with_file_name("bbc-language.txt"))
}

fn parse_mode(s: &str) -> u8 {
    match s.trim().to_ascii_lowercase().as_str() {
        "en" => EN,
        "zh" => ZH,
        "ru" => RU,
        _ => AUTO,
    }
}

pub fn load() {
    let choice = lang_file().and_then(|p| std::fs::read_to_string(p).ok());
    LANG.store(parse_mode(choice.as_deref().unwrap_or_default()), Ordering::Relaxed);
}

fn save(index: usize) {
    let (mode, contents) = match index {
        1 => (ZH, "zh\n"),
        2 => (EN, "en\n"),
        3 => (RU, "ru\n"),
        _ => (AUTO, "auto\n"),
    };
    LANG.store(mode, Ordering::Relaxed);
    if let Some(path) = lang_file()
        && let Err(e) = std::fs::write(&path, contents)
    {
        tracing::warn!("Could not save interface language: {e}");
    }
}

fn exact_map_zh() -> &'static HashMap<&'static str, &'static str> {
    static M: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    M.get_or_init(|| ZH_EN.iter().chain(EXTRA_EXACT).map(|&(zh, en)| (en, zh)).collect())
}

fn exact_map_ru() -> &'static HashMap<&'static str, &'static str> {
    static M: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    M.get_or_init(|| RU_EN.iter().map(|&(ru, en)| (en, ru)).collect())
}

static EXTRA_EXACT: &[(&str, &str)] = &[
    ("中性基线", "Neutral baseline"),
    ("内置起始预设不能重命名", "built-in starter presets cannot be renamed"),
    ("预设名称不能为空", "preset name cannot be empty"),
    ("面部预设名称不能为空", "face preset name cannot be empty"),
    ("模组设置", "Mod Settings"),
    ("上耳（右）", "Upper Ear (Right)"),
    ("上耳（左）", "Upper Ear (Left)"),
    ("保存新身材预设（输入名称）", "Save New Body Preset (Type Name)"),
    ("保存新面部预设（输入名称）", "Save New Face Preset (Type Name)"),
    (
        "删除自定义预设（请选择自定义预设）",
        "Delete Custom Preset (Select Custom)",
    ),
    ("删除面部预设（请选择已保存的）", "Delete Face Preset (Select Saved)"),
    ("唇妆", "Lips"),
    ("唇彩", "Lip Gloss"),
    ("唇部穿孔", "Lip Piercing"),
    ("头部 / 颈部纹身", "Head / Neck Tattoo"),
    ("妆容预设", "Makeup Preset"),
    ("开（极端）", "ON (Extreme)"),
    ("当前", "Current"),
    ("手指甲", "Fingernails"),
    ("手部 / 手指纹身", "Hand / Finger Tattoo"),
    ("新身材预设", "New Body Preset"),
    ("新面部预设", "New Face Preset"),
    ("清除所有妆容（按移除）", "Clear All Makeup (Remove)"),
    ("牙齿 / 牙套", "Teeth / Grills"),
    ("眉部穿孔（右）", "Eyebrow Piercing (R)"),
    ("眉部穿孔（左）", "Eyebrow Piercing (L)"),
    ("睫毛颜色", "Eyelash Color"),
    ("移除所有体毛（光滑）", "Remove All Body Hair (Smooth)"),
    ("肤色", "Skin Tone"),
    ("胡须颜色", "Facial Hair Color"),
    ("胸部 / 腹部纹身", "Chest / Stomach Tattoo"),
    ("脚趾甲", "Toenails"),
    ("自定义", "Custom"),
    (
        "重命名身材预设（请选择自定义预设）",
        "Rename Body Preset (Select Custom)",
    ),
    ("重命名面部预设（请先保存一个）", "Rename Face Preset (Save One First)"),
    ("鼻部穿孔", "Nose Piercing"),
    ("语言", "Language"),
    ("界面语言", "Interface Language"),
    ("自动（跟随游戏语言）", "Auto (follows game language)"),
    (
        "选择界面语言。自动模式会跟随游戏语言设置。",
        "Choose the interface language. Auto follows the game's language setting.",
    ),
    ("在 Jack of Hearts 打卡上班", "Clock In at Jack of Hearts"),
    ("在 Delights Cabaret 打卡上班", "Clock In at Delights Cabaret"),
    ("在 NINE1NINE 打卡上班", "Clock In at NINE1NINE"),
    ("回到舞池", "Return to Floor"),
    ("开始笼舞表演", "Start Cage Show"),
    ("下一个笼舞动作", "Next Cage Dance"),
    ("上台跳舞", "Dance on Stage"),
    (
        "脱衣舞俱乐部 VIP 特殊服务（Jason）",
        "Strip Club VIP Happy Ending (Jason)",
    ),
    ("按住接受特殊服务（免费）", "Hold for Happy Ending (Free)"),
    ("关", "Off"),
    ("开", "On"),
    ("表情动作", "EMOTES"),
    ("电锯", "Chainsaw"),
    ("手柄按键绑定", "CONTROLLER KEYBINDS"),
    ("键盘与鼠标按键绑定", "KEYBOARD & MOUSE KEYBINDS"),
    ("显示按键绑定", "SHOW KEYBINDS"),
    ("按键绑定", "KEYBINDS"),
    ("Jason 身材预设", "Jason Body Presets"),
    (
        "关闭后保留 Jason 在游戏中的体型和肌肉水平。仍会保留已选择的预设并应用面部调整。",
        "Turn off to keep Jason's in-game physique and muscle level. His saved preset stays selected and face edits still apply.",
    ),
    ("自由移动场景", "Free Scene Movement"),
    (
        "允许场景穿过墙壁、家具和地面。选择重置位置即可返回。默认关闭。",
        "Allow whole-scene movement through walls, furniture and floors. Use Reset Position to return. Off by default.",
    ),
    ("Jason 与 Lucia 的互动提示", "Jason & Lucia Prompts"),
    (
        "显示 Jason 与 Lucia 之间的共度时光、家具、墙壁和车辆提示。关闭后仍可使用送回家、快捷键和其他联系人。",
        "Show Spend Time, furniture, wall and car prompts between Jason and Lucia. Turning this off keeps Send Home, manual shortcuts and other contacts available.",
    ),
    ("陌生人（Jason 的手机）", "Strangers (Jason's Phone)"),
    (
        "Jason 搭讪后保存联系人。仅截取游戏窗口中的一张头像，保存在本机。关闭可隐藏应用并停止保存。",
        "Save contacts after Jason flirts. Takes one portrait from the game window only. Stored on this PC. Turn off to hide the app and stop saving.",
    ),
    ("脱衣舞俱乐部工作（Lucia）", "Strip Club Job (Lucia)"),
    (
        "在 Jack of Hearts、Delights Cabaret 或 NINE1NINE 打卡上班。返回舞池后仍在上班，打卡下班即可结束。",
        "Clock in at Jack of Hearts, Delights Cabaret or NINE1NINE. Return to Floor keeps your shift active. Clock Out ends it.",
    ),
    (
        "按住 Xbox 手柄上的 X 或键盘上的 B 接受私人舞蹈中的邀请。在 Jack of Hearts，将剩余现金花到 250 美元或以下。在 Delights 和 NINE1NINE 给四次小费即可免费。仅在本机读取游戏界面的小块区域。",
        "Hold X on Xbox or B on the keyboard to accept a private dance offer. At Jack of Hearts, spend down to $250. At Delights and NINE1NINE, four tips make the offer free. Reads small areas of the game HUD locally.",
    ),
    ("场景未能启动，未扣款。", "Could not start scene. No payment taken."),
    (
        "没有安全的返回位置。请从主舞池重新开始。",
        "No safe return. Start a new dance from the main floor.",
    ),
    ("未能找到两名笼舞表演者。", "Could not find both cage performers."),
    ("Delights 笼舞", "DELIGHTS CAGE"),
    ("免费 VIP 特殊服务", "FREE VIP HAPPY ENDING"),
    (
        "按住 X（Xbox）或 B（键盘）接受。",
        "Hold X (Xbox) or B (keyboard) to accept.",
    ),
    ("下一个表情动作", "Next Emote Move"),
    ("神情：妩媚微笑", "Mood: Flirty Smile"),
];

static EXTRA_TEMPLATES: &[(&str, &str)] = &[
    ("按住接受特殊服务（+${}）", "Hold for Happy Ending (+${})"),
    (
        "为 {} 在游戏内创建的自定义身材预设。",
        "Custom body preset created in-game for {}.",
    ),
    (
        "在游戏内通过 VI OBody 为 {target_label} 保存的自定义身材预设。",
        "Custom body preset saved in-game via VI OBody for {target_label}.",
    ),
    ("未找到预设 {old_slug:?}", "preset {old_slug:?} not found"),
    ("{}：{}（{}/{}）", "{}: {} ({}/{})"),
    ("Jason 睾丸：{} {:.0}%", "Jason Balls: {} {:.0}%"),
    ("Jason 粗度：{} {:.0}%", "Jason Girth: {} {:.0}%"),
    ("Jason 长度：{} {:.0}%", "Jason Length: {} {:.0}%"),
    ("Jason 龟头：{} {:.0}%", "Jason Glans: {} {:.0}%"),
    ("{zh_prefix}：加载中...", "{prefix}: Loading..."),
    ("上唇：{} {:+.0}%", "Upper Lip: {} {:+.0}%"),
    ("下唇：{} {:+.0}%", "Lower Lip: {} {:+.0}%"),
    ("保存身材预设：{}", "Save Body Preset: {target}"),
    ("保存面部预设：{}", "Save Face Preset: {target}"),
    ("删除自定义预设：{}", "Delete Custom Preset: {}"),
    ("删除面部预设：{}", "Delete Face Preset: {fname}"),
    ("唇宽：{} {:+.0}%", "Lip Width: {} {:+.0}%"),
    ("唇部饱满度：{} {:+.0}%", "Lip Fullness: {} {:+.0}%"),
    ("嘴角：{} {:+.0}%", "Lip Corners: {} {:+.0}%"),
    ("大腿骨骼：{} {:.0}%", "Thigh Bone: {} {:.0}%"),
    ("将 {} 重置为原版", "Reset {} to Stock"),
    ("小腿骨骼：{} {:.0}%", "Calf Bone: {} {:.0}%"),
    ("已保存面部预设：{}！", "SAVED FACE: {}!"),
    ("已保存：{}！", "SAVED: {}!"),
    ("已创建面部预设：{}！", "CREATED FACE: {}!"),
    ("已创建：{}！", "CREATED: {}!"),
    ("晒痕：{} {:.0}%", "Tanlines: {} {:.0}%"),
    ("橘皮组织：{} {:.0}%", "Cellulite: {} {:.0}%"),
    ("生长纹：{} {:.0}%", "Stretchmarks: {} {:.0}%"),
    ("确认删除 {}？（按 A）", "Confirm Delete {}? (Press A)"),
    (
        "确认删除面部预设 {}？（按 A）",
        "Confirm Delete Face {fname}? (Press A)",
    ),
    ("胸部骨骼：{} {:.0}%", "Breast Bone: {} {:.0}%"),
    ("腰部骨骼：{} {:.0}%", "Waist Bone: {} {:.0}%"),
    ("臀部骨骼：{} {:.0}%", "Butt Bone: {} {:.0}%"),
    ("解除滑块上限：{}", "Uncapped Limits: {}"),
    ("身体汗液：{} {:.0}%", "Body Sweat: {} {:.0}%"),
    ("身体油光：{} {:.0}%", "Body Oil: {} {:.0}%"),
    ("身材预设：{} [已保存]", "Body Preset: {} [SAVED]"),
    ("重命名身材预设：{}", "Rename Body Preset: {}"),
    ("重命名面部预设：{}", "Rename Face Preset: {fname}"),
    ("面绘不透明度：{} {:.0}%", "Facepaint Opacity: {} {:.0}%"),
    ("面部预设：{fname} [已保存]", "Face Preset: {fname} [SAVED]"),
];

struct Template {
    source: Vec<&'static str>,
    target: Vec<&'static str>,
}

fn split_template(t: &'static str) -> Vec<&'static str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{'
            && let Some(rel) = t[i..].find('}')
        {
            parts.push(&t[start..i]);
            i += rel + 1;
            start = i;
            continue;
        }
        i += 1;
    }
    parts.push(&t[start..]);
    parts
}

fn templates_zh() -> &'static Vec<Template> {
    static T: OnceLock<Vec<Template>> = OnceLock::new();
    T.get_or_init(|| {
        ZH_EN_TEMPLATES
            .iter()
            .chain(EXTRA_TEMPLATES.iter())
            .map(|(z, e)| Template {
                source: split_template(e),
                target: split_template(z),
            })
            .collect()
    })
}

fn templates_ru() -> &'static Vec<Template> {
    static T: OnceLock<Vec<Template>> = OnceLock::new();
    T.get_or_init(|| {
        RU_EN_TEMPLATES
            .iter()
            .map(|(r, e)| Template {
                source: split_template(e),
                target: split_template(r),
            })
            .collect()
    })
}

fn apply_templates(input: &str, list: &[Template]) -> Option<String> {
    // Best match: among all matching templates take the one with the longest literal text
    let mut best: Option<(usize, String)> = None;
    for t in list {
        let source = &t.source;
        let target = &t.target;
        if source.len() != target.len() || source.len() < 2 {
            continue;
        }
        let mut rest = input;
        if !rest.starts_with(source[0]) || !rest.ends_with(source[source.len() - 1]) {
            continue;
        }
        let mut captures: Vec<&str> = Vec::with_capacity(source.len() - 1);
        rest = &rest[source[0].len()..];
        let mut ok = true;
        for idx in 1..source.len() {
            let part = source[idx];
            if idx == source.len() - 1 {
                if !rest.ends_with(part) {
                    ok = false;
                    break;
                }
                captures.push(&rest[..rest.len() - part.len()]);
            } else if part.is_empty() {
                captures.push("");
            } else if let Some(pos) = rest.find(part) {
                captures.push(&rest[..pos]);
                rest = &rest[pos + part.len()..];
            } else {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        let literal_len: usize = source.iter().map(|p| p.len()).sum();
        if best.as_ref().is_some_and(|(len, _)| *len >= literal_len) {
            continue;
        }
        let mut out = String::new();
        out.push_str(target[0]);
        for (i, cap) in captures.iter().enumerate() {
            out.push_str(cap);
            if i + 1 < target.len() {
                out.push_str(target[i + 1]);
            }
        }
        best = Some((literal_len, out));
    }
    best.map(|(_, s)| s)
}

fn translate_for(lang: ActiveLang, s: &str) -> Cow<'_, str> {
    match lang {
        ActiveLang::En => Cow::Borrowed(s),
        ActiveLang::Zh => {
            if let Some(&zh) = exact_map_zh().get(s) {
                Cow::Borrowed(zh)
            } else if let Some(zh) = apply_templates(s, templates_zh()) {
                Cow::Owned(zh)
            } else {
                Cow::Borrowed(s)
            }
        }
        ActiveLang::Ru => {
            if let Some(&ru) = exact_map_ru().get(s) {
                Cow::Borrowed(ru)
            } else if let Some(ru) = apply_templates(s, templates_ru()) {
                Cow::Owned(ru)
            } else {
                Cow::Borrowed(s)
            }
        }
    }
}

pub fn tr(s: &str) -> Cow<'_, str> {
    translate_for(active(), s)
}

/// Only dictionary entries can occupy permanent storage. Dynamic labels and
/// formatted messages are copied by their caller, never interned here.
fn static_map_zh() -> &'static HashMap<&'static str, CString> {
    static MAP: OnceLock<HashMap<&'static str, CString>> = OnceLock::new();
    MAP.get_or_init(|| {
        exact_map_zh()
            .iter()
            .filter_map(|(&en, &zh)| CString::new(zh).ok().map(|cs| (en, cs)))
            .collect()
    })
}

fn static_map_ru() -> &'static HashMap<&'static str, CString> {
    static MAP: OnceLock<HashMap<&'static str, CString>> = OnceLock::new();
    MAP.get_or_init(|| {
        exact_map_ru()
            .iter()
            .filter_map(|(&en, &ru)| CString::new(ru).ok().map(|cs| (en, cs)))
            .collect()
    })
}

pub fn static_label(s: &'static CStr) -> &'static CStr {
    let map = match active() {
        ActiveLang::En => return s,
        ActiveLang::Zh => static_map_zh(),
        ActiveLang::Ru => static_map_ru(),
    };
    if let Ok(key) = s.to_str()
        && let Some(value) = map.get(key)
    {
        return value.as_c_str();
    }
    s
}

pub fn register_choice() {
    crate::switches::register_choice(crate::switches::Choice {
        group: "Language",
        key: "bbc.language",
        label: "Interface Language",
        help: "Choose the interface language. Auto follows the game's language setting.",
        values: || {
            vec![
                "Auto (follows game language)".into(),
                "简体中文".into(),
                "English".into(),
                "Русский".into(),
            ]
        },
        get: || mode() as usize,
        set: save,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_overrides_are_explicit() {
        assert_eq!(parse_mode(""), AUTO);
        assert_eq!(parse_mode("unknown"), AUTO);
        assert_eq!(parse_mode("en\r\n"), EN);
        assert_eq!(parse_mode("ZH\n"), ZH);
        assert_eq!(parse_mode("ru\n"), RU);
    }

    #[test]
    fn language_hashes_match_game() {
        assert_eq!(LANG_EN, 0x0865_9ED8);
        assert_eq!(LANG_ZH_HANS, 0xB451_36C5);
        assert_eq!(LANG_ZH_HANT, 0x1A5A_82DA);
        assert_ne!(LANG_RU, 0);
        assert_ne!(LANG_RU, LANG_EN);
    }

    #[test]
    fn dynamic_text_does_not_grow_static_storage() {
        let count_zh = static_map_zh().len();
        let count_ru = static_map_ru().len();
        assert_eq!(translate_for(ActiveLang::Zh, "Interface Language"), "界面语言");
        assert_eq!(translate_for(ActiveLang::Ru, "Interface Language"), "Язык интерфейса");
        assert_eq!(
            translate_for(ActiveLang::Zh, "Hold for Happy Ending (+$150)"),
            "按住接受特殊服务（+$150）"
        );
        assert_eq!(
            translate_for(ActiveLang::Ru, "Hold for Happy Ending (+$150)"),
            "Удерживайте для VIP-финала (+$150)"
        );
        for i in 0..2048 {
            let title = format!("Test artist 🎶 {i}");
            assert_eq!(translate_for(ActiveLang::Zh, &title), title);
            assert_eq!(translate_for(ActiveLang::Ru, &title), title);
        }
        assert_eq!(static_map_zh().len(), count_zh);
        assert_eq!(static_map_ru().len(), count_ru);
        assert!(count_zh <= ZH_EN.len() + EXTRA_EXACT.len());
        assert!(count_ru <= RU_EN.len());
    }
}
