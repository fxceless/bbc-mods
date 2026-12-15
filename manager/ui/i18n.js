"use strict";

/*
 * BBC Mod Manager localization (Simplified Chinese overlay).
 *
 * Loaded as a plain same-origin script before app.js so it works under the
 * manager's CSP (default-src 'self'). Nothing here fetches or evaluates remote
 * code, and no online translation service is used.
 *
 * Two layers:
 *   1. UI_ZH      - manager interface strings, keyed by their English source
 *                   text. `t(english)` returns the original English string
 *                   unchanged unless the active language is "zh"; with "zh" it
 *                   returns the Chinese value (falling back to English for
 *                   unknown keys). `{name}` placeholders are interpolated.
 *   2. CATALOG_ZH - mod-catalog overlay keyed by mod id / switch key. The
 *                   backend / online catalog stays authoritative and is only
 *                   overlaid at render time; unknown mods, switches, tags and
 *                   English-only fields fall back to the catalog text.
 *
 * Backend messages that are normally visible (launcher status, patch details,
 * progress stages, command errors) are translated at the display layer by
 * localizeBackend()/localizeProgressStage(), with rare diagnostics left in
 * English and passed through untouched.
 */

(function () {
  // ------------------------------------------------------------------ UI strings

  const UI_ZH = {
    // Window / titlebar / tabs / static HTML
    "BBC Mod Manager": "BBC 模组管理器",
    "MOD MANAGER": "模组管理器",
    "Minimize": "最小化",
    "Close": "关闭",
    "Mods": "模组",
    "Install": "安装",
    "Settings": "设置",
    "Your launcher folder": "启动器文件夹",
    "Mod support": "模组支持",
    "Pick your mods": "选择你的模组",
    "Remove mod support": "移除模组支持",
    "Pick a <b>LARP</b> (<b>bin\\larp.exe</b>), <b>VODKA</b> (<b>vodka.exe</b>), or <b>JAXE</b> (<b>bin\\jaxe.exe</b>) folder. No launcher yet?":
      "请选择 <b>LARP</b>（<b>bin\\larp.exe</b>）、<b>VODKA</b>（<b>vodka.exe</b>）或 <b>JAXE</b>（<b>bin\\jaxe.exe</b>）文件夹。还没有启动器？",
    "Get LARP": "获取 LARP",
    "Get VODKA": "获取 VODKA",
    "Get JAXE": "获取 JAXE",
    "Update LARP": "更新 LARP",
    "Browse": "浏览",
    "Manual install (.zip)": "手动安装（.zip）",
    "Go to mods": "前往模组",
    "Restore": "恢复",
    "Switch mods on and off here, or in game: pause menu › <b>Mod Settings</b>.":
      "在此处或游戏内切换模组：暂停菜单 › <b>模组设置</b>。",
    "Removes installed mod DLLs (or restores backed-up launcher files). Your mod choices in mods.ini and custom-radios stay untouched.":
      "移除已安装的模组 DLL（或恢复备份的启动器文件）。你在 mods.ini 中的模组选择和 custom-radios 不受影响。",
    "Play": "开始游戏",
    "Cancel": "取消",
    "OK": "确定",
    "Not picked yet": "尚未选择",

    // Keybind edits / misc toasts
    "KB+M bound {action} → {value}": "键鼠已绑定 {action} → {value}",
    "Controller bound {action} → {value}": "手柄已绑定 {action} → {value}",
    "Unsupported key: {key}": "不支持的按键：{key}",

    // Pester warning banner
    "Pester & Fappages UI Art Patch isn't applied yet — Pester will show placeholder cards & icons until patched.":
      "Pester 与 Fappages 界面美术补丁尚未应用——在打补丁之前，Pester 会显示占位卡片和图标。",
    "Click to jump to VISF → Pester & Fappages UI Art Patch": "点击跳转到 VISF → Pester 与 Fappages 界面美术补丁",
    "Open VISF": "打开 VISF",
    "Patching…": "正在打补丁…",
    "Apply Now": "立即应用",
    "Later": "稍后",

    // Mod list / values
    "Included": "已包含",
    "Not installed": "未安装",
    "Off": "关",
    "On": "开",
    "{n} of {total} on": "已开启 {n} / {total}",
    "MOD": "模组",
    "Launcher folder not picked": "尚未选择启动器文件夹",
    "Needs stock": "需要原版",
    " (Universal)": "（通用 DLL）",
    "Update ready": "有可用更新",
    "Mod support not installed": "未安装模组支持",
    "Running": "运行中",
    "Open VODKA": "打开 VODKA",
    "Needs {label}": "需要先开启 {label}",
    "Switches": "开关",

    // Mods tab notices
    "First, show the manager where your launcher is.": "首先，请告诉管理器你的启动器在哪里。",
    "Set up": "去设置",
    "Install Stock LARP": "安装原版 LARP",
    "Your bin\\larp.exe has older compiled-in mods, which blocks new Universal mods (like Custom Radio). Swap in stock larp.exe (keeps mods, custom radios & saves):":
      "你的 bin\\larp.exe 含有较旧的编译内置模组，会阻止新的通用模组（如自定义电台）加载。请换回原版 larp.exe（保留模组、自定义电台和存档）：",
    "Mod support isn't installed yet, so these switches do nothing in game.":
      "模组支持尚未安装，因此这些开关在游戏内不会生效。",
    "Update Manager to v{version}": "将管理器更新到 v{version}",
    "BBC Mod Manager v{version} is available.": "BBC Mod Manager v{version} 已发布。",
    "Update Mods to v{version}": "将模组更新到 v{version}",
    "Your installed mod files are outdated (missing newer mods/fixes). Update to v{version}:":
      "你已安装的模组文件已过期（缺少较新的模组/修复）。请更新到 v{version}：",
    "The game is running. Change mods in the pause menu › Mod Settings, or close the game to change them here.":
      "游戏正在运行。请在暂停菜单 › 模组设置 中更改模组，或关闭游戏后在此更改。",
    "Included with mod support. Press ESC in game: you'll find it below Settings.":
      "随模组支持一同安装。游戏内按 ESC：你会在「设置」下方找到它。",
    "Comes with mod support: install it on the Install tab.": "随模组支持提供：请在「安装」标签页安装。",
    "Close the game first, or use the pause menu › Mod Settings.": "请先关闭游戏，或使用暂停菜单 › 模组设置。",
    "Pick your launcher folder first (Install tab).": "请先选择启动器文件夹（安装标签页）。",
    "Turn on {label} first.": "请先开启 {label}。",
    "Apply Pester & Fappages UI Art Patch?": "应用 Pester 与 Fappages 界面美术补丁？",
    "VISF is now ON, but the Pester & Fappages UI Art Patch isn't applied yet. Without it, Pester shows stock placeholder cards & icons instead of the 20 AI portraits and custom Pester/Fappages phone icons.\n\nApply it now (~0.4 seconds, backs up ttdb_ui.ttpf.bbc-orig automatically)?":
      "VISF 现已开启，但 Pester 与 Fappages 界面美术补丁尚未应用。若不应用，Pester 会显示原版占位卡片和图标，而不是 20 张 AI 头像和自定义的 Pester/Fappages 手机图标。\n\n现在应用（约 0.4 秒，自动备份 ttdb_ui.ttpf.bbc-orig）？",

    // Mod extras: radio / body studio / VISF patches
    "Station Editor": "电台编辑器",
    "Edit Radio Stations": "编辑电台",
    "Opened Custom Radio Station Editor.": "已打开自定义电台编辑器。",
    "Opens Edit-Radio-Stations.cmd to add YouTube playlists, Local Music folders, and view Free Spotify setup (no text editing needed).":
      "打开 Edit-Radio-Stations.cmd，可添加 YouTube 播放列表、本地音乐文件夹并查看免费 Spotify 设置（无需编辑文本）。",
    "Open custom-radios folder": "打开 custom-radios 文件夹",
    "Opens your custom-radios folder in Explorer to drop MP3/WAV/FLAC songs or edit stations.ini.":
      "在资源管理器中打开 custom-radios 文件夹，可放入 MP3/WAV/FLAC 歌曲或编辑 stations.ini。",
    "CBBE / HIMBO / BodySlide Preset Installer": "CBBE / HIMBO / BodySlide 预设安装器",
    "Open Preset Installer": "打开预设安装器",
    "Opened VI Body Preset Installer.": "已打开 VI 体型预设安装器。",
    "Opens VI-Body-Preset-Installer.exe to drag & drop Skyrim CBBE / 3BA / BHUNP / UNP / HIMBO / OBody .xml or .zip presets (adds onto your installed library without overwriting).":
      "打开 VI-Body-Preset-Installer.exe，可拖放 Skyrim 的 CBBE / 3BA / BHUNP / UNP / HIMBO / OBody .xml 或 .zip 预设（添加到已安装预设库，不会覆盖现有预设）。",
    "Open presets folder": "打开预设文件夹",
    "Opens mods/body_studio/presets in Explorer.": "在资源管理器中打开 mods/body_studio/presets。",
    "WIP Compatibility Notice: Having other mods enabled alongside VISF may potentially cause bugs or conflicts. If you run into issues, disable other mods while using VISF. More partners and options are coming in future updates.":
      "开发中兼容性提示：同时启用其他模组与 VISF 可能导致错误或冲突。如果遇到问题，请在使用 VISF 时禁用其他模组。未来的更新会带来更多伴侣和选项。",
    "Mandy Body & Pester UI Art: VISF automatically equips Mandy's skin-tone-matched vagina & nipples at runtime — click the 1-click patchers below for Pester's 20 AI portraits + custom Pester/Fappages phone icons and Mandy's matching chest areolas.":
      "曼迪身体与 Pester 界面美术：VISF 会在运行时自动装备与曼迪肤色匹配的阴道和乳头——点击下方的一键补丁，即可获得 Pester 的 20 张 AI 头像、自定义 Pester/Fappages 手机图标以及曼迪匹配的胸部乳晕。",
    "Pester & Fappages UI Art Patch": "Pester 与 Fappages 界面美术补丁",
    "Patched — 20 Pester AI profile portraits + custom Pester (flame) & Fappages (\"FP\") phone icons installed.":
      "已打补丁 — 已安装 20 张 Pester AI 资料头像以及自定义 Pester（火焰）和 Fappages（\"FP\"）手机图标。",
    "Not patched — stock GTA 6 has placeholder icons/cards. Click Apply below (takes ~0.4s, backs up original automatically).":
      "未打补丁 — 原版 GTA 6 使用占位图标/卡片。点击下方「应用」（约 0.4 秒，自动备份原文件）。",
    "Pick your GTA 6 game folder to patch Pester portraits & custom phone app icons.":
      "选择你的 GTA 6 游戏文件夹，以修补 Pester 头像和自定义手机应用图标。",
    "Apply Pester & Fappages UI Patch": "应用 Pester 与 Fappages 界面补丁",
    "Backs up data\\ttdb\\ui\\ttdb_ui.ttpf (.bbc-orig) and patches ONLY 22 unused slots with 20 Pester AI portraits + custom Pester & Fappages phone icons.":
      "备份 data\\ttdb\\ui\\ttdb_ui.ttpf（.bbc-orig），且仅用 20 张 Pester AI 头像和自定义 Pester/Fappages 手机图标修补 22 个未使用的槽位。",
    "Restoring…": "正在恢复…",
    "Restore Original UI Archive": "恢复原始界面档案",
    "Restores the untouched stock ttdb_ui.ttpf from ttdb_ui.ttpf.bbc-orig.":
      "从 ttdb_ui.ttpf.bbc-orig 恢复未修改的原版 ttdb_ui.ttpf。",
    "Mandy Skin & Areola Texture Patch": "曼迪皮肤与乳晕贴图补丁",
    "Patched — Mandy's chest skin has tone-matched rosy-tan areolas.":
      "已打补丁 — 曼迪的胸部皮肤已带有与其肤色匹配的玫瑰棕色乳晕。",
    "Not patched — stock GTA 6 has no painted areolas on Mandy. Click Apply below (backs up original automatically).":
      "未打补丁 — 原版 GTA 6 的曼迪没有绘制乳晕。点击下方「应用」（自动备份原文件）。",
    "Pick your GTA 6 game folder to patch Mandy's chest texture.":
      "选择你的 GTA 6 游戏文件夹，以修补曼迪的胸部贴图。",
    "Apply Mandy Areola Patch": "应用曼迪乳晕补丁",
    "Backs up data\\ttdb\\peds\\ttdb_peds_1_3.ttpf (.bbc-orig) and patches ONLY Mandy's chest diffuse (#988) with rosy-tan areolas.":
      "备份 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf（.bbc-orig），且仅用玫瑰棕色乳晕修补曼迪的胸部漫反射贴图（#988）。",
    "Restore Original Texture": "恢复原始贴图",
    "Restores the untouched stock ttdb_peds_1_3.ttpf from ttdb_peds_1_3.ttpf.bbc-orig.":
      "从 ttdb_peds_1_3.ttpf.bbc-orig 恢复未修改的原版 ttdb_peds_1_3.ttpf。",
    "Change GTA 6 Folder": "更改 GTA 6 文件夹",
    "Pick GTA 6 Folder": "选择 GTA 6 文件夹",
    "Pick your GTA 6 game folder (the folder containing data\\ttdb\\peds\\ttdb_peds_1_3.ttpf).":
      "选择你的 GTA 6 游戏文件夹（包含 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf 的文件夹）。",

    // VISF controls & keybinds
    "VISF Controls & Keybinds (Live Hot-Reload)": "VISF 控制与按键绑定（实时热重载）",
    "Keyboard + Mouse": "键盘 + 鼠标",
    "Controller (Xbox / PlayStation)": "手柄（Xbox / PlayStation）",
    "Mandy Hangout & Bootycall Prompts": "曼迪共度时光与应召提示",
    "Scene Controls": "场景控制",
    "Positioning & Erection": "位置调整与勃起",
    "Orbit Camera (Keyboard)": "环绕镜头（键盘）",
    "Mandy Hangout & Bootycall (Controller)": "曼迪共度时光与应召（手柄）",
    "Scene Controls (Controller)": "场景控制（手柄）",
    "Positioning & Erection (Controller)": "位置调整与勃起（手柄）",
    "Spend Time With Mandy (Initiate)": "与曼迪共度时光（发起）",
    "Send Mandy Home (Dismiss)": "送曼迪回家（遣散）",
    "Open Choice Dialog": "打开选项对话框",
    "Quick Start / Replay": "快速开始 / 重播",
    "End Scene": "结束场景",
    "Next Stage": "下一阶段",
    "Previous Stage": "上一阶段",
    "Switch Animation Pack": "切换动画包",
    "Speed Up": "加速",
    "Speed Down": "减速",
    "Cycle Camera": "切换镜头",
    "Cycle Outfit": "切换服装",
    "Hold to Move / Lift / Rotate Scene (WASD + Mouse)": "按住以移动 / 抬起 / 旋转场景（WASD + 鼠标）",
    "Cycle Move Target": "切换移动目标",
    "Move Forward": "向前移动",
    "Move Back": "向后移动",
    "Move Left": "向左移动",
    "Move Right": "向右移动",
    "Move Up": "向上移动",
    "Move Down": "向下移动",
    "Rotate Left": "向左旋转",
    "Rotate Right": "向右旋转",
    "Reset Position": "重置位置",
    "Erection Angle Up": "勃起角度上调",
    "Erection Angle Down": "勃起角度下调",
    "Orbit Left": "向左环绕",
    "Orbit Right": "向右环绕",
    "Orbit Up": "向上环绕",
    "Orbit Down": "向下环绕",
    "Zoom In": "拉近",
    "Zoom Out": "拉远",
    "Hold to Move / Lift / Rotate Scene": "按住以移动 / 抬起 / 旋转场景",
    "Reset Scene Position": "重置场景位置",
    "Native prompt keycap bind — press or combine keys from your bindings.ini ({keys}) (Esc to cancel)...":
      "原生提示键帽绑定 — 请按下或组合你 bindings.ini 中的按键（{keys}）（Esc 取消）...",
    "Press a key, hold Alt/Ctrl/Shift + key, click RMB/MMB/Mouse4/Mouse5, or scroll wheel (Esc to cancel)...":
      "按下一个按键，按住 Alt/Ctrl/Shift + 按键，点击 RMB/MMB/Mouse4/Mouse5，或滚动滚轮（Esc 取消）...",
    "Tap any button for a singular bind, or hold any button + press a second for a combo (Esc to cancel)...":
      "轻按任意手柄按键可绑定单个按键，或按住一个按键再按另一个组成组合键（Esc 取消）...",
    "Pick a controller preset or click any bind below — tap one button (e.g. Y) or hold one + press another for any combo (e.g. LB+Y, LT+X, L3+Y). Saves to intimacy-keys.ini and applies live in-game.":
      "选择手柄预设或点击下方任意绑定——轻按一个按键（例如 Y），或按住一个再按另一个组成组合键（例如 LB+Y、LT+X、L3+Y）。会保存到 intimacy-keys.ini 并在游戏内实时生效。",
    "Pick a KB+M preset or click any bind below — tap a key, hold Ctrl/Shift/Alt + key for a combo (e.g. Ctrl+E, Ctrl+R), click Mouse4/Mouse5/MMB/RMB, or scroll wheel. Spend Time & Send Home use native bindings.ini keycap icons.":
      "选择键鼠预设或点击下方任意绑定——按下按键、按住 Ctrl/Shift/Alt + 按键组成组合键（例如 Ctrl+E、Ctrl+R）、点击 Mouse4/Mouse5/MMB/RMB，或滚动滚轮。「共度时光」和「送回家」使用原生 bindings.ini 键帽图标。",
    "Default (Full KB)": "默认（完整键盘）",
    "TKL / 60% (No Numpad)": "TKL / 60%（无小键盘）",
    "VODKA-Safe (No F7/F10)": "VODKA 安全（无 F7/F10）",
    "VODKA + TKL": "VODKA + TKL",
    "Applied {preset} keybinds.": "已应用 {preset} 键位预设。",
    "None": "无",
    "{mod}+… (or release)": "{mod}+…（或松开）",
    "Press key / mouse…": "请按键 / 鼠标…",
    "Game Prompt": "游戏原生按键",
    "Already using Game Prompt": "已在用游戏原生按键",
    "Reset to None / Game Prompt": "重置为无 / 游戏原生按键",
    "Standard (LB Actions / RB Move)": "标准（LB 动作 / RB 移动）",
    "Swapped (RB Actions / LB Move)": "交换（RB 动作 / LB 移动）",
    "Applied {preset} controller binds.": "已应用 {preset} 手柄预设。",
    "{button}+… (or release)": "{button}+…（或松开）",
    "Press button…": "请按手柄按键…",

    // Install tab
    "LARP (Browse...)": "LARP（浏览...）",
    "VODKA (Browse...)": "VODKA（浏览...）",
    "JAXE (Browse...)": "JAXE（浏览...）",
    "Detected:": "已检测到：",
    "Change": "更改",
    "Older compiled-in modded larp.exe detected — click Install Stock LARP (v{version}) so Universal mods like Custom Radio load properly (keeps mods, custom radios & saves).":
      "检测到较旧的编译内置模组版 larp.exe——请点击“安装原版 LARP”（v{version}），以便通用模组（如自定义电台）正常加载（保留模组、自定义电台和存档）。",
    "Install Stock v{version}": "安装原版 v{version}",
    "LARP v{current} installed — v{latest} is out (updates LARP while keeping your mods, custom radios & saves).":
      "已安装 LARP v{current}——v{latest} 已发布（更新 LARP 时保留你的模组、自定义电台和存档）。",
    "Update to v{latest}": "更新到 v{latest}",
    "LARP v{current} — up to date with larpcity/larp.": "LARP v{current}——已与 larpcity/larp 同步为最新。",
    "VODKA{version} detected — use VODKA Launcher for VODKA updates & launching (your BBC mods stay intact automatically).":
      "检测到 VODKA{version}——请使用 VODKA Launcher 进行 VODKA 更新和启动（你的 BBC 模组会自动保持完好）。",
    "JAXE{version} detected — mods are managed here without changing any JAXE file. JAXE updates through its own launcher.":
      "检测到 JAXE{version}——这里管理模组时不会更改任何 JAXE 文件。JAXE 通过自己的启动器更新。",
    " (Universal DLL — survives VODKA updates)": "（通用 DLL — 可在 VODKA 更新后保留）",
    " (Universal DLL — JAXE)": "（通用 DLL — JAXE）",
    " (Universal DLL — survives LARP updates)": "（通用 DLL — 可在 LARP 更新后保留）",
    "Pick your launcher folder first.": "请先选择你的启动器文件夹。",
    "Older compiled-in modded larp.exe is still in bin\\ — click Install/Update (restores backup) or Install Stock LARP in Step 1 so Custom Radio loads.":
      "bin\\ 中仍是较旧的编译内置模组版 larp.exe——请点击“安装/更新”（恢复备份）或步骤 1 中的“安装原版 LARP”，以便自定义电台加载。",
    "Installed: v{version}{mode}. You're all set.": "已安装：v{version}{mode}。一切就绪。",
    "Installed mod exe does not match this LARP version. Update or install universal mod support.":
      "已安装的模组 exe 与此 LARP 版本不匹配。请更新或安装通用模组支持。",
    "Outdated mod files installed{mode}. Update to v{version} to get all latest mods & fixes.":
      "已安装的模组文件已过期{mode}。更新到 v{version} 以获取所有最新模组与修复。",
    "v{version}{mode} installed. v{latest} is out.": "已安装 v{version}{mode}。v{latest} 已发布。",
    "Not installed: the launcher exe in place is stock (or changed by a launcher update).":
      "未安装：当前启动器 exe 为原版（或因启动器更新而改变）。",
    "Not installed.": "未安装。",
    "Update": "更新",
    "Reinstall": "重新安装",
    "Downloads and installs mod support automatically from github.com/fxceless/bbc-mods.":
      "从 github.com/fxceless/bbc-mods 自动下载并安装模组支持。",
    "JAXE updates are handled by JAXE itself, and bin\\jaxe.exe is never replaced.":
      "JAXE 由自身负责更新，且绝不会替换 bin\\jaxe.exe。",
    "Leaves vodka.exe untouched so future VODKA updates keep your mods working.":
      "不改动 vodka.exe，因此未来的 VODKA 更新不会影响你的模组。",
    "Leaves bin\\larp.exe untouched so future LARP updates keep your mods working.":
      "不改动 bin\\larp.exe，因此未来的 LARP 更新不会影响你的模组。",
    "Original files are backed up in bbc-backup first so you can restore anytime.":
      "原始文件会先备份到 bbc-backup，方便你随时恢复。",
    "Show the manager the LARP, VODKA, or JAXE folder you play from.":
      "告诉管理器你用来游玩的 LARP、VODKA 或 JAXE 文件夹。",
    "Updates LARP directly from larpcity/larp while keeping mods, launch.ps1/series-x.cmd/options.ini settings, custom radios, saves and shader cache intact.":
      "直接从 larpcity/larp 更新 LARP，同时保留模组、launch.ps1/series-x.cmd/options.ini 设置、自定义电台、存档和着色器缓存。",
    "Installs mod support into your LARP, VODKA, or JAXE folder.":
      "将模组支持安装到你的 LARP、VODKA 或 JAXE 文件夹。",
    "Pick which mods are on.": "选择要开启的模组。",
    "Removes mod DLLs or restores backed-up original launcher files.":
      "移除模组 DLL，或恢复备份的原始启动器文件。",

    // Settings
    "Start the game with": "启动游戏时使用",
    "Which of your start files (or VODKA Launcher) the Play button uses.":
      "「开始游戏」按钮使用的启动文件（或 VODKA Launcher）。",
    "Launcher folder": "启动器文件夹",
    "The LARP, VODKA, or JAXE folder you play from. Mod choices are saved in mods.ini there.":
      "你用来游玩的 LARP、VODKA 或 JAXE 文件夹。模组选择会保存在其中的 mods.ini。",
    "Updates": "更新",
    "Check for newer mod packages and newer upstream LARP releases from github.com/larpcity/larp.":
      "检查较新的模组包以及 github.com/larpcity/larp 上较新的 LARP 发布。",
    "About": "关于",
    "What this program does and doesn't do.": "这个程序做什么、不做什么。",
    "Language": "界面语言",
    "The language used by the manager interface. Changes apply immediately.":
      "管理器界面使用的语言，切换后立即生效。",
    "Choose the language used by the BBC Mod Manager interface.":
      "选择 BBC Mod Manager 界面使用的语言。",
    "Use English for the manager interface.": "使用英文管理器界面。",
    "Use Chinese for the manager interface.": "使用中文管理器界面。",
    "No start files (.cmd, .bat, or vodka-launcher.exe) were found in your launcher folder.":
      "在启动器文件夹中未找到启动文件（.cmd、.bat 或 vodka-launcher.exe）。",
    "Start files found": "找到的启动文件",
    "In use": "使用中",
    "Play runs {name}.": "「开始游戏」会运行 {name}。",
    "Folder": "文件夹",
    "Mod choices file": "模组选择文件",
    "Launcher program": "启动器程序",
    "Open folder": "打开文件夹",
    "Opens the launcher folder in Explorer.": "在资源管理器中打开启动器文件夹。",
    "Pick a different launcher folder.": "选择其他启动器文件夹。",
    "Mod list": "模组列表",
    "Online: newest release (fxceless/bbc-mods)": "在线：最新发布（fxceless/bbc-mods）",
    "Built in (not checked online yet)": "内置（尚未联网检查）",
    "Newest mod pack": "最新模组包",
    " (Universal DLL)": "（通用 DLL）",
    " (no download yet)": "（暂无下载）",
    "No": "无",
    "Outdated ({mode}) → v{version} available": "已过期（{mode}）→ 可更新到 v{version}",
    "v{version} ({mode})": "v{version}（{mode}）",
    "Installed mods": "已安装模组",
    "VODKA launcher": "VODKA 启动器",
    "{prefix}update via VODKA Launcher (BBC mods stay intact)":
      "{prefix}请通过 VODKA Launcher 更新（BBC 模组会保持完好）",
    "JAXE launcher": "JAXE 启动器",
    "{prefix}JAXE updates through its own launcher.":
      "{prefix}JAXE 通过自己的启动器更新。",
    "Upstream LARP": "上游 LARP",
    "v{current} → v{latest} available": "v{current} → v{latest} 可用",
    "v{current} (up to date)": "v{current}（已是最新）",
    "Not checked yet": "尚未检查",
    "Manager version": "管理器版本",
    " → v{version} available": " → v{version} 可用",
    " (up to date)": "（已是最新）",
    "Auto-update mods: On": "自动更新模组：开",
    "Auto-update mods: Off": "自动更新模组：关",
    "When on, automatically downloads and installs newer mod packs from fxceless/bbc-mods on launch.":
      "开启后，启动时会自动从 fxceless/bbc-mods 下载并安装较新的模组包。",
    "Check for updates": "检查更新",
    "Checks fxceless/bbc-mods and larpcity/larp for newer releases.":
      "检查 fxceless/bbc-mods 和 larpcity/larp 是否有较新的发布。",
    "Downloads and installs the newest mod DLLs and packs into your launcher folder.":
      "下载最新的模组 DLL 和包并安装到你的启动器文件夹。",
    "Downloads and replaces BBC Mod Manager, then restarts.":
      "下载并替换 BBC Mod Manager，然后重启。",
    "Mod releases": "模组发布页",
    "Opens the BBC Mods release page in your browser.": "在浏览器中打开 BBC Mods 发布页面。",
    "LARP releases": "LARP 发布页",
    "Opens github.com/larpcity/larp/releases in your browser.":
      "在浏览器中打开 github.com/larpcity/larp/releases。",
    "VODKA releases": "VODKA 发布页",
    "Opens github.com/skuza-oss/vodka/releases in your browser.":
      "在浏览器中打开 github.com/skuza-oss/vodka/releases。",
    "JAXE project": "JAXE 项目",
    "Opens the JAXE project page in your browser.":
      "在浏览器中打开 JAXE 项目页面。",
    "BBC Mod Manager puts the mods' launcher build in place, keeps a backup of what it replaces, and switches mods on and off. Downloads come only from the mods' own GitHub release page, and every download is checked (sha256) before anything is changed. It needs no administrator rights, changes nothing outside your launcher folder, and runs nothing in the background.":
      "BBC Mod Manager 会放置模组所需的启动器构建文件、备份被替换的文件，并负责开启和关闭模组。下载只来自模组自己的 GitHub 发布页面，任何下载都会在更改前经过（sha256）校验。它不需要管理员权限，不会更改启动器文件夹之外的任何内容，也不会在后台运行任何程序。",
    "Free software under the GPL-3.0 licence. Fonts: Anton and Barlow Condensed (SIL Open Font License).":
      "依据 GPL-3.0 许可证发布的自由软件。字体：Anton 和 Barlow Condensed（SIL Open Font License）。",

    // Footer hints
    "Move": "移动",
    "Back": "返回",
    "Select": "选择",
    "Tabs": "标签页",
    "Launcher": "启动器",

    // Actions / banners / toasts / confirmations
    "Launcher folder set.": "已设置启动器文件夹。",
    "Switched to {family}.": "已切换到 {family}。",
    "GTA 6 game folder set.": "已设置 GTA 6 游戏文件夹。",
    "Close GTA 6 first before patching the texture file.": "请先关闭 GTA 6，再修补贴图文件。",
    "Apply Mandy Skin/Areola Patch?": "应用曼迪皮肤/乳晕补丁？",
    "Backs up data\\ttdb\\peds\\ttdb_peds_1_3.ttpf to ttdb_peds_1_3.ttpf.bbc-orig and patches ONLY Mandy's chest diffuse (#988) with tone-matched rosy-tan areolas (takes ~2 seconds). Lucia, Vicki, and all other textures stay untouched.":
      "将 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf 备份为 ttdb_peds_1_3.ttpf.bbc-orig，且仅用与肤色匹配的玫瑰棕色乳晕修补曼迪的胸部漫反射贴图（#988）（约 2 秒）。露西亚、维姬和所有其他贴图保持不变。",
    "Apply Patch": "应用补丁",
    "Mandy Areola Patch Applied": "曼迪乳晕补丁已应用",
    "Original backed up as ttdb_peds_1_3.ttpf.bbc-orig.": "原文件已备份为 ttdb_peds_1_3.ttpf.bbc-orig。",
    "Patch cancelled — no GTA 6 folder selected.": "补丁已取消——未选择 GTA 6 文件夹。",
    "Mandy Patch Failed": "曼迪补丁失败",
    "See the message on the right.": "请查看右侧的消息。",
    "Close GTA 6 first before restoring the texture file.": "请先关闭 GTA 6，再恢复贴图文件。",
    "Restore Original Texture?": "恢复原始贴图？",
    "Original Texture Restored": "原始贴图已恢复",
    "Mandy's texture is back to stock.": "曼迪的贴图已恢复为原版。",
    "Restore Failed": "恢复失败",
    "Close GTA 6 first before patching the UI archive.": "请先关闭 GTA 6，再修补界面档案。",
    "Backs up data\\ttdb\\ui\\ttdb_ui.ttpf to ttdb_ui.ttpf.bbc-orig and patches ONLY 22 unused slots with 20 AI Pester portraits plus custom Pester (flame) and Fappages (\"FP\") phone app icons (takes ~0.4 seconds). All stock UI and HUD textures stay untouched.":
      "将 data\\ttdb\\ui\\ttdb_ui.ttpf 备份为 ttdb_ui.ttpf.bbc-orig，且仅用 20 张 AI Pester 头像以及自定义 Pester（火焰）和 Fappages（\"FP\"）手机应用图标修补 22 个未使用的槽位（约 0.4 秒）。所有原版界面和 HUD 贴图保持不变。",
    "Pester & Fappages UI Patch Applied": "Pester 与 Fappages 界面补丁已应用",
    "Original backed up as ttdb_ui.ttpf.bbc-orig.": "原文件已备份为 ttdb_ui.ttpf.bbc-orig。",
    "Pester UI Patch Failed": "Pester 界面补丁失败",
    "Close GTA 6 first before restoring the UI archive.": "请先关闭 GTA 6，再恢复界面档案。",
    "Restore Original UI Archive?": "恢复原始界面档案？",
    "Original UI Archive Restored": "原始界面档案已恢复",
    "ttdb_ui.ttpf is back to stock.": "ttdb_ui.ttpf 已恢复为原版。",
    "Install stock LARP v{version}?": "安装原版 LARP v{version}？",
    "Update LARP to v{version}?": "将 LARP 更新到 v{version}？",
    "Downloads official stock LARP v{version} from github.com/larpcity/larp and updates your folder in place. Your Universal mods, mods.ini, custom radios, saves and shader cache stay untouched.":
      "从 github.com/larpcity/larp 下载官方原版 LARP v{version} 并就地更新你的文件夹。你的通用模组、mods.ini、自定义电台、存档和着色器缓存保持不变。",
    "Stock LARP v{version} ready": "原版 LARP v{version} 已就绪",
    "Your mods, custom radios and saves were kept.": "你的模组、自定义电台和存档均已保留。",
    "LARP update failed": "LARP 更新失败",
    "Starting": "正在启动",
    "Mod support installed": "模组支持已安装",
    "Pick your mods, then hit Play.": "选择你的模组，然后点击「开始游戏」。",
    "Install failed": "安装失败",
    "Nothing was changed. See the message on the right.": "未做任何更改。请查看右侧的消息。",
    "Unknown package": "未知的包",
    "This zip isn't the one the newest release lists, so it can't be checked. Only install it if you trust where it came from. Install anyway?":
      "此 zip 不是最新发布中列出的包，因此无法校验。只有在你信任其来源时才请安装。仍要安装吗？",
    "Install anyway": "仍然安装",
    "Restore the original?": "恢复原始文件？",
    "This puts back the launcher files that were there before mod support was installed. Your mod choices stay saved in mods.ini.":
      "这会恢复安装模组支持之前存在的启动器文件。你的模组选择仍保存在 mods.ini 中。",
    "Original restored": "已恢复原始文件",
    "Mod support is off. Install it again any time.": "模组支持已关闭。你可以随时重新安装。",
    "Pester & Fappages UI Art Patch Not Applied": "Pester 与 Fappages 界面美术补丁尚未应用",
    "VISF is enabled, but the Pester & Fappages UI Art Patch isn't applied yet (Pester will show stock placeholder cards and icons).\n\nClick Apply Now to patch in ~0.4 seconds before playing, or Launch Anyway.":
      "VISF 已启用，但 Pester 与 Fappages 界面美术补丁尚未应用（Pester 会显示原版占位卡片和图标）。\n\n点击「立即应用」可在开始游戏前用约 0.4 秒完成修补，或选择「仍然启动」。",
    "Launch Anyway": "仍然启动",
    "VODKA Launcher opened — click Play inside VODKA Launcher with your BBC mods active.":
      "VODKA Launcher 已打开——请在 VODKA Launcher 中点击「开始游戏」，并确保 BBC 模组已启用。",
    "The game opens in its own window.": "游戏会在自己的窗口中打开。",
    "Manager update failed": "管理器更新失败",
    "Mods auto-updated to v{version}": "模组已自动更新到 v{version}",
    "Latest mods from fxceless/bbc-mods are ready.": "来自 fxceless/bbc-mods 的最新模组已就绪。",
    "Auto-update failed — click Update Mods to retry.": "自动更新失败——请点击「更新模组」重试。",
    "v{version} is out — click Update Mods to install the latest DLLs.":
      "v{version} 已发布——请点击「更新模组」安装最新的 DLL。",
    "Mods are up to date.": "模组已是最新。",
  };

  // Fallback translations for catalog tags that are not specific to one mod.
  const TAG_ZH = {
    "MENU": "菜单",
    "AUDIO": "音频",
    "WARDROBE": "衣柜",
    "GAMEPLAY": "玩法",
    "CAMERA": "镜头",
    "WIP": "开发中",
    "BODY": "体型",
  };

  // ------------------------------------------------------------------ catalog overlay

  const CATALOG_ZH = {
    "mod-settings": {
      name: "模组设置",
      tag: "菜单",
      description:
        "在暂停菜单（ESC）中「设置」正下方添加「模组设置」条目。下面的每个模组都会在其中拥有自己的标签页，让你在游玩时无需重启即可开启或关闭模组。你在此处或游戏内做出的选择都会保存到 mods.ini。",
    },
    "custom-radio": {
      name: "自定义电台与免费 Spotify",
      tag: "音频",
      description:
        "将原生 Spotify、YouTube 和本地音乐电台直接加入 GTA 6 的电台轮盘，在杰森的智能手机上新增原生电台应用（全屏播放器，带专辑封面、进度条和原生 A/十字键/R3/B 提示，兼容 VISF Pester 与 Fappages），并加入现实世界中的实体收音机（房屋/健身房内 25 米范围内的收音机，支持距离衰减和原生 Y 键音量）。特性包括专属自定义图标方块、原生电台名称、徒步耳机模式（可通过手机应用或 RB + 十字键下切换）、曲目切换与音量的原生帮助文本通知（徒步和载具内均可切换）、与 GTA 6 语言设置一致的 12 种游戏内语言、实时带边框的 Spotify 专辑封面、车载电台切换检测、与原版匹配的车载音量，以及通话和过场动画期间自动降低音量。电台轮盘：LT/RT 切歌，R3 音量，X 暂停——也可随时用 RB + 十字键右/左/下/R3 操作。",
      switches: {
        "custom_radio.on": {
          label: "自定义电台与免费 Spotify",
          help: "将你的 Spotify、YouTube 和本地音乐电台加入游戏内电台轮盘。点击下方「编辑电台」管理播放列表。",
        },
      },
    },
    "undress-wardrobe": {
      name: "脱衣、角色替换与衣柜",
      tag: "衣柜",
      description:
        "在装备轮盘中新增专用的「服装」标签页（武器 | 物品 | 服装——用 RB/Q 切换，可用 A/Cross/Enter 或十字键下即时切换上衣、胸罩/胸贴、下装、内裤、鞋子和配饰；同时支持按住和按住并释放两种装备轮盘模式），让露西亚可在暂停菜单 > 模组设置 > 脱衣 中扮演她自己、曼迪或维姬（保留每个角色各自的身形、皮肤、乳头/乳晕，以及为露西亚、曼迪和维姬精确匹配肤色的生殖器），下方还包含一键曼迪皮肤与乳晕贴图补丁（带自动备份与恢复），并在露西亚/曼迪/维姬的安全屋衣柜中新增「曼迪与维姬」混搭标签页，包含 33 套服装与单品。",
      switches: {
        "undress.on": {
          label: "脱衣轮盘（服装标签页）",
          help: "在装备轮盘中新增「服装」标签页（LB / Tab，用 RB / Q 切换；同时支持按住和按住并释放两种装备轮盘模式），可用 A / Cross / Enter 即时脱下或穿回单件服装。",
        },
        "wardrobe.mv_tab": {
          label: "曼迪与维姬衣柜标签页",
          help: "在露西亚/曼迪/维姬的安全屋衣柜中新增「曼迪与维姬」混搭标签页（33 套服装与单品）。",
        },
      },
    },
    "classic-mode": {
      name: "经典模式",
      tag: "玩法",
      description:
        "以老派方式游玩。枪支在任何地方都能使用；可使用原版 GTA 6 的撬锁/小游戏机制劫取任意车辆（包括社区车辆和上锁车辆），并会触发完整的警察警报；没有角色受剧情保护；你的选择不会损失声望；还可以在暂停菜单 > 模组设置 > 经典模式中即时把变差的露西亚/整体声望与关系重置为正值/满值。",
      switches: {
        "classic_mode.free_combat": {
          label: "自由战斗",
          help: "枪支在任何地方都能使用：禁武区、安全区和受保护目标不再阻止你开火。",
        },
        "classic_mode.steal_any_car": {
          label: "可劫取任意车辆",
          help: "使用原版 GTA 6 的撬锁/小游戏机制劫取任意车辆，包括社区车辆和上锁车辆（开启自由战斗时也会生效）。",
        },
        "classic_mode.kill_essential": {
          label: "允许击杀关键角色",
          help: "搭配自由战斗使用：其他主角、同伴和剧情角色可以受伤或死亡。",
        },
        "classic_mode.kill_allies": {
          label: "允许攻击任务盟友",
          help: "搭配自由战斗使用：任务中站在你一边的盟友也会成为可攻击目标。",
        },
        "classic_mode.free_karma": {
          label: "免除负面声望",
          help: "你的行为不会导致声望或关系下降。",
        },
        "classic_mode.reset_karma_positive": {
          label: "保持声望与关系满值",
          help: "读档时将杰森与露西亚的关系设为满值（100/100），并把所有声望/性情数值重置为最高正值（也可在暂停菜单 > 模组设置 > 经典模式中即时切换）。",
        },
      },
    },
    "first-person": {
      name: "第一人称",
      tag: "镜头",
      description:
        "在徒步和载具中提供第一人称镜头，作为游戏自身镜头选择器的第 4 种视角。按住十字键下 + X（键盘：按住 Z 或方向键下 + 空格）切换镜头，或按 F4。瞄准、射击以及上下车时都会保持第一人称。",
      switches: {
        "first_person.enabled": {
          label: "第一人称视角",
          help: "将第一人称添加为第 4 种镜头视角，徒步和载具均可使用：按住十字键下 + X 切换镜头，或按 F4。",
        },
      },
    },
    "chainsaw": {
      name: "电锯武器（开发中）",
      tag: "开发中",
      description:
        "开发中（WIP）——为 GTA 6 的武器轮盘加入一把原生、可游玩的汽油电锯武器（近战分区，与你的猎刀共存，拥有自定义 256×256 图标和「电锯」标签）。具备真实的 Vice City 二冲程拉绳启动、怠速和拉高转速音效，带拉绳启动曲柄的双手程序化手臂 IK、原地挥砍连招、向前突刺（按住 RT / 鼠标左键）、大范围水平横扫（按住 LT+RT / 鼠标右键+左键）、蹲姿支持，以及 GTA 6 原生的血腥/肢解、动脉喷血、载具火花和手柄振动。可随时在暂停菜单 > 模组设置 > 电锯 中配置槽位、分区、音量，或立即装备。开发中说明：一只手臂的轻微穿插仍在后续更新中完善。",
      switches: {
        "chainsaw.on": {
          label: "电锯武器",
          help: "在原生武器轮盘中启用可玩的汽油电锯（按住 RT/鼠标左键拉高转速并锯击；按住 LT+RT / 鼠标右键+左键进行大范围水平横扫）。",
        },
        "chainsaw.auto_grant": {
          label: "自动加入武器轮盘",
          help: "进入自由模式时，自动将电锯加入你的武器轮盘近战分区。",
        },
        "chainsaw.vfx": {
          label: "血液与火花特效",
          help: "触发 GTA 6 原生的血液喷溅、伤口贴花、载具金属火花和二冲程尾气烟雾。",
        },
        "chainsaw.rumble": {
          label: "手柄振动",
          help: "拉高转速和锯切目标时触发原生的手柄振动。",
        },
      },
    },
    "vi-body": {
      name: "VI CBBE — 体型工作室与裸体衣柜（露西亚、曼迪、维姬与杰森，杰森开发中）",
      tag: "体型",
      description:
        "支持露西亚、曼迪、维姬与杰森（开发中），并严格隔离男性/女性预设与滑块（独立仓库：github.com/fxceless/VICBBE）。在露西亚和杰森两人的安全屋衣柜中直接新增原生「体型工作室」标签页，提供实时 3D 体型滑块（露西亚/曼迪/维姬 31 个仅限女性的滑块行；杰森 34 个仅限男性的肌肉 + 解剖滑块行；零跨性别预设串用）、即时预设切换、菜单内的「保存新预设 / 保存预设 / 删除自定义预设」按钮、雕刻皮肤法线，以及全部 4 个角色「服装」正下方的原生「裸体」选项（会脱掉全部 42 件衣服、内衣、鞋履、帽子和首饰，内置独立包流式加载，并为露西亚、曼迪和维姬做生殖器白名单——在切换到体型工作室和退出时仍保持裸体）。请在下方运行一次一键曼迪乳晕补丁，为曼迪匹配胸部乳晕（VI CBBE 和 VISF 都需要）。包含 12 套入门预设（7 套女性 + 5 套杰森男性预设），以及 VI-Body-Preset-Installer.exe，可拖放任意 Skyrim CBBE / 3BA / BHUNP / UNP / HIMBO / OBody 的 .xml 或 .zip 预设，不会覆盖你现有的预设。",
      switches: {
        "vi_body.enabled": {
          label: "VI CBBE 体型工作室与裸体衣柜",
          help: "启用衣柜中的原生「体型工作室」标签页、「服装」→「裸体」选项，以及露西亚、曼迪、维姬和杰森（开发中）按角色自动加载体型预设。",
        },
        "vi_body.npcs": {
          label: "应用到世界与 VISF NPC",
          help: "同时将已分配的性别匹配预设应用到匹配的世界、过场动画和 VISF NPC（曼迪、维姬、露西亚、杰森）。",
        },
      },
    },
    "intimacy": {
      name: "VISF — VI 性爱框架（开发中）",
      tag: "开发中",
      description:
        "开发中（WIP）——面向 GTA 6 的原生双人动画与亲密互动框架，支持两位可玩主角（杰森与露西亚——包括角色替换后的曼迪与维姬；独立仓库：github.com/fxceless/VISF）。特性包括：可玩露西亚支持（联系人与 WhatUp! 中有 6 位剧情男性联系人，Fappages 男性版含 10 位男性应召伴侣，Pester 男性版含 12 位男性约会对象，与肤色匹配的男性 NPC 生殖器及 6 骨骼勃起姿态，男对女的舔阴/骑脸/69 追踪，42 槽位全脱，以及角色替换后曼迪/维姬的自动解剖结构）、杰森的曼迪（「水管工」水槽分支 + 应召电话）、20 位女性 Pester 约会对象与 10 位女性 Fappages 应召伴侣、15 个安全屋（含多层公寓）中的真实家具互动、公共区域与小巷墙壁、停放车辆内性爱与敞开车斗、真正的原生 REL_PLAYER_ALLY + CPedGroup 同伴 AI、可自定义的键鼠与手柄按键绑定，以及 14 个附带 .panim 包中的 135 个双人姿势（包含 5 个新的露西亚包）。警告：同时启用其他模组与 VISF 可能导致错误或冲突——如果遇到问题，请尝试在使用 VISF 时禁用其他模组。下方一键补丁：点击「应用 Pester 与 Fappages 界面补丁」获得全部 20 张 Pester AI 头像与自定义手机图标，点击「应用曼迪乳晕补丁」为曼迪获得匹配的玫瑰棕色胸部乳晕。",
      switches: {
        "intimacy.enabled": {
          label: "VISF — 亲密互动框架（开发中）",
          help: "VISF 总开关（默认关闭）。警告：同时运行其他模组可能引发 bug——遇到问题时请禁用其他模组。",
        },
        "intimacy.mandy_sink": {
          label: "曼迪的水槽任务",
          help: "在修好曼迪的水槽（Pipework / COM_KBOS_NEIGHB）后，提供一个原生选项，让你选择留下来陪曼迪。",
        },
        "intimacy.mandy_bootycall": {
          label: "曼迪手机联系人（应召电话）",
          help: "完成修理水管的任务后，将曼迪加入杰森的原生联系人与 WhatUp! 应用，让你可以在自由模式中随时给她发消息（可让她开车来接你，或走到安全屋门口；支持键鼠和手柄的原生提示按键）。",
        },
        "intimacy.auto_undress": {
          label: "自动脱去角色服装（曼迪肤色身体）",
          help: "自动为场景中的角色脱去服装，装备与曼迪肤色匹配的阴道和乳头，并在退出时恢复原来的服装。",
        },
        "intimacy.erect_pose": {
          label: "男性生殖器骨骼姿态",
          help: "在场景进行中调整杰森内嵌生殖器骨骼的姿态（小键盘 1/3 可实时调整角度）。",
        },
        "intimacy.breast_physics": {
          label: "胸部晃动物理效果",
          help: "为女性胸部骨骼启用实时 3D 弹簧阻尼物理。",
        },
        "intimacy.butt_physics": {
          label: "臀部晃动物理效果",
          help: "为女性臀部和骨盆骨骼启用实时 3D 弹簧阻尼物理。",
        },
        "intimacy.scene_camera": {
          label: "场景环绕与视角镜头",
          help: "在场景中允许按 F6 / LB+RB 循环切换自由环绕、杰森视角、曼迪视角和特写镜头。",
        },
        "intimacy.scene_toasts": {
          label: "场景状态提示",
          help: "开始场景或切换阶段、镜头/视角、速度或服装时显示屏幕提示（关闭可获得干净的 HUD）。",
        },
      },
    },
  };

  // ------------------------------------------------------------------ backend messages (display layer)

  // Exact matches for backend-provided text that is normally visible.
  const BACKEND_ZH = {
    // LauncherCheck messages without dynamic fields
    "This is an unsupported launcher family. Download LARP with the button below, set it up, then pick its folder here.":
      "这是不受支持的启动器系列。请用下方按钮下载 LARP，完成设置后在此选择其文件夹。",
    "This is an AMD build. Legacy launcher builds are NVIDIA-only; install a universal DLL mod package instead.":
      "这是 AMD 版本。旧版启动器构建仅支持 NVIDIA；请改为安装通用 DLL 模组包。",
    "This is an AMD build. Legacy launcher builds are made for NVIDIA builds.":
      "这是 AMD 版本。旧版启动器构建是为 NVIDIA 版本制作的。",
    "Couldn't read the BBC-CNF version from BUILD.txt.": "无法从 BUILD.txt 读取 BBC-CNF 版本。",

    // Patch detail strings (mandy_areola_patcher / pester_ui_patcher / inspect_*)
    "Pick your GTA 6 game folder (containing data\\ttdb\\peds\\ttdb_peds_1_3.ttpf) to apply Mandy's areola texture patch.":
      "选择你的 GTA 6 游戏文件夹（包含 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf），以应用曼迪乳晕贴图补丁。",
    "data\\ttdb\\peds\\ttdb_peds_1_3.ttpf was not found in that folder.":
      "在该文件夹中未找到 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf。",
    "Pick your GTA 6 game folder (containing data\\ttdb\\ui\\ttdb_ui.ttpf) to install Pester's 20 AI profile portraits and custom Pester & Fappages phone icons.":
      "选择你的 GTA 6 游戏文件夹（包含 data\\ttdb\\ui\\ttdb_ui.ttpf），以安装 Pester 的 20 张 AI 资料头像和自定义 Pester 与 Fappages 手机图标。",
    "data\\ttdb\\ui\\ttdb_ui.ttpf was not found in that folder.": "在该文件夹中未找到 data\\ttdb\\ui\\ttdb_ui.ttpf。",
    "data\\ttdb\\peds\\ttdb_peds_1_3.ttpf not found in that folder.":
      "在该文件夹中未找到 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf。",
    "Stock GTA 6 texture detected — ready to apply Mandy areola patch.":
      "检测到原版 GTA 6 贴图——可以应用曼迪乳晕补丁。",
    "Mandy skin/areola texture patch is installed.": "已安装曼迪皮肤/乳晕贴图补丁。",
    "data\\ttdb\\ui\\ttdb_ui.ttpf not found in that folder.": "在该文件夹中未找到 data\\ttdb\\ui\\ttdb_ui.ttpf。",
    "Patched — 20 Pester portraits + custom Pester & Fappages app icons installed.":
      "已打补丁 — 已安装 20 张 Pester 头像和自定义 Pester 与 Fappages 应用图标。",
    "Stock GTA 6 UI archive ready for 1-click Pester & Fappages UI art patch.":
      "原版 GTA 6 界面档案已就绪，可一键应用 Pester 与 Fappages 界面美术补丁。",
    "Outdated or partial UI patch detected — click Apply to install all 22 Pester & Fappages textures.":
      "检测到过期或不完整的界面补丁——点击「应用」安装全部 22 个 Pester 与 Fappages 贴图。",

    // Progress stages emitted by frontend and backend
    "Restoring stock launcher for Universal mods": "正在为通用模组恢复原版启动器",
    "Installing": "正在安装",
    "Done": "完成",
    "Updating LARP": "正在更新 LARP",
    "Checking larpcity/larp releases": "正在检查 larpcity/larp 发布",
    "Verifying LARP checksum": "正在验证 LARP 校验和",
    "Checking manager release": "正在检查管理器发布",
    "Verifying checksum": "正在验证校验和",
    "Checking for the newest version": "正在检查最新版本",
    "Downloading": "正在下载",
    "Checking the download": "正在检查下载内容",
    "Preparing Mandy areola patch": "正在准备曼迪乳晕补丁",
    "Restoring original texture": "正在恢复原始贴图",
    "Applying Pester & Fappages UI art patch": "正在应用 Pester 与 Fappages 界面美术补丁",
    "Restoring original UI archive": "正在恢复原始界面档案",
    "Starting": "正在启动",
    "Reading RDS5 header & texture #988 chunks...": "正在读取 RDS5 头和 #988 贴图分块...",
    "Decoding stock Mandy diffuse (BC7 512x1024 + 256x512)...":
      "正在解码原版曼迪漫反射贴图（BC7 512x1024 + 256x512）...",
    "Blending rosy-tan areolas in linear light...": "正在线性光下混合玫瑰棕色乳晕...",
    "Re-encoding changed BC7 Mode 6 blocks (mip0)...": "正在重新编码已更改的 BC7 Mode 6 分块（mip0）...",
    "Downsampling & encoding mip1 (256x512)...": "正在下采样并编码 mip1（256x512）...",
    "Downsampling & encoding mip2 (128x256)...": "正在下采样并编码 mip2（128x256）...",
    "Re-swizzling & zlib-compressing patched mip chunks...": "正在重新重排并 zlib 压缩已修补的 mip 分块...",
    "Writing patched ttdb_peds_1_3.ttpf (~920 MB)...": "正在写入已修补的 ttdb_peds_1_3.ttpf（约 920 MB）...",
    "Backing up original ttdb_peds_1_3.ttpf (.bbc-orig)...": "正在备份原始 ttdb_peds_1_3.ttpf（.bbc-orig）...",
    "Verifying patched archive...": "正在验证已修补的档案...",
    "Installing patched ttdb_peds_1_3.ttpf...": "正在安装已修补的 ttdb_peds_1_3.ttpf...",
    "Verifying original backup...": "正在验证原始备份...",
    "Restoring stock ttdb_peds_1_3.ttpf...": "正在恢复原版 ttdb_peds_1_3.ttpf...",
    "Inspecting ttdb_ui.ttpf headers & 22 target slots...": "正在检查 ttdb_ui.ttpf 头部和 22 个目标槽位...",
    "Writing patched ttdb_ui.ttpf (20 Pester portraits + 2 custom app icons)...":
      "正在写入已修补的 ttdb_ui.ttpf（20 张 Pester 头像 + 2 个自定义应用图标）...",
    "Saving untouched stock backup (ttdb_ui.ttpf.bbc-orig)...":
      "正在保存未修改的原版备份（ttdb_ui.ttpf.bbc-orig）...",
    "Pester & Fappages UI art patch complete.": "Pester 与 Fappages 界面美术补丁已完成。",
    "Restoring original stock ttdb_ui.ttpf from backup...": "正在从备份恢复原始 ttdb_ui.ttpf...",
    "Stock ttdb_ui.ttpf restored.": "已恢复原版 ttdb_ui.ttpf。",

    // Command errors with fixed text
    "That does not look like a LARP, VODKA, or JAXE folder. Pick the folder you play from (with \"bin\\larp.exe\", \"bin\\jaxe.exe\", or \"vodka.exe\").":
      "这看起来不是 LARP、VODKA 或 JAXE 文件夹。请选择你用来游玩的文件夹（包含 \"bin\\larp.exe\"、\"bin\\jaxe.exe\" 或 \"vodka.exe\"）。",
    "Modifier and key must be two different keys.": "修饰键和按键必须是两个不同的按键。",
    "Pick your launcher folder first.": "请先选择你的启动器文件夹。",
    "No release with a mod list was found yet.": "尚未找到包含模组列表的发布。",
    "No Windows LARP release found on larpcity/larp.": "在 larpcity/larp 上未找到 Windows 版 LARP 发布。",
    "Refused a download from an untrusted URL.": "已拒绝从不信任的 URL 下载。",
    "The package holds a file outside its own folder: refused.": "该包含有位于自身文件夹之外的文件：已拒绝。",
    "The package has neither universal mod DLLs (xinput1_4.dll + bbc_mods.dll) nor a launcher .exe in bin/.":
      "该包既没有通用模组 DLL（xinput1_4.dll + bbc_mods.dll），也没有 bin/ 中的启动器 .exe。",
    "The launcher is outside the picked folder.": "启动器位于所选文件夹之外。",
    "There is no backup to restore.": "没有可恢复的备份。",
    "The backup list is damaged.": "备份列表已损坏。",
    "LARP package contains an unsafe path.": "LARP 包中包含不安全的路径。",
    "This release archive does not contain bin/larp.exe.": "此发布压缩包中不包含 bin/larp.exe。",
    "Still working on the last job.": "上一项任务仍在进行中。",
    "Close the game first.": "请先关闭游戏。",
    "The game is already running.": "游戏已在运行。",
    "LARP auto-update only applies to LARP launcher folders (with a LARP BUILD.txt).":
      "LARP 自动更新仅适用于 LARP 启动器文件夹（含 LARP 的 BUILD.txt）。",
    "LARP download checksum mismatch; nothing was changed. Try again.":
      "LARP 下载校验和不匹配；未做任何更改。请重试。",
    "Unknown manager language. Use \"original\" or \"zh\".": "未知的管理器语言。请使用 \"original\" 或 \"zh\"。",
    "This release does not include a manager self-update.": "此发布不包含管理器自更新。",
    "The release is missing the manager executable.": "此发布缺少管理器可执行文件。",
    "Manager download checksum mismatch; update aborted.": "管理器下载校验和不匹配；更新已中止。",
    "That start file is not in your launcher folder.": "该启动文件不在你的启动器文件夹中。",
    "Unknown switch.": "未知的开关。",
    "This release has no download for your launcher yet.": "此发布尚无适用于你的启动器的下载。",
    "The release is missing its mod package download.": "此发布缺少模组包下载。",
    "The download doesn't match its checksum, so nothing was changed. Try again.":
      "下载内容与其校验和不匹配，因此未做任何更改。请重试。",
    "No start file (.cmd, .bat, or vodka-launcher.exe) found in your launcher folder: pick one in Settings.":
      "启动器文件夹中未找到启动文件（.cmd、.bat 或 vodka-launcher.exe）：请在「设置」中选择一个。",
    "That folder does not contain data\\ttdb\\peds\\ttdb_peds_1_3.ttpf. Pick your main GTA 6 game folder.":
      "该文件夹不包含 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf。请选择你的 GTA 6 主游戏文件夹。",
    "Close GTA 6 before patching the texture file.": "请在修补贴图文件前关闭 GTA 6。",
    "Close GTA 6 before restoring the texture file.": "请在恢复贴图文件前关闭 GTA 6。",
    "No GTA 6 game folder is configured yet.": "尚未配置 GTA 6 游戏文件夹。",
    "Close GTA 6 before patching the UI archive.": "请在修补界面档案前关闭 GTA 6。",
    "That folder does not contain data\\ttdb\\ui\\ttdb_ui.ttpf. Pick your main GTA 6 game folder.":
      "该文件夹不包含 data\\ttdb\\ui\\ttdb_ui.ttpf。请选择你的 GTA 6 主游戏文件夹。",
    "Close GTA 6 before restoring the UI archive.": "请在恢复界面档案前关闭 GTA 6。",
    "VI-Body-Preset-Installer.exe was not found in your launcher folder. Click Install / Update on the Install tab first.":
      "在启动器文件夹中未找到 VI-Body-Preset-Installer.exe。请先在「安装」标签页点击安装/更新。",
    "File is not an RDS5 archive (bad magic).": "文件不是 RDS5 档案（magic 标识错误）。",
    "Unexpected EOF while copying ttdb_ui.ttpf.": "复制 ttdb_ui.ttpf 时意外到达文件末尾。",
    "Unexpected EOF while copying archive bytes.": "复制档案字节时意外到达文件末尾。",
  };

  // Patterns for backend messages with dynamic fields. Each replacement is a
  // function so `$` in captured text is never interpreted.
  const BACKEND_PATTERNS = [
    // LauncherCheck messages
    [/^(.+) found: universal mod support adds xinput1_4\.dll \+ bbc_mods\.dll without touching jaxe\.exe, and the manager reads the game folder from jaxe\.ini\.$/,
      (m) => `${m[1]}：通用模组支持会添加 xinput1_4.dll + bbc_mods.dll，不会替换 jaxe.exe，且管理器会从 jaxe.ini 读取游戏目录。`],
    [/^(.+) found, but this manager has no universal mod package available yet — refresh online or install a universal DLL mod zip \(\.zip button below\)\.$/,
      (m) => `${m[1]}：但此管理器目前没有可用的通用模组包——请联网刷新，或安装通用 DLL 模组 zip（下方 .zip 按钮）。`],
    [/^(.+) found: universal mod support adds xinput1_4\.dll \+ bbc_mods\.dll without touching vodka\.exe, works with VODKA Launcher, and stays intact across VODKA updates\.$/,
      (m) => `${m[1]}：通用模组支持会添加 xinput1_4.dll + bbc_mods.dll，不会改动 vodka.exe，可与 VODKA Launcher 配合使用，并在 VODKA 更新后保持完好。`],
    [/^(.+) found: legacy launcher builds do not support VODKA — refresh online or install a universal DLL mod zip \(\.zip button below\)\.$/,
      (m) => `${m[1]}：旧版启动器构建不支持 VODKA——请联网刷新，或安装通用 DLL 模组 zip（下方 .zip 按钮）。`],
    [/^LARP v([\d.]+)( \(AMD\))? found: universal mod support works without replacing larp\.exe, and stays intact when you update LARP\.$/,
      (m) => `LARP v${m[1]}${m[2] ? "（AMD）" : ""}：通用模组支持无需替换 larp.exe 即可工作，并且在你更新 LARP 后仍保持完好。`],
    [/^LARP v([\d.]+) found: works with mods\. Installing puts LARP v([\d.]+) with the mods in its place \(your original is backed up\)\.$/,
      (m) => `LARP v${m[1]}：支持模组。安装时会把带有模组的 LARP v${m[2]} 放到相应位置（你的原文件会被备份）。`],
    [/^Your launcher is LARP v([\d.]+)\. A legacy launcher build for it isn't out yet(?: \(legacy builds out for LARP ([^)]*)\))? — you can still install a universal DLL mod zip \(\.zip button below\)\.$/,
      (m) => `你的启动器是 LARP v${m[1]}。适用于它的旧版启动器构建尚未发布${m[2] ? `（已有旧版构建的 LARP 版本：${m[2]}）` : ""}——你仍然可以安装通用 DLL 模组 zip（下方 .zip 按钮）。`],
    [/^Launcher found \((.*)\): universal mod support adds xinput1_4\.dll \+ bbc_mods\.dll without replacing your launcher exe\.$/,
      (m) => `找到启动器（${m[1]}）：通用模组支持会添加 xinput1_4.dll + bbc_mods.dll，不会替换你的启动器 exe。`],
    [/^CNF launcher found \((.*)\): installing puts BBC-CNF v([\d.]+) with the mods in its place \(your files are backed up\)\.$/,
      (m) => `找到 CNF 启动器（${m[1]}）：安装时会把带有模组的 BBC-CNF v${m[2]} 放到相应位置（你的文件会被备份）。`],
    [/^Your BBC-CNF is v([\d.]+): update it to v([\d.]+) first, then come back\.$/,
      (m) => `你的 BBC-CNF 是 v${m[1]}：请先将其更新到 v${m[2]}，然后再回来。`],
    [/^Your BBC-CNF is v([\d.]+), newer than this legacy mod build \(made for v([\d.]+)\)\.$/,
      (m) => `你的 BBC-CNF 是 v${m[1]}，比此旧版模组构建更新（该构建适用于 v${m[2]}）。`],
    [/^BBC-CNF v([\d.]+) found: works with mods\.$/, (m) => `找到 BBC-CNF v${m[1]}：支持模组。`],

    // Dynamic patch details / patcher errors
    [/^Could not open ttdb_peds_1_3\.ttpf: (.*)$/, (m) => `无法打开 ttdb_peds_1_3.ttpf：${m[1]}`],
    [/^Cannot open ttdb_ui\.ttpf: (.*)$/, (m) => `无法打开 ttdb_ui.ttpf：${m[1]}`],
    [/^Unexpected chunk count (\d+) \(expected (\d+)\)\.$/, (m) => `分块数量异常：${m[1]}（应为 ${m[2]}）。`],
    [/^Unrecognized texture #988 hash \((.*)\); refusing to overwrite\.$/, (m) => `无法识别 #988 贴图哈希（${m[1]}）；拒绝覆盖。`],
    [/^Could not create backup (.*): (.*)$/, (m) => `无法创建备份 ${m[1]}：${m[2]}`],
    [/^Could not finalize backup (.*): (.*)$/, (m) => `无法完成备份 ${m[1]}：${m[2]}`],
    [/^Could not swap out original file \(is GTA 6 running\?\): (.*)$/,
      (m) => `无法替换原文件（GTA 6 是否仍在运行？）：${m[1]}`],
    [/^Could not move patched file into place: (.*)$/, (m) => `无法将已修补的文件移动到正确位置：${m[1]}`],
    [/^No backup found at (.*)\.$/, (m) => `在 ${m[1]} 未找到备份。`],
    [/^Backup file is not the stock archive: (.*)$/, (m) => `备份文件不是原版档案：${m[1]}`],
    [/^Could not move patched file aside \(is GTA 6 running\?\): (.*)$/,
      (m) => `无法移开已修补的文件（GTA 6 是否仍在运行？）：${m[1]}`],
    [/^Could not restore original file: (.*)$/, (m) => `无法恢复原始文件：${m[1]}`],
    [/^Backup file (.*) does not exist\.$/, (m) => `备份文件 ${m[1]} 不存在。`],
    [/^Could not move ttdb_ui\.ttpf to backup \(is GTA 6 still running\?\): (.*)$/,
      (m) => `无法将 ttdb_ui.ttpf 移动到备份位置（GTA 6 是否仍在运行？）：${m[1]}`],
    [/^Could not replace existing ttdb_ui\.ttpf \(is GTA 6 still running\?\): (.*)$/,
      (m) => `无法替换现有的 ttdb_ui.ttpf（GTA 6 是否仍在运行？）：${m[1]}`],
    [/^Could not finalize patched ttdb_ui\.ttpf: (.*)$/, (m) => `无法完成已修补的 ttdb_ui.ttpf：${m[1]}`],
    [/^Could not remove patched ttdb_ui\.ttpf \(is GTA 6 still running\?\): (.*)$/,
      (m) => `无法移除已修补的 ttdb_ui.ttpf（GTA 6 是否仍在运行？）：${m[1]}`],
    [/^Could not rename backup into place: (.*)$/, (m) => `无法将备份重命名到正确位置：${m[1]}`],
    [/^Post-patch verification failed: (.*)$/, (m) => `修补后验证失败：${m[1]}`],
    [/^Post-write verification failed: (.*)$/, (m) => `写入后验证失败：${m[1]}`],

    // Dynamic progress stages
    [/^Downloading LARP v(.*)$/, (m) => `正在下载 LARP v${m[1]}`],
    [/^Downloading Manager v(.*)$/, (m) => `正在下载管理器 v${m[1]}`],
    [/^Auto-updating mods to v(.*)$/, (m) => `正在自动更新模组到 v${m[1]}`],

    // Command errors with dynamic details
    [/^Could not save settings: (.*)$/, (m) => `无法保存设置：${m[1]}`],
    [/^Could not read (.*): (.*)$/, (m) => `无法读取 ${m[1]}：${m[2]}`],
    [/^Could not write mods\.ini: (.*)$/, (m) => `无法写入 mods.ini：${m[1]}`],
    [/^Could not write intimacy-keys\.ini: (.*)$/, (m) => `无法写入 intimacy-keys.ini：${m[1]}`],
    [/^Could not reach GitHub: (.*)$/, (m) => `无法连接 GitHub：${m[1]}`],
    [/^GitHub sent something unexpected: (.*)$/, (m) => `GitHub 返回了意外内容：${m[1]}`],
    [/^Could not download the mod list: (.*)$/, (m) => `无法下载模组列表：${m[1]}`],
    [/^The mod list is damaged: (.*)$/, (m) => `模组列表已损坏：${m[1]}`],
    [/^Could not check LARP releases: (.*)$/, (m) => `无法检查 LARP 发布：${m[1]}`],
    [/^Unexpected response from LARP GitHub: (.*)$/, (m) => `LARP GitHub 返回了意外响应：${m[1]}`],
    [/^Download failed: (.*)$/, (m) => `下载失败：${m[1]}`],
    [/^Could not save the download: (.*)$/, (m) => `无法保存下载内容：${m[1]}`],
    [/^Download broke off: (.*)$/, (m) => `下载中断：${m[1]}`],
    [/^Could not open the package: (.*)$/, (m) => `无法打开模组包：${m[1]}`],
    [/^The package is not a valid zip: (.*)$/, (m) => `该包不是有效的 zip：${m[1]}`],
    [/^The package is damaged: (.*)$/, (m) => `该包已损坏：${m[1]}`],
    [/^Could not make the backup folder: (.*)$/, (m) => `无法创建备份文件夹：${m[1]}`],
    [/^Backup failed: (.*)$/, (m) => `备份失败：${m[1]}`],
    [/^Backup of (.*) failed: (.*)$/, (m) => `备份 ${m[1]} 失败：${m[2]}`],
    [/^Backup list not saved: (.*)$/, (m) => `备份列表未保存：${m[1]}`],
    [/^Could not make (.*): (.*)$/, (m) => `无法创建 ${m[1]}：${m[2]}`],
    [/^Could not replace (.*) \(is the game still open\?\): (.*)$/,
      (m) => `无法替换 ${m[1]}（游戏是否仍在运行？）：${m[2]}`],
    [/^Could not update (.*) \(is the game still open\?\): (.*)$/,
      (m) => `无法更新 ${m[1]}（游戏是否仍在运行？）：${m[2]}`],
    [/^Cannot open (.*): (.*)$/, (m) => `无法打开 ${m[1]}：${m[2]}`],
    [/^Cannot create (.*): (.*)$/, (m) => `无法创建 ${m[1]}：${m[2]}`],
    [/^Could not read RDS5 header: (.*)$/, (m) => `无法读取 RDS5 头：${m[1]}`],
    [/^Could not read RDS5 chunk table: (.*)$/, (m) => `无法读取 RDS5 分块表：${m[1]}`],
    [/^Could not remove (.*): (.*)$/, (m) => `无法移除 ${m[1]}：${m[2]}`],
    [/^Could not restore (.*): (.*)$/, (m) => `无法恢复 ${m[1]}：${m[2]}`],
    [/^Restored, but the backup folder could not be removed: (.*)$/,
      (m) => `已恢复，但无法删除备份文件夹：${m[1]}`],
    [/^Could not open LARP package: (.*)$/, (m) => `无法打开 LARP 包：${m[1]}`],
    [/^LARP package is not a valid zip: (.*)$/, (m) => `LARP 包不是有效的 zip：${m[1]}`],
    [/^LARP package is damaged: (.*)$/, (m) => `LARP 包已损坏：${m[1]}`],
    [/^No matching (AMD|NVIDIA) zip found in LARP v(.*)\.$/, (m) => `在 LARP v${m[2]} 中未找到匹配的 ${m[1]} zip。`],
    [/^Could not locate current manager exe: (.*)$/, (m) => `无法定位当前管理器 exe：${m[1]}`],
    [/^Could not stage manager update: (.*)$/, (m) => `无法暂存管理器更新：${m[1]}`],
    [/^Could not install manager update: (.*)$/, (m) => `无法安装管理器更新：${m[1]}`],
    [/^Unknown VISF keybind action: (.*)$/, (m) => `未知的 VISF 按键绑定动作：${m[1]}`],
    [/^Unknown VISF keybind preset: (.*)$/, (m) => `未知的 VISF 按键预设：${m[1]}`],
    [/^Unknown VISF controller action: (.*)$/, (m) => `未知的 VISF 手柄动作：${m[1]}`],
    [/^Could not create custom-radios folder: (.*)$/, (m) => `无法创建 custom-radios 文件夹：${m[1]}`],
    [/^Could not create (.*): (.*)$/, (m) => `无法创建 ${m[1]}：${m[2]}`],
    [/^Could not write (.*): (.*)$/, (m) => `无法写入 ${m[1]}：${m[2]}`],
    [/^Could not start (.*): (.*)$/, (m) => `无法启动 ${m[1]}：${m[2]}`],
    [/^Could not launch VI-Body-Preset-Installer\.exe: (.*)$/,
      (m) => `无法启动 VI-Body-Preset-Installer.exe：${m[1]}`],
    [/^Could not launch PowerShell for the Radio Station Editor: (.*)$/,
      (m) => `无法为电台编辑器启动 PowerShell：${m[1]}`],
    [/^Could not open the Radio Station Editor: (.*)$/, (m) => `无法打开电台编辑器：${m[1]}`],
    [/^Radio Station Editor exited early \((.*?)\): (.*)$/, (m) => `电台编辑器提前退出（${m[1]}）：${m[2]}`],
    [/^Invalid prompt bind '(.*)'\. Use a single key or 2-key combo from your bindings\.ini keycaps: (.*)$/,
      (m) => `无效的提示按键绑定“${m[1]}”。请使用 bindings.ini 键帽中的单个按键或双键组合：${m[2]}`],
    [/^'(.*)' has no native in-game keycap icon in bindings\.ini\. Use one of: (.*)$/,
      (m) => `“${m[1]}”在 bindings.ini 中没有原生命令键帽图标。请使用以下之一：${m[2]}`],
    [/^Could not open (.*): (.*)$/, (m) => `无法打开 ${m[1]}：${m[2]}`],
  ];

  // ------------------------------------------------------------------ engine

  let lang = "original";

  function normalizeLanguage(raw) {
    if (raw === null || raw === undefined) return "original";
    const value = String(raw).trim().toLowerCase();
    if (value === "zh" || value === "zh-cn" || value === "zh_cn" || value === "zh-hans") return "zh";
    // "original", "en", missing, or any unknown value falls back to English.
    return "original";
  }

  function setLang(raw) {
    lang = normalizeLanguage(raw);
    if (typeof document !== "undefined" && document.documentElement) {
      document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
    }
    return lang;
  }

  function hasOwn(obj, key) {
    return Object.prototype.hasOwnProperty.call(obj, key);
  }

  function t(text, vars) {
    let out = text;
    if (lang === "zh" && hasOwn(UI_ZH, text)) out = UI_ZH[text];
    if (vars) {
      out = String(out).replace(/\{(\w+)\}/g, (whole, key) => (hasOwn(vars, key) ? String(vars[key]) : whole));
    }
    return out;
  }

  function applyPatterns(text, patterns) {
    for (let i = 0; i < patterns.length; i++) {
      const match = patterns[i][0].exec(text);
      if (match) return patterns[i][1](match);
    }
    return null;
  }

  function localizeBackend(text) {
    if (lang !== "zh" || typeof text !== "string" || !text) return text;
    if (hasOwn(BACKEND_ZH, text)) return BACKEND_ZH[text];
    const matched = applyPatterns(text, BACKEND_PATTERNS);
    return matched === null ? text : matched;
  }

  function localizeProgressStage(stage) {
    if (lang !== "zh" || typeof stage !== "string" || !stage) return stage;
    return localizeBackend(stage);
  }

  function installModeName(mode) {
    if (lang !== "zh") return mode;
    if (mode === "universal") return "通用 DLL";
    if (mode === "legacy") return "旧版";
    return mode;
  }

  function localizeMods(mods) {
    if (!Array.isArray(mods)) return [];
    if (lang !== "zh") return mods;
    return mods.map((mod) => {
      if (!mod || typeof mod !== "object") return mod;
      const tr = hasOwn(CATALOG_ZH, mod.id) ? CATALOG_ZH[mod.id] : null;
      const out = Object.assign({}, mod);
      if (mod.tag && hasOwn(TAG_ZH, mod.tag)) out.tag = TAG_ZH[mod.tag];
      if (tr) {
        if (tr.name) out.name = tr.name;
        if (tr.tag) out.tag = tr.tag;
        if (tr.description) out.description = tr.description;
        if (tr.switches && Array.isArray(mod.switches)) {
          out.switches = mod.switches.map((sw) => {
            if (!sw || typeof sw !== "object") return sw;
            const st = hasOwn(tr.switches, sw.key) ? tr.switches[sw.key] : null;
            return st ? Object.assign({}, sw, { label: st.label || sw.label, help: st.help || sw.help }) : sw;
          });
        }
      }
      return out;
    });
  }

  // Applies data-i18n / data-i18n-html / data-i18n-title / data-i18n-aria to the
  // static HTML. Element identities and event listeners are preserved (only
  // textContent / innerHTML / attributes are touched).
  function applyStaticI18n(root) {
    const scope = root || document;
    const doc = scope.ownerDocument || scope;
    scope.querySelectorAll("[data-i18n]").forEach((node) => {
      node.textContent = t(node.getAttribute("data-i18n"));
    });
    scope.querySelectorAll("[data-i18n-html]").forEach((node) => {
      node.innerHTML = t(node.getAttribute("data-i18n-html"));
    });
    scope.querySelectorAll("[data-i18n-title]").forEach((node) => {
      node.title = t(node.getAttribute("data-i18n-title"));
    });
    scope.querySelectorAll("[data-i18n-aria]").forEach((node) => {
      node.setAttribute("aria-label", t(node.getAttribute("data-i18n-aria")));
    });
    if (doc && doc.documentElement) doc.title = t("BBC Mod Manager");
  }

  window.BBC_I18N = {
    normalizeLanguage,
    setLang,
    getLang: () => lang,
    t,
    localizeMods,
    localizeBackend,
    localizeProgressStage,
    installModeName,
    applyStaticI18n,
    // Used only by syntax/localization self-checks.
    _hasUIString: (key) => hasOwn(UI_ZH, key),
    _hasBackendString: (key) => hasOwn(BACKEND_ZH, key),
    _catalogIds: () => Object.keys(CATALOG_ZH),
  };
})();
