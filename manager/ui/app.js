"use strict";

const invoke = window.__TAURI__.core.invoke;
const listen = window.__TAURI__.event.listen;
const appWindow = window.__TAURI__.window.getCurrentWindow();

const $ = (id) => document.getElementById(id);
const el = (tag, cls, text) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

const keyboardGroups = () => [
  {
    title: tr("Mandy Hangout & Bootycall Prompts", "Mandy 约会与邀约提示", "Подсказки встреч и вызовов Мэнди"),
    items: [
      ["spend_time", tr("Spend Time With Mandy (Initiate)", "与 Mandy 共度时光（发起）", "Провести время с Мэнди (начать)")],
      ["send_home", tr("Send Mandy Home (Dismiss)", "送 Mandy 回家（离开）", "Отправить Мэнди домой (завершить)")],
      ["open_modal", tr("Open Choice Dialog", "打开选项对话框", "Открыть окно выбора")],
      ["quick_start", tr("Quick Start / Replay", "快速开始 / 重播", "Быстрый старт / Повтор")],
      ["end_scene", tr("End Scene", "结束场景", "Завершить сцену")],
    ],
  },
  {
    title: tr("Scene Controls", "场景控制", "Управление сценой"),
    items: [
      ["next_stage", tr("Next Stage", "下一阶段", "Следующая стадия")],
      ["prev_stage", tr("Previous Stage", "上一阶段", "Предыдущая стадия")],
      ["next_pack", tr("Next Animation Pack", "下一个动画包", "Следующий пакет анимаций")],
      ["prev_pack", tr("Previous Animation Pack", "上一个动画包", "Предыдущий пакет анимаций")],
      ["speed_up", tr("Speed Up", "加速", "Ускорить")],
      ["speed_down", tr("Speed Down", "减速", "Замедлить")],
      ["cycle_camera", tr("Cycle Camera", "切换镜头", "Сменить камеру")],
      ["cycle_outfit", tr("Cycle Outfit", "切换服装", "Сменить одежду")],
    ],
  },
  {
    title: tr("Positioning & Erection", "位置调整与勃起", "Позиционирование и угол"),
    items: [
      ["kb_move_mod", tr("Hold to Move / Lift / Rotate Scene (WASD + Mouse)", "按住以移动 / 抬起 / 旋转场景（WASD + 鼠标）", "Удерживать для перемещения / подъёма / поворота сцены (WASD + Мышь)")],
      ["nudge_target", tr("Cycle Move Target", "切换移动目标", "Сменить цель перемещения")],
      ["nudge_forward", tr("Move Forward", "向前移动", "Сдвинуть вперёд")],
      ["nudge_back", tr("Move Back", "向后移动", "Сдвинуть назад")],
      ["nudge_left", tr("Move Left", "向左移动", "Сдвинуть влево")],
      ["nudge_right", tr("Move Right", "向右移动", "Сдвинуть вправо")],
      ["nudge_up", tr("Move Up", "向上移动", "Поднять вверх")],
      ["nudge_down", tr("Move Down", "向下移动", "Опустить вниз")],
      ["nudge_rot_left", tr("Rotate Left", "向左旋转", "Повернуть влево")],
      ["nudge_rot_right", tr("Rotate Right", "向右旋转", "Повернуть вправо")],
      ["nudge_reset", tr("Reset Position", "重置位置", "Сбросить позицию")],
      ["erect_up", tr("Erection Angle Up", "勃起角度上调", "Угол вверх")],
      ["erect_down", tr("Erection Angle Down", "勃起角度下调", "Угол вниз")],
    ],
  },
  {
    title: tr("Orbit Camera (Keyboard)", "环绕镜头（键盘）", "Орбитальная камера (клавиатура)"),
    items: [
      ["cam_yaw_left", tr("Orbit Left", "向左环绕", "Вращать влево")],
      ["cam_yaw_right", tr("Orbit Right", "向右环绕", "Вращать вправо")],
      ["cam_pitch_up", tr("Orbit Up", "向上环绕", "Вращать вверх")],
      ["cam_pitch_down", tr("Orbit Down", "向下环绕", "Вращать вниз")],
      ["cam_zoom_in", tr("Zoom In", "放大", "Приблизить")],
      ["cam_zoom_out", tr("Zoom Out", "缩小", "Отдалить")],
    ],
  },
];

const controllerGroups = () => [
  {
    title: tr("Mandy Hangout & Bootycall (Controller)", "Mandy 约会与邀约（手柄）", "Встречи и вызовы Мэнди (геймпад)"),
    items: [
      ["pad_spend_time", tr("Spend Time With Mandy (Initiate)", "与 Mandy 共度时光（发起）", "Провести время с Мэнди (начать)")],
      ["pad_send_home", tr("Send Mandy Home (Dismiss)", "送 Mandy 回家（离开）", "Отправить Мэнди домой (завершить)")],
      ["pad_open_modal", tr("Open Choice Dialog", "打开选项对话框", "Открыть окно выбора")],
      ["pad_quick_start", tr("Quick Start / Replay", "快速开始 / 重播", "Быстрый старт / Повтор")],
      ["pad_end_scene", tr("End Scene", "结束场景", "Завершить сцену")],
    ],
  },
  {
    title: tr("Scene Controls (Controller)", "场景控制（手柄）", "Управление сценой (геймпад)"),
    items: [
      ["pad_next_stage", tr("Next Stage", "下一阶段", "Следующая стадия")],
      ["pad_prev_stage", tr("Previous Stage", "上一阶段", "Предыдущая стадия")],
      ["pad_next_pack", tr("Next Animation Pack", "下一个动画包", "Следующий пакет анимаций")],
      ["pad_prev_pack", tr("Previous Animation Pack", "上一个动画包", "Предыдущий пакет анимаций")],
      ["pad_speed_up", tr("Speed Up", "加速", "Ускорить")],
      ["pad_speed_down", tr("Speed Down", "减速", "Замедлить")],
      ["pad_cycle_camera", tr("Cycle Camera", "切换镜头", "Сменить камеру")],
      ["pad_cycle_outfit", tr("Cycle Outfit", "切换服装", "Сменить одежду")],
    ],
  },
  {
    title: tr("Positioning & Erection (Controller)", "位置调整与勃起（手柄）", "Позиционирование и угол (геймпад)"),
    items: [
      ["pad_move_mod", tr("Hold to Move / Lift / Rotate Scene", "按住以移动 / 抬起 / 旋转场景", "Удерживать для перемещения / подъёма / поворота сцены")],
      ["pad_reset_pos", tr("Reset Scene Position", "重置场景位置", "Сбросить позицию сцены")],
      ["pad_erect_up", tr("Erection Angle Up", "勃起角度上调", "Угол вверх")],
      ["pad_erect_down", tr("Erection Angle Down", "勃起角度下调", "Угол вниз")],
    ],
  },
];

const PAD_BTN_NAMES = {
  0: "A",
  1: "B",
  2: "X",
  3: "Y",
  4: "LB",
  5: "RB",
  6: "LT",
  7: "RT",
  8: "Back",
  9: "Start",
  10: "L3",
  11: "R3",
  12: "DpadUp",
  13: "DpadDown",
  14: "DpadLeft",
  15: "DpadRight",
};
// Preferred first-button ordering only when two buttons land on the exact same frame.
const PAD_MOD_PREF = new Set(["LB", "RB", "LT", "RT", "L3", "R3", "Back", "Start"]);

let kbDeviceTab = "keyboard";
let capturingKeyAction = null;
let kbCapMod = null;
let kbCapSuppressUntil = 0;
let capturingPadAction = null;
let padCapIgnore = new Set();
let padCapFirstBtn = null;
let padCapPrevDown = new Set();

function startKeyCapture(act) {
  capturingPadAction = null;
  padCapFirstBtn = null;
  if (capturingKeyAction === act) {
    capturingKeyAction = null;
    kbCapMod = null;
  } else {
    capturingKeyAction = act;
    kbCapMod = null;
  }
  render();
}

async function commitKeyBind(act, val) {
  capturingKeyAction = null;
  kbCapMod = null;
  kbCapSuppressUntil = performance.now() + 200;
  try {
    S = await call("set_visf_keybind", { action: act, value: val });
    toast(tr(`KB+M bound ${act} → ${val}`, `键鼠已绑定 ${act} → ${val}`, `Клавиатура/мышь: ${act} → ${val}`), true);
  } catch { /* toast shown */ }
  render();
}

function domModName(e) {
  if (e.key === "Alt" || e.code === "AltLeft" || e.code === "AltRight") return "Alt";
  if (e.key === "Control" || e.code === "ControlLeft" || e.code === "ControlRight") return "Ctrl";
  if (e.key === "Shift" || e.code === "ShiftLeft" || e.code === "ShiftRight") return "Shift";
  return null;
}

function activeEventMod(e) {
  if (kbCapMod) return kbCapMod;
  if (e.altKey) return "Alt";
  if (e.ctrlKey) return "Ctrl";
  if (e.shiftKey) return "Shift";
  return null;
}

function domMouseButtonToVisf(btn) {
  if (btn === 0) return "LMB";
  if (btn === 1) return "MMB";
  if (btn === 2) return "RMB";
  if (btn === 3) return "Mouse4";
  if (btn === 4) return "Mouse5";
  return null;
}

function snapshotPadButtons() {
  const down = new Set();
  const pads = navigator.getGamepads ? navigator.getGamepads() : [];
  for (const p of pads) {
    if (!p) continue;
    for (const idxStr of Object.keys(PAD_BTN_NAMES)) {
      const i = Number(idxStr);
      const b = p.buttons[i];
      if (b && (b.pressed || ((i === 6 || i === 7) && b.value > 0.45))) {
        down.add(i);
      }
    }
  }
  return down;
}

function startPadCapture(act) {
  capturingKeyAction = null;
  if (capturingPadAction === act) {
    capturingPadAction = null;
    padCapFirstBtn = null;
    render();
    return;
  }
  capturingPadAction = act;
  padCapFirstBtn = null;
  padCapIgnore = snapshotPadButtons();
  padCapPrevDown = new Set(padCapIgnore);
  render();
}

function domCodeToVisfKey(e) {
  const c = e.code || "";
  if (/^Key[A-Z]$/.test(c)) return c.slice(3);
  if (/^Digit[0-9]$/.test(c)) return c.slice(5);
  if (/^F([1-9]|1[0-2])$/.test(c)) return c;
  if (/^Numpad[0-9]$/.test(c)) return c;
  const map = {
    Backspace: "Backspace",
    Tab: "Tab",
    Enter: "Enter",
    NumpadEnter: "Enter",
    Space: "Space",
    Insert: "Insert",
    Delete: "Delete",
    Home: "Home",
    End: "End",
    PageUp: "PageUp",
    PageDown: "PageDown",
    ArrowLeft: "Left",
    ArrowUp: "Up",
    ArrowRight: "Right",
    ArrowDown: "Down",
    NumpadDivide: "NumpadDiv",
    NumpadMultiply: "NumpadMul",
    NumpadAdd: "NumpadAdd",
    NumpadSubtract: "NumpadSub",
    NumpadDecimal: "NumpadDec",
    BracketLeft: "LeftBracket",
    BracketRight: "RightBracket",
    Equal: "Plus",
    Minus: "Minus",
    Semicolon: "Semicolon",
    Quote: "Quote",
    Comma: "Comma",
    Period: "Period",
    Slash: "Slash",
    Backslash: "Backslash",
    Backquote: "Tilde",
  };
  return map[c] || null;
}

let S = null;                 // status from the backend
let tab = "mods";
const TABS = ["mods", "install", "settings"];
let busy = false;

// Focus: every page has one or two zones; each zone is a list of items
// { el, act(), left(), right(), help, disabled }.
const nav = {
  mods: { zone: 0, idx: [0, 0] },
  install: { zone: 0, idx: [0] },
  settings: { zone: 0, idx: [0, 0] },
};
let zones = [[], []];

// ------------------------------------------------------------------ backend calls

async function call(cmd, args) {
  try {
    const r = await invoke(cmd, args || {});
    return r;
  } catch (e) {
    toast(String(e));
    throw e;
  }
}

async function refresh() {
  try { S = await invoke("get_status"); } catch (e) { toast(String(e)); return; }
  render();
}

// ------------------------------------------------------------------ helpers

function toast(text, info) {
  const t = $("toast");
  t.textContent = localizeMessage(text);
  t.className = "toast" + (info ? " info" : "");
  t.hidden = false;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => { t.hidden = true; }, 5200);
}

function banner(title, sub, fail) {
  const b = $("banner");
  $("banner-title").textContent = title;
  $("banner-title").className = "b-title" + (fail ? " fail" : "");
  $("banner-sub").textContent = sub || "";
  b.classList.remove("out");
  b.hidden = false;
  clearTimeout(banner.t1); clearTimeout(banner.t2);
  banner.t1 = setTimeout(() => b.classList.add("out"), 2600);
  banner.t2 = setTimeout(() => { b.hidden = true; }, 3100);
}

function confirmBox(title, text, yes, no) {
  return new Promise((resolve) => {
    $("modal-title").textContent = title;
    $("modal-text").textContent = text;
    $("modal-yes").textContent = yes || tr("OK", "确定", "ОК");
    $("modal-no").textContent = no || tr("Cancel", "取消", "Отмена");
    $("modal").hidden = false;
    const done = (v) => { $("modal").hidden = true; $("modal-yes").onclick = $("modal-no").onclick = null; confirmBox.open = null; resolve(v); };
    $("modal-yes").onclick = () => done(true);
    $("modal-no").onclick = () => done(false);
    confirmBox.open = done;
  });
}

function needsPesterPatch() {
  return !!(
    S &&
    S.root &&
    S.installed &&
    switchOn("intimacy.enabled", false) &&
    S.pester_patch &&
    S.pester_patch.state !== "patched"
  );
}

function goToVisfTab() {
  const mods = modsWithSwitches();
  const idx = mods.findIndex((m) => m.id === "intimacy");
  if (idx >= 0) {
    nav.mods.idx[0] = idx;
    nav.mods.zone = 1;
  }
  tab = "mods";
  render();
  const sec = document.getElementById("pester-patch-section");
  if (sec) sec.scrollIntoView({ behavior: "smooth", block: "center" });
}

function renderPesterWarning(noticeEl, onVisfCard) {
  const txt = el(
    "span",
    "notice-text clickable",
    tr("Pester & Fappages UI Art Patch isn't applied yet — Pester will show placeholder cards & icons until patched.", "Pester 与 Fappages 界面美术补丁尚未应用 —— 打补丁之前，Pester 只会显示占位的卡片和图标。", "Патч графики Pester и Fappages ещё не применён — без него в Pester будут отображаться стандартные карточки-заглушки и иконки.")
  );
  txt.title = tr("Click to jump to VISF → Pester & Fappages UI Art Patch", "点击跳转到 VISF → Pester 与 Fappages 界面美术补丁", "Нажмите, чтобы перейти к VISF → Патч графики Pester и Fappages");
  txt.onclick = goToVisfTab;
  const actions = el("div", "notice-actions");
  if (!onVisfCard) {
    const goBtn = el("button", null, tr("Open VISF", "打开 VISF", "Открыть VISF"));
    goBtn.disabled = busy;
    goBtn.onclick = goToVisfTab;
    actions.append(goBtn);
  }
  const applyBtn = el("button", "primary", busy ? tr("Patching…", "正在打补丁…", "Применение патча…") : tr("Apply Now", "立即应用", "Применить сейчас"));
  applyBtn.disabled = busy || S.running || (S.pester_patch && S.pester_patch.state === "unknown");
  applyBtn.onclick = () => applyPesterPatch(true);
  actions.append(applyBtn);
  noticeEl.append(txt, actions);
  noticeEl.hidden = false;
}

function modsWithSwitches() {
  if (!S) return [];
  return localizedMods(S.catalog);
}

function switchOn(key, defaultOn) {
  if (!S) return !!defaultOn;
  if (Object.prototype.hasOwnProperty.call(S.switches, key)) return !!S.switches[key];
  return !!defaultOn;
}

function labelOf(key) {
  for (const m of modsWithSwitches()) for (const s of m.switches) if (s.key === key) return s.label;
  return key;
}

function modValue(m) {
  if (m.always_on) return S.installed ? { text: tr("Included", "已包含", "Включено"), on: true } : { text: tr("Not installed", "未安装", "Не установлено"), on: false };
  const n = m.switches.filter((s) => switchOn(s.key, s.default_on)).length;
  if (n === 0) return { text: tr("Off", "关", "Выкл"), on: false };
  if (n === m.switches.length) return { text: tr("On", "开", "Вкл"), on: true };
  return { text: tr(`${n} of ${m.switches.length} on`, `已开启 ${n}/${m.switches.length}`, `Вкл ${n} из ${m.switches.length}`), on: true };
}

// ------------------------------------------------------------------ render

function render() {
  if (!S) return;
  document.querySelectorAll(".tabs button").forEach((b) => b.classList.toggle("active", b.dataset.tab === tab));
  document.querySelectorAll(".page").forEach((p) => p.classList.toggle("active", p.id === "page-" + tab));
  renderChip();
  if (tab === "mods") renderMods();
  if (tab === "install") renderInstall();
  if (tab === "settings") renderSettings();
  renderPlay();
  applyFocus();
}

function renderChip() {
  const c = $("chip");
  c.replaceChildren();
  if (!S.root) { c.className = "chip bad"; c.append(tr("Launcher folder not picked", "未选择启动器文件夹", "Папка лаунчера не выбрана")); return; }
  const fam = S.launcher && S.launcher.family && S.launcher.family !== "Other" ? S.launcher.family + " · " : "";
  if (S.legacy_compiled_exe) { c.className = "chip warn"; c.append(fam, tr("Needs stock ", "需要原版 ", "Нужен оригинал "), el("b", null, "larp.exe")); return; }
  const modeTag = S.install_mode === "universal" ? tr(" (Universal)", "（通用版）", " (Универс.)") : "";
  if (S.installed && S.up_to_date) { c.className = "chip ok"; c.append(fam, tr("Mod support ", "模组支持 ", "Поддержка модов "), el("b", null, "v" + S.installed + modeTag)); return; }
  if (S.installed) { c.className = "chip warn"; c.append(fam, tr("Update ready ", "可更新 ", "Доступно обновление "), el("b", null, "v" + S.catalog.version)); return; }
  c.className = "chip bad"; c.append(fam, tr("Mod support not installed", "模组支持未安装", "Поддержка модов не установлена"));
}

function renderPlay() {
  const p = $("btn-play");
  p.classList.toggle("running", !!S.running);
  const isVodkaGui = S.launcher && S.launcher.family === "VODKA" && S.start && S.start.toLowerCase() === "vodka-launcher.exe";
  p.firstElementChild.textContent = S.running ? tr("Running", "运行中", "Запущено") : (isVodkaGui ? tr("Open VODKA", "打开 VODKA", "Открыть VODKA") : tr("Play", "启动游戏", "Играть"));
  p.disabled = !S.root || !S.start || S.running || busy;
}

function renderMods() {
  const notice = $("mods-notice");
  notice.replaceChildren();
  notice.hidden = true;
  const goInstall = (label) => { const b = el("button", null, label); b.onclick = () => setTab("install"); return b; };
  if (!S.root) {
    notice.append(el("span", null, tr("First, show the manager where your launcher is.", "首先，请告诉管理器你的启动器在哪里。", "Сначала укажите менеджеру папку с вашим лаунчером.")), goInstall(tr("Set up", "去设置", "Настроить")));
    notice.hidden = false;
  } else if (S.legacy_compiled_exe) {
    const fixBtn = el("button", null, tr("Install Stock LARP", "安装原版 LARP", "Установить оригинальный LARP"));
    fixBtn.onclick = () => installStockLarp();
    notice.append(
      el("span", null, tr("Your bin\\larp.exe has older compiled-in mods, which blocks new Universal mods (like Custom Radio). Swap in stock larp.exe (keeps mods, custom radios & saves):", "你的 bin\\larp.exe 内置了旧版编译进去的模组，会阻止新的通用模组（如自定义电台）加载。请换成原版 larp.exe（会保留模组、自定义电台和存档）：", "В вашем bin\\larp.exe вшиты устаревшие моды, что мешает загрузке новых универсальных модов (например, Своего радио). Замените его на оригинальный larp.exe (моды, радио и сохранения останутся):")),
      fixBtn
    );
    notice.hidden = false;
  } else if (!S.installed) {
    notice.append(el("span", null, tr("Mod support isn't installed yet, so these switches do nothing in game.", "模组支持尚未安装，因此这些开关在游戏内不会生效。", "Поддержка модов ещё не установлена, поэтому эти переключатели в игре не подействуют.")), goInstall(tr("Install", "安装", "Установить")));
    notice.hidden = false;
  } else if (S.manager_update_available && S.catalog.manager) {
    const u = el("button", null, tr(`Update Manager to v${S.catalog.manager.version}`, `将管理器更新到 v${S.catalog.manager.version}`, `Обновить менеджер до v${S.catalog.manager.version}`));
    u.onclick = updateManager;
    notice.append(el("span", null, tr(`BBC Mod Manager v${S.catalog.manager.version} is available.`, `BBC Mod Manager v${S.catalog.manager.version} 已发布。`, `Доступна новая версия BBC Mod Manager v${S.catalog.manager.version}.`)), u);
    notice.hidden = false;
  } else if (S.installed && !S.up_to_date && !S.running && (!S.launcher || S.launcher.ok)) {
    const u = el("button", null, tr(`Update Mods to v${S.catalog.version}`, `将模组更新到 v${S.catalog.version}`, `Обновить моды до v${S.catalog.version}`));
    u.onclick = install;
    notice.append(
      el("span", null, tr(`Your installed mod files are outdated (missing newer mods/fixes). Update to v${S.catalog.version}:`, `你已安装的模组文件已过期（缺少较新的模组/修复）。请更新到 v${S.catalog.version}：`, `Установленные файлы модов устарели (не хватает новых модов/исправлений). Обновите до v${S.catalog.version}:`)),
      u
    );
    notice.hidden = false;
  } else if (S.running) {
    notice.append(el("span", null, tr("The game is running. Change mods in the pause menu › Mod Settings, or close the game to change them here.", "游戏正在运行。请在暂停菜单 › 模组设置 中更改模组，或关闭游戏后在此更改。", "Игра запущена. Меняйте моды в меню паузы › Настройки модов, либо закройте игру, чтобы менять их здесь.")));
    notice.hidden = false;
  } else if (needsPesterPatch()) {
    const curMod = modsWithSwitches()[Math.min(nav.mods.idx[0], Math.max(0, modsWithSwitches().length - 1))];
    renderPesterWarning(notice, !!(curMod && curMod.id === "intimacy"));
  }

  const mods = modsWithSwitches();
  const n = nav.mods;
  n.idx[0] = Math.min(n.idx[0], mods.length - 1);
  const list = $("modlist");
  list.replaceChildren();
  zones = [[], []];
  mods.forEach((m, i) => {
    const r = el("div", "row" + (i === n.idx[0] ? " selected" : ""));
    r.append(el("span", "name", m.name));
    if (m.tag) r.append(el("span", "tag", m.tag));
    const v = modValue(m);
    r.append(el("span", "val" + (v.on ? " on" : ""), v.text));
    r.onclick = () => { n.zone = 0; n.idx[0] = i; n.idx[1] = 0; render(); };
    list.append(r);
    zones[0].push({
      el: r,
      help: m.description,
      act: () => { if (mods[i].switches.length) { n.zone = 1; n.idx[1] = 0; render(); } },
      right: () => { if (mods[i].switches.length) { n.zone = 1; n.idx[1] = 0; render(); } },
      select: () => { n.idx[0] = i; n.idx[1] = 0; render(); },
    });
  });

  const m = mods[n.idx[0]];
  const d = $("moddetail");
  d.replaceChildren();
  if (!m) return;
  const hero = el("div", "hero" + (m.always_on ? " menu" : ""));
  hero.append(el("h1", null, m.name), el("div", "meta", tr(`v${m.version}  ·  ${m.tag || "MOD"}`, `v${m.version}  ·  ${m.tag || "模组"}`, `v${m.version}  ·  ${m.tag || "МОД"}`)));
  const isHook = m.id === "bbcvi-hook";
  d.append(hero);
  // The help bar already shows the description. Keep the folder guide in view.
  if (!isHook) d.append(el("div", "desc", m.description));
  if (m.always_on) {
    d.append(el("div", "included", S.installed
      ? tr("Included with mod support. Press ESC in game: you'll find it below Settings.", "随模组支持一同提供。在游戏内按 ESC：你会在“设置”下方找到它。", "Входит в поддержку модов. Нажмите ESC в игре — вы найдёте этот пункт под «Настройками».")
      : tr("Comes with mod support: install it on the Install tab.", "随模组支持一同提供：请在“安装”标签页中安装。", "Входит в поддержку модов: установите её на вкладке «Установка».")));
    return;
  }
  if (!isHook) d.append(el("div", "section-title", tr("Switches", "开关", "Переключатели")));
  const box = el("div", "switches changer");
  m.switches.forEach((s, j) => {
    const needsOff = s.needs && !switchOn(s.needs);
    const locked = S.running || !S.root;
    const r = el("div", "row" + (needsOff ? " disabled" : ""));
    r.append(el("span", "name", s.label));
    if (needsOff) r.append(el("span", "needs", tr("Needs ", "需要 ", "Требуется: ") + labelOf(s.needs)));
    const on = switchOn(s.key, s.default_on);
    r.append(el("span", "val" + (on ? " on" : ""), on ? tr("On", "开", "Вкл") : tr("Off", "关", "Выкл")));
    const toggle = async (want) => {
      if (needsOff || locked) {
        if (S.running) toast(tr("Close the game first, or use the pause menu › Mod Settings.", "请先关闭游戏，或使用暂停菜单 › 模组设置。", "Сначала закройте игру или используйте меню паузы › Настройки модов."));
        else if (!S.root) toast(tr("Pick your launcher folder first (Install tab).", "请先选择你的启动器文件夹（安装标签页）。", "Сначала выберите папку лаунчера (вкладка «Установка»)."));
        else toast(tr(`Turn on ${labelOf(s.needs)} first.`, `请先开启${labelOf(s.needs)}。`, `Сначала включите «${labelOf(s.needs)}».`));
        return;
      }
      const to = want === undefined ? !on : want;
      if (to === on) return;
      S = await call("set_switch", { key: s.key, on: to });
      render();
      if (s.key === "intimacy.enabled" && to === true && needsPesterPatch()) {
        const applyNow = await confirmBox(
          tr("Apply Pester & Fappages UI Art Patch?", "应用 Pester 与 Fappages 界面美术补丁？", "Применить патч графики Pester и Fappages?"),
          tr("VISF is now ON, but the Pester & Fappages UI Art Patch isn't applied yet. Without it, Pester shows stock placeholder cards & icons instead of the 50 AI portraits and custom Pester/Fappages phone icons.\n\nApply it now (~0.5 seconds, backs up ttdb_ui.ttpf.bbc-orig automatically)?", "VISF 现已开启，但 Pester 与 Fappages 界面美术补丁尚未应用。若不应用，Pester 只会显示原版的占位卡片和图标，而不是 50 张 AI 头像与自定义的 Pester/Fappages 手机图标。\n\n现在应用吗（约 0.5 秒，会自动备份 ttdb_ui.ttpf.bbc-orig）？", "VISF теперь включён, но патч графики Pester и Fappages ещё не применён. Без него в Pester будут стандартные карточки и иконки вместо 50 ИИ-портретов и кастомных иконок приложений Pester/Fappages.\n\nПрименить сейчас (~0,5 сек, автоматический бэкап ttdb_ui.ttpf.bbc-orig)?"),
          tr("Apply Now", "立即应用", "Применить сейчас"),
          tr("Later", "稍后", "Позже")
        );
        if (applyNow) await applyPesterPatch(true);
      }
    };
    r.onclick = () => { n.zone = 1; n.idx[1] = j; toggle(); };
    box.append(r);
    zones[1].push({ el: r, help: s.help, act: () => toggle(), left: () => toggle(false), right: () => toggle(true), disabled: needsOff });
  });
  d.append(box);
  if (isHook) {
    hero.classList.add("hook");
    d.append(el("div", "section-title", chineseUI ? "模组安装位置" : "Where to put your mods"));
    const guide = el("div", "hook-guide");
    guide.append(el("div", null, chineseUI
      ? "关闭游戏，打开 mods.ini 所在的文件夹（VODKA 的 vodka.exe 所在目录或 LARP 的 bin 上一级目录）。解压可信的模组并按需创建文件夹。"
      : "Close the game. Open the folder with mods.ini (beside vodka.exe on VODKA or one level above bin on LARP). Extract trusted mods and create any missing folders."));
    const folders = el("dl");
    for (const [label, path] of [
      [chineseUI ? "Luau 脚本 (.luau)" : "Luau scripts (.luau)", "mods\\BBCVIHook\\scripts\\"],
      [chineseUI ? "ViceHook 脚本 (.asi)" : "ViceHook scripts (.asi)", "mods\\BBCVIHook\\vice\\"],
      [chineseUI ? "VISE 格式原生插件" : "VISE-style native plugins", "mods\\BBCVIHook\\plugins\\"],
      [chineseUI ? "BBCVIHook SDK 插件" : "BBCVIHook SDK plugins", "mods\\BBCVIHook\\"],
    ]) {
      folders.append(el("dt", null, label), el("dd", null, path));
    }
    guide.append(folders, el("div", null, chineseUI
      ? "将 .luau 主脚本直接放入 scripts。请勿覆盖内置的 compat 和 lib 文件夹。"
      : "Put the main .luau file directly in scripts. Leave the bundled compat and lib folders intact."));
    d.append(guide);
    const actions = el("div", "actions-row hook-actions");
    const folder = el("button", "btn primary", chineseUI ? "打开启动器文件夹" : "Open launcher folder");
    folder.disabled = !S.root;
    const openFolder = () => call("open_folder");
    folder.onclick = openFolder;
    actions.append(folder);
    zones[1].push({
      el: folder, act: openFolder, disabled: folder.disabled,
      help: chineseUI ? "从启动器文件夹进入 mods\\BBCVIHook。" : "From the launcher folder, open mods\\BBCVIHook.",
    });
    const link = el("button", "btn", chineseUI ? "安装说明与 SDK" : "Setup & SDK");
    const open = () => call("open_bbcvi_hook");
    link.onclick = open;
    actions.append(link);
    zones[1].push({ el: link, act: open, help: chineseUI ? "在 GitHub 上查看 BBCVIHook 安装说明和 SDK。" : "Open the BBCVIHook setup guide and SDK on GitHub." });
    d.append(actions);
  }
  if (m.id === "custom-radio") {
    d.append(el("div", "section-title", tr("Station Editor", "电台编辑器", "Редактор радиостанций")));
    const actions = el("div", "actions-row");
    const editBtn = el("button", "btn primary", tr("Edit Radio Stations", "编辑电台", "Редактировать радиостанции"));
    editBtn.disabled = !S.root;
    const openEditor = async () => {
      if (!S.root) { toast(tr("Pick your launcher folder first (Install tab).", "请先选择你的启动器文件夹（安装标签页）。", "Сначала выберите папку лаунчера (вкладка «Установка»).")); return; }
      try {
        await call("open_radio_editor");
        toast(tr("Opened Custom Radio Station Editor.", "已打开自定义电台编辑器。", "Открыт редактор радиостанций."), true);
      } catch { /* toast shown */ }
    };
    editBtn.onclick = openEditor;
    actions.append(editBtn);
    zones[1].push({
      el: editBtn,
      help: tr("Opens Edit-Radio-Stations.cmd to add YouTube playlists, Local Music folders, and view Free Spotify setup (no text editing needed).", "打开 Edit-Radio-Stations.cmd，可添加 YouTube 播放列表、本地音乐文件夹，并查看免费 Spotify 的设置方法（无需手动编辑文本）。", "Открывает Edit-Radio-Stations.cmd для добавления плейлистов YouTube, папок с локальной музыкой и настройки бесплатного Spotify (без ручного редактирования файлов)."),
      act: openEditor,
      disabled: !S.root,
    });
    const dirBtn = el("button", "btn", tr("Open custom-radios folder", "打开 custom-radios 文件夹", "Открыть папку custom-radios"));
    dirBtn.disabled = !S.root;
    const openDir = async () => {
      if (!S.root) { toast(tr("Pick your launcher folder first (Install tab).", "请先选择你的启动器文件夹（安装标签页）。", "Сначала выберите папку лаунчера (вкладка «Установка»).")); return; }
      await call("open_radio_folder");
    };
    dirBtn.onclick = openDir;
    actions.append(dirBtn);
    zones[1].push({
      el: dirBtn,
      help: tr("Opens your custom-radios folder in Explorer to drop MP3/WAV/FLAC songs or edit stations.ini.", "在资源管理器中打开你的 custom-radios 文件夹，可放入 MP3/WAV/FLAC 歌曲或编辑 stations.ini。", "Открывает папку custom-radios в Проводнике, чтобы добавить треки MP3/WAV/FLAC или отредактировать stations.ini."),
      act: openDir,
      disabled: !S.root,
    });
    d.append(actions);
  }
  if (m.id === "vi-body") {
    d.append(el("div", "section-title", tr("CBBE / HIMBO / BodySlide Preset Installer", "CBBE / HIMBO / BodySlide 预设安装器", "Установщик пресетов CBBE / HIMBO / BodySlide")));
    const actions = el("div", "actions-row");
    const instBtn = el("button", "btn primary", tr("Open Preset Installer", "打开预设安装器", "Открыть установщик пресетов"));
    instBtn.disabled = !S.root;
    const openInstaller = async () => {
      if (!S.root) { toast(tr("Pick your launcher folder first (Install tab).", "请先选择你的启动器文件夹（安装标签页）。", "Сначала выберите папку лаунчера (вкладка «Установка»).")); return; }
      try {
        await call("open_body_preset_installer");
        toast(tr("Opened VI Body Preset Installer.", "已打开 VI Body 预设安装器。", "Открыт установщик пресетов VI Body."), true);
      } catch { /* toast shown */ }
    };
    instBtn.onclick = openInstaller;
    actions.append(instBtn);
    zones[1].push({
      el: instBtn,
      help: tr("Opens VI-Body-Preset-Installer.exe to drag & drop Skyrim CBBE / 3BA / BHUNP / UNP / HIMBO / OBody .xml or .zip presets (adds onto your installed library without overwriting).", "打开 VI-Body-Preset-Installer.exe，可拖放 Skyrim CBBE / 3BA / BHUNP / UNP / HIMBO / OBody 的 .xml 或 .zip 预设（追加到已安装预设库中，不会覆盖）。", "Открывает VI-Body-Preset-Installer.exe для перетаскивания пресетов .xml или .zip от Skyrim CBBE / 3BA / BHUNP / UNP / HIMBO / OBody (добавляет в библиотеку без перезаписи)."),
      act: openInstaller,
      disabled: !S.root,
    });
    const dirBtn = el("button", "btn", tr("Open presets folder", "打开预设文件夹", "Открыть папку пресетов"));
    dirBtn.disabled = !S.root;
    const openDir = async () => {
      if (!S.root) { toast(tr("Pick your launcher folder first (Install tab).", "请先选择你的启动器文件夹（安装标签页）。", "Сначала выберите папку лаунчера (вкладка «Установка»).")); return; }
      await call("open_body_presets_folder");
    };
    dirBtn.onclick = openDir;
    actions.append(dirBtn);
    zones[1].push({
      el: dirBtn,
      help: tr("Opens mods/body_studio/presets in Explorer.", "在资源管理器中打开 mods/body_studio/presets。", "Открывает mods/body_studio/presets в Проводнике."),
      act: openDir,
      disabled: !S.root,
    });
    d.append(actions);
  }
  if (m.id === "intimacy") {
    const warn = el("div", "patch-card warn");
    warn.append(el(
      "div",
      "patch-status",
      tr("WIP Compatibility Notice: Having other mods enabled alongside VISF may potentially cause bugs or conflicts. If you run into issues, disable other mods while using VISF. More partners and options are coming in future updates.", "开发中兼容性提示：与 VISF 同时启用其它模组可能引发错误或冲突。如果遇到问题，请在使用 VISF 时禁用其它模组。未来更新还会加入更多角色和选项。", "Предупреждение о совместимости (WIP): включение других модов вместе с VISF может вызывать ошибки или конфликты. При проблемах отключите остальные моды на время использования VISF. Новые персонажи и опции появятся в будущих обновлениях.")
    ));
    warn.append(el(
      "div",
      "patch-path",
      tr("Mandy Body & Pester UI Art: VISF automatically equips Mandy's skin-tone-matched vagina & nipples at runtime — click the 1-click patchers below for Pester's 50 AI portraits + custom Pester/Fappages phone icons and Mandy's matching chest areolas.", "Mandy 身体与 Pester 界面美术：VISF 会在运行时自动为 Mandy 换上肤色匹配的阴道与乳头 —— 点击下方的一键补丁，可获得 Pester 的 50 张 AI 头像 + 自定义 Pester/Fappages 手机图标，以及 Mandy 配套的胸部乳晕。", "Тело Мэнди и графика Pester: VISF автоматически применяет детали тела Мэнди в тон кожи во время игры — используйте 1-клик патчи ниже для 50 ИИ-портретов Pester, кастомных иконок Pester/Fappages и текстур ареол Мэнди.")
    ));
    d.append(warn);

    const pp = S.pester_patch || { state: "not_set", game_dir: null, ttpf_path: null, backup: false, detail: "" };
    const pTitle = el("div", "section-title", tr("Pester & Fappages UI Art Patch", "Pester 与 Fappages 界面美术补丁", "Патч графики Pester и Fappages"));
    pTitle.id = "pester-patch-section";
    d.append(pTitle);
    const pCard = el("div", "patch-card " + (pp.state === "patched" ? "ok" : pp.state === "stock" ? "warn" : pp.state === "unknown" ? "bad" : ""));
    const pStatusText = pp.state === "patched"
      ? tr("Patched — 50 Pester AI profile portraits + custom Pester (flame) & Fappages (\"FP\") phone icons installed.", "已打补丁 —— 已安装 50 张 Pester AI 头像 + 自定义 Pester（火焰）与 Fappages（\"FP\"）手机图标。", "Патч установлен — 50 ИИ-портретов Pester и кастомные иконки Pester (огонь) и Fappages (\"FP\") добавлены.")
      : pp.state === "stock"
        ? tr("Not patched — stock game has placeholder icons/cards. Click Apply below (takes ~0.5s, backs up original automatically).", "未打补丁 —— 原版游戏只有占位的图标/卡片。请点击下方的应用按钮（约 0.5 秒，会自动备份原始文件）。", "Не пропатчено — в оригинальной игре стоят заглушки иконок/карточек. Нажмите «Применить» ниже (~0,5 сек, оригинал сохранится в бэкап).")
        : localizeMessage(pp.detail) || tr("Pick your the Xbox title game folder to patch Pester portraits & custom phone app icons.", "请选择你的 Xbox 版游戏文件夹，以便为 Pester 头像和自定义手机应用图标打补丁。", "Выберите папку с игрой, чтобы установить портреты Pester и кастомные иконки приложений.");
    pCard.append(el("div", "patch-status", pStatusText));
    if (pp.game_dir) {
      pCard.append(el("div", "patch-path", pp.game_dir));
    }
    d.append(pCard);

    const pActions = el("div", "actions-row");
    if (pp.state !== "patched") {
      const pApplyBtn = el("button", "btn primary", busy ? tr("Patching…", "正在打补丁…", "Применение патча…") : tr("Apply Pester & Fappages UI Patch", "应用 Pester 与 Fappages 界面补丁", "Применить патч Pester и Fappages"));
      pApplyBtn.disabled = busy || S.running || pp.state === "unknown";
      pApplyBtn.onclick = () => applyPesterPatch(false);
      pActions.append(pApplyBtn);
      zones[1].push({
        el: pApplyBtn,
        help: tr("Backs up data\\ttdb\\ui\\ttdb_ui.ttpf (.bbc-orig) and patches ONLY 52 unused slots with 50 Pester AI portraits + custom Pester & Fappages phone icons.", "备份 data\\ttdb\\ui\\ttdb_ui.ttpf（.bbc-orig），并仅修补 52 个未使用的槽位，写入 50 张 Pester AI 头像 + 自定义 Pester 与 Fappages 手机图标。", "Создаёт бэкап data\\ttdb\\ui\\ttdb_ui.ttpf (.bbc-orig) и патчит ТОЛЬКО 52 неиспользуемых слота, добавляя 50 ИИ-портретов Pester и кастомные иконки Pester и Fappages."),
        act: () => applyPesterPatch(false),
        disabled: pApplyBtn.disabled,
      });
    } else if (pp.backup) {
      const pRestBtn = el("button", "btn", busy ? tr("Restoring…", "正在还原…", "Восстановление…") : tr("Restore Original UI Archive", "还原原始 UI 归档", "Восстановить исходный архив UI"));
      pRestBtn.disabled = busy || S.running;
      pRestBtn.onclick = restorePesterPatch;
      pActions.append(pRestBtn);
      zones[1].push({
        el: pRestBtn,
        help: tr("Restores the untouched stock ttdb_ui.ttpf from ttdb_ui.ttpf.bbc-orig.", "从 ttdb_ui.ttpf.bbc-orig 还原未经修改的原版 ttdb_ui.ttpf。", "Восстанавливает нетронутый оригинальный ttdb_ui.ttpf из ttdb_ui.ttpf.bbc-orig."),
        act: restorePesterPatch,
        disabled: pRestBtn.disabled,
      });
    }
    d.append(pActions);
  }
  if (m.id === "undress-wardrobe" || m.id === "intimacy" || m.id === "vi-body") {
    const mp = S.mandy_patch || { state: "not_set", game_dir: null, ttpf_path: null, backup: false, detail: "" };
    d.append(el("div", "section-title", tr("Mandy Skin & Areola Texture Patch", "Mandy 皮肤与乳晕贴图补丁", "Патч текстур кожи и ареол Мэнди")));
    const card = el("div", "patch-card " + (mp.state === "patched" ? "ok" : mp.state === "stock" ? "warn" : mp.state === "unknown" ? "bad" : ""));
    const statusText = mp.state === "patched"
      ? tr("Patched — Mandy's chest skin has tone-matched rosy-tan areolas.", "已打补丁 —— Mandy 的胸部皮肤已换上肤色匹配的玫瑰棕色乳晕。", "Патч установлен — для текстуры груди Мэнди добавлены ареолы в тон кожи.")
      : mp.state === "stock"
        ? tr("Not patched — stock game has no painted areolas on Mandy. Click Apply below (backs up original automatically).", "未打补丁 —— 原版游戏中 Mandy 没有绘制乳晕。请点击下方的应用按钮（会自动备份原始文件）。", "Не пропатчено — в оригинальной игре у Мэнди нет текстуры ареол. Нажмите «Применить» ниже (оригинал сохранится в бэкап).")
        : localizeMessage(mp.detail) || tr("Pick your the Xbox title game folder to patch Mandy's chest texture.", "请选择你的 Xbox 版游戏文件夹，以便为 Mandy 的胸部贴图打补丁。", "Выберите папку с игрой, чтобы применить патч текстуры груди Мэнди.");
    card.append(el("div", "patch-status", statusText));
    if (mp.game_dir) {
      card.append(el("div", "patch-path", mp.game_dir));
    }
    d.append(card);

    const actions = el("div", "actions-row");
    if (mp.state !== "patched") {
      const applyBtn = el("button", "btn primary", busy ? tr("Patching…", "正在打补丁…", "Применение патча…") : tr("Apply Mandy Areola Patch", "应用 Mandy 乳晕补丁", "Применить патч ареол Мэнди"));
      applyBtn.disabled = busy || S.running || mp.state === "unknown";
      applyBtn.onclick = applyMandyPatch;
      actions.append(applyBtn);
      zones[1].push({
        el: applyBtn,
        help: tr("Backs up data\\ttdb\\peds\\ttdb_peds_1_3.ttpf (.bbc-orig) and patches ONLY Mandy's chest diffuse (#988) with rosy-tan areolas.", "备份 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf（.bbc-orig），并仅修补 Mandy 的胸部漫反射贴图（#988），换上玫瑰棕色乳晕。", "Создаёт бэкап data\\ttdb\\peds\\ttdb_peds_1_3.ttpf (.bbc-orig) и патчит ТОЛЬКО диффузную текстуру груди Мэнди (#988)."),
        act: applyMandyPatch,
        disabled: applyBtn.disabled,
      });
    } else if (mp.backup) {
      const restBtn = el("button", "btn", busy ? tr("Restoring…", "正在还原…", "Восстановление…") : tr("Restore Original Texture", "还原原始贴图", "Восстановить исходную текстуру"));
      restBtn.disabled = busy || S.running;
      restBtn.onclick = restoreMandyPatch;
      actions.append(restBtn);
      zones[1].push({
        el: restBtn,
        help: tr("Restores the untouched stock ttdb_peds_1_3.ttpf from ttdb_peds_1_3.ttpf.bbc-orig.", "从 ttdb_peds_1_3.ttpf.bbc-orig 还原未经修改的原版 ttdb_peds_1_3.ttpf。", "Восстанавливает нетронутый оригинальный ttdb_peds_1_3.ttpf из ttdb_peds_1_3.ttpf.bbc-orig."),
        act: restoreMandyPatch,
        disabled: restBtn.disabled,
      });
    }
    const dirBtn = el("button", "btn", mp.game_dir ? tr("Change the Xbox title Folder", "更改 Xbox 版游戏文件夹", "Изменить папку с игрой") : tr("Pick the Xbox title Folder", "选择 Xbox 版游戏文件夹", "Выбрать папку с игрой"));
    dirBtn.disabled = busy || S.running;
    dirBtn.onclick = pickGameDir;
    actions.append(dirBtn);
    zones[1].push({
      el: dirBtn,
      help: tr("Pick your the Xbox title game folder (the folder containing data\\ttdb\\peds\\ttdb_peds_1_3.ttpf).", "选择你的 Xbox 版游戏文件夹（即包含 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf 的文件夹）。", "Выберите папку с игрой (содержащую data\\ttdb\\peds\\ttdb_peds_1_3.ttpf)."),
      act: pickGameDir,
      disabled: dirBtn.disabled,
    });
    d.append(actions);
  }
  if (m.id === "intimacy") {
    const kb = S.visf_keybinds || {
      preset: "default",
      pad_preset: "standard",
      controller_swap_modifiers: false,
      keys: {},
      pad: {},
      ini_path: null,
    };
    d.append(el("div", "section-title", tr("VISF Controls & Keybinds (Live Hot-Reload)", "VISF 控制与按键绑定（实时热重载）", "Управление и клавиши VISF (применяются на лету)")));
    const kbCard = el("div", "patch-card");

    const devRow = el("div", "launcher-switch");
    [
      ["keyboard", tr("Keyboard + Mouse", "键盘 + 鼠标", "Клавиатура + Мышь")],
      ["controller", tr("Controller (Xbox / PlayStation)", "手柄（Xbox / PlayStation）", "Геймпад (Xbox / PlayStation)")],
    ].forEach(([did, dlbl]) => {
      const db = el("button", "pill-btn" + (kbDeviceTab === did ? " active" : ""), dlbl);
      db.onclick = () => {
        kbDeviceTab = did;
        capturingKeyAction = null;
        kbCapMod = null;
        capturingPadAction = null;
        padCapFirstBtn = null;
        render();
      };
      devRow.append(db);
    });
    kbCard.append(devRow);

    const isPromptCapture = capturingKeyAction === "spend_time" || capturingKeyAction === "send_home";
    const promptKeyList = (kb.prompt_keys && kb.prompt_keys.length)
      ? kb.prompt_keys.join(", ")
      : "F, Space, Shift, R, Tab, Q, RMB, LMB, Ctrl, C, E, Up, Down, Left, V";
    kbCard.append(el(
      "div",
      "patch-status",
      capturingKeyAction
        ? (isPromptCapture
            ? tr(`Native prompt keycap bind — press or combine keys from your bindings.ini (${promptKeyList}) (Esc to cancel)...`, `原生提示键帽绑定 —— 按下或组合 bindings.ini 中的按键（${promptKeyList}）（Esc 取消）…`, `Нативная клавиша подсказки — нажмите или скомбинируйте клавиши из bindings.ini (${promptKeyList}) (Esc для отмены)…`)
            : tr("Press a key, hold Alt/Ctrl/Shift + key, click RMB/MMB/Mouse4/Mouse5, or scroll wheel (Esc to cancel)...", "按下一个按键、按住 Alt/Ctrl/Shift + 按键、点击 RMB/MMB/Mouse4/Mouse5，或使用滚轮（Esc 取消）…", "Нажмите клавишу, зажмите Alt/Ctrl/Shift + клавишу, нажмите ПКМ/СКМ/Mouse4/Mouse5 или прокрутите колесо (Esc для отмены)…"))
        : capturingPadAction
          ? tr("Tap any button for a singular bind, or hold any button + press a second for a combo (Esc to cancel)...", "轻按任意按钮即为单键绑定，或按住一个按钮再按第二个组成组合键（Esc 取消）…", "Нажмите кнопку для одиночного бинда или зажмите одну и нажмите вторую для комбинации (Esc для отмены)…")
          : kbDeviceTab === "controller"
            ? tr("Pick a controller preset or click any bind below — tap one button (e.g. Y) or hold one + press another for any combo (e.g. LB+Y, LT+X, L3+Y). Saves to intimacy-keys.ini and applies live in-game.", "选择手柄预设，或点击下方任一绑定 —— 轻按一个按钮（如 Y），或按住一个再按另一个组成组合键（如 LB+Y、LT+X、L3+Y）。会保存到 intimacy-keys.ini 并在游戏内实时生效。", "Выберите пресет геймпада или нажмите на любую привязку ниже — нажмите одну кнопку (напр. Y) или зажмите одну и нажмите вторую для комбо (напр. LB+Y, LT+X, L3+Y). Сохраняется в intimacy-keys.ini и применяется в игре на лету.")
            : tr("Pick a KB+M preset or click any bind below — tap a key, hold Ctrl/Shift/Alt + key for a combo (e.g. Ctrl+E, Ctrl+R), click Mouse4/Mouse5/MMB/RMB, or scroll wheel. Spend Time & Send Home use native bindings.ini keycap icons.", "选择键鼠预设，或点击下方任一绑定 —— 轻按一个按键、按住 Ctrl/Shift/Alt + 按键组成组合键（如 Ctrl+E、Ctrl+R）、点击 Mouse4/Mouse5/MMB/RMB，或使用滚轮。「共度时光」和「送回家」使用原生 bindings.ini 键帽图标。", "Выберите пресет К+М или нажмите на любую привязку ниже — нажмите клавишу, Ctrl/Shift/Alt + клавишу (напр. Ctrl+E, Ctrl+R), Mouse4/Mouse5/СКМ/ПКМ или колесо мыши. «Провести время» и «Отправить домой» используют нативные иконки из bindings.ini.")
    ));
    if (kb.ini_path) {
      kbCard.append(el("div", "patch-path", kb.ini_path));
    }

    if (kbDeviceTab === "keyboard") {
      const presetRow = el("div", "launcher-switch");
      [
        ["default", tr("Default (Full KB)", "默认（全键盘）", "По умолчанию (полная клавиатура)")],
        ["tkl", tr("TKL / 60% (No Numpad)", "TKL / 60%（无小键盘）", "TKL / 60% (без Numpad)")],
        ["vodka_safe", tr("VODKA-Safe (No F7/F10)", "VODKA 安全（无 F7/F10）", "Для VODKA (без F7/F10)")],
        ["vodka_tkl", "VODKA + TKL"],
      ].forEach(([pid, plbl]) => {
        const pb = el("button", "pill-btn" + (kb.preset === pid ? " active" : ""), plbl);
        pb.disabled = !S.root || busy;
        pb.onclick = async () => {
          capturingKeyAction = null;
          kbCapMod = null;
          capturingPadAction = null;
          try { S = await call("apply_visf_keybind_preset", { preset: pid }); toast(tr(`Applied ${plbl} keybinds.`, `已应用${plbl}按键绑定。`, `Применён пресет клавиш: ${plbl}.`), true); } catch { return; }
          render();
        };
        presetRow.append(pb);
      });
      kbCard.append(presetRow);

      keyboardGroups().forEach((grp) => {
        kbCard.append(el("div", "det-label", grp.title));
        const grid = el("div", "kb-grid");
        grp.items.forEach(([act, lbl]) => {
          const row = el("div", "kb-row");
          row.append(el("span", "kb-lbl", lbl));
          const isCap = capturingKeyAction === act;
          const curVal = (kb.keys && kb.keys[act]) || "None";
          const isPromptDefault = (act === "spend_time" || act === "send_home") && curVal === "None";
          const capText = kbCapMod ? tr(`${kbCapMod}+… (or release)`, `${kbCapMod}+…（或松开）`, `${kbCapMod}+… (или отпустите)`) : tr("Press key / mouse…", "按下按键 / 鼠标…", "Нажмите клавишу / мышь…");
          const displayVal = isCap ? capText : (isPromptDefault ? tr("Game Prompt", "游戏提示按键", "Подсказка игры") : (curVal === "None" ? tr("None", "无", "Нет") : curVal));
          const kbtn = el("button", "kb-btn" + (isCap ? " capturing" : ""), displayVal);
          kbtn.disabled = !S.root || busy;
          kbtn.onclick = () => startKeyCapture(act);
          const clr = el("button", "kb-clear", "×");
          clr.title = isPromptDefault ? tr("Already using Game Prompt", "已在使用游戏提示按键", "Уже используется подсказка игры") : tr("Reset to None / Game Prompt", "重置为无 / 游戏提示按键", "Сбросить на «Нет» / «Подсказка игры»");
          clr.disabled = !S.root || busy || curVal === "None";
          clr.onclick = async () => {
            capturingKeyAction = null;
            kbCapMod = null;
            try { S = await call("set_visf_keybind", { action: act, value: "None" }); } catch { return; }
            render();
          };
          row.append(kbtn, clr);
          grid.append(row);
        });
        kbCard.append(grid);
      });
    } else {
      const padPresetRow = el("div", "launcher-switch");
      [
        [false, "standard", tr("Standard (LB Actions / RB Move)", "标准（LB 动作 / RB 移动）", "Стандарт (LB — действия / RB — движение)")],
        [true, "swapped", tr("Swapped (RB Actions / LB Move)", "互换（RB 动作 / LB 移动）", "Инверсия (RB — действия / LB — движение)")],
      ].forEach(([swapVal, pid, plbl]) => {
        const pb = el("button", "pill-btn" + (kb.pad_preset === pid ? " active" : ""), plbl);
        pb.disabled = !S.root || busy;
        pb.onclick = async () => {
          capturingKeyAction = null;
          kbCapMod = null;
          capturingPadAction = null;
          padCapFirstBtn = null;
          try { S = await call("set_visf_controller_swap", { swap: swapVal }); toast(tr(`Applied ${plbl} controller binds.`, `已应用${plbl}手柄绑定。`, `Применены привязки геймпада: ${plbl}.`), true); } catch { return; }
          render();
        };
        padPresetRow.append(pb);
      });
      kbCard.append(padPresetRow);

      controllerGroups().forEach((grp) => {
        kbCard.append(el("div", "det-label", grp.title));
        const grid = el("div", "kb-grid");
        grp.items.forEach(([act, lbl]) => {
          const row = el("div", "kb-row");
          row.append(el("span", "kb-lbl", lbl));
          const isCap = capturingPadAction === act;
          const curVal = (kb.pad && kb.pad[act]) || "None";
          const isPromptDefault = (act === "pad_spend_time" || act === "pad_send_home") && curVal === "None";
          const capText = padCapFirstBtn ? tr(`${padCapFirstBtn}+… (or release)`, `${padCapFirstBtn}+…（或松开）`, `${padCapFirstBtn}+… (или отпустите)`) : tr("Press button…", "按下按钮…", "Нажмите кнопку…");
          const displayVal = isCap ? capText : (isPromptDefault ? tr("Game Prompt", "游戏提示按键", "Подсказка игры") : (curVal === "None" ? tr("None", "无", "Нет") : curVal));
          const pbtn = el("button", "kb-btn" + (isCap ? " capturing" : ""), displayVal);
          pbtn.disabled = !S.root || busy;
          pbtn.onclick = () => startPadCapture(act);
          const clr = el("button", "kb-clear", "×");
          clr.title = isPromptDefault ? tr("Already using Game Prompt", "已在使用游戏提示按键", "Уже используется подсказка игры") : tr("Reset to None / Game Prompt", "重置为无 / 游戏提示按键", "Сбросить на «Нет» / «Подсказка игры»");
          clr.disabled = !S.root || busy || curVal === "None";
          clr.onclick = async () => {
            capturingPadAction = null;
            padCapFirstBtn = null;
            try { S = await call("set_visf_padbind", { action: act, value: "None" }); } catch { return; }
            render();
          };
          row.append(pbtn, clr);
          grid.append(row);
        });
        kbCard.append(grid);
      });
    }
    d.append(kbCard);
  }
}

function renderInstall() {
  const n = nav.install;
  zones = [[], []];
  const iNotice = $("install-notice");
  if (iNotice) {
    iNotice.replaceChildren();
    iNotice.hidden = true;
    if (needsPesterPatch() && !S.running) {
      renderPesterWarning(iNotice, false);
    }
  }
  // Step 1
  const detected = Array.isArray(S.detected_launchers) ? S.detected_launchers : [];
  const larpDet = detected.find((d) => d.family === "LARP");
  const vodkaDet = detected.find((d) => d.family === "VODKA");
  const activeFam = S.launcher && S.launcher.family ? S.launcher.family : "";
  const bLarp = $("btn-use-larp");
  const bVodka = $("btn-use-vodka");
  bLarp.classList.toggle("active", activeFam === "LARP");
  bVodka.classList.toggle("active", activeFam === "VODKA");
  bLarp.textContent = larpDet ? tr(`LARP (${larpDet.folder_name})`, `LARP（${larpDet.folder_name}）`, `LARP (${larpDet.folder_name})`) : tr("LARP (Browse...)", "LARP（浏览…）", "LARP (Обзор…)");
  bVodka.textContent = vodkaDet ? tr(`VODKA (${vodkaDet.folder_name})`, `VODKA（${vodkaDet.folder_name}）`, `VODKA (${vodkaDet.folder_name})`) : tr("VODKA (Browse...)", "VODKA（浏览…）", "VODKA (Обзор…)");
  bLarp.disabled = busy || S.running;
  bVodka.disabled = busy || S.running;
  bLarp.onclick = () => (larpDet ? selectLauncher(larpDet.path) : pickFolder());
  bVodka.onclick = () => (vodkaDet ? selectLauncher(vodkaDet.path) : pickFolder());

  const detBox = $("launcher-detected");
  detBox.replaceChildren();
  if (detected.length > 1) {
    detBox.hidden = false;
    detBox.append(el("span", "det-label", tr("Detected:", "已检测到：", "Обнаружено:")));
    detected.forEach((d) => {
      const cb = el("button", "det-chip" + (d.active ? " active" : ""), `${d.label} · ${d.folder_name}`);
      cb.title = d.path;
      cb.disabled = busy || S.running || d.active;
      cb.onclick = () => selectLauncher(d.path);
      detBox.append(cb);
    });
  } else {
    detBox.hidden = true;
  }

  $("root-path").textContent = S.root || tr("Not picked yet", "尚未选择", "Ещё не выбрана");
  $("step1").classList.toggle("done", !!S.root);
  $("btn-pick").textContent = S.root ? tr("Change", "更改", "Изменить") : tr("Browse", "浏览", "Обзор");
  const ls = $("larp-state");
  const ubtn = $("btn-update-larp");
  if (S.larp_update) {
    ls.hidden = false;
    if (S.legacy_compiled_exe) {
      ls.textContent = tr(`Older compiled-in modded larp.exe detected — click Install Stock LARP (v${S.larp_update.latest}) so Universal mods like Custom Radio load properly (keeps mods, custom radios & saves).`, `检测到内置了旧版模组的 larp.exe —— 请点击“安装原版 LARP”（v${S.larp_update.latest}），以便通用模组（如自定义电台）正常加载（会保留模组、自定义电台和存档）。`, `Обнаружен устаревший larp.exe со вшитыми модами — нажмите «Установить оригинальный LARP» (v${S.larp_update.latest}), чтобы универсальные моды (например, Своё радио) работали корректно (моды, радио и сохранения останутся).`);
      ls.className = "state warn";
      ubtn.hidden = false;
      ubtn.textContent = tr(`Install Stock v${S.larp_update.latest}`, `安装原版 v${S.larp_update.latest}`, `Оригинал v${S.larp_update.latest}`);
      ubtn.disabled = busy || S.running || !S.larp_update.asset_name;
    } else if (S.larp_update.available) {
      ls.textContent = tr(`LARP v${S.larp_update.current} installed — v${S.larp_update.latest} is out (updates LARP while keeping your mods, custom radios & saves).`, `已安装 LARP v${S.larp_update.current} —— 新版本 v${S.larp_update.latest} 已发布（更新 LARP 的同时会保留你的模组、自定义电台和存档）。`, `Установлен LARP v${S.larp_update.current} — доступна v${S.larp_update.latest} (обновляет LARP с сохранением модов, радио и сохранений).`);
      ls.className = "state warn";
      ubtn.hidden = false;
      ubtn.textContent = tr(`Update to v${S.larp_update.latest}`, `更新到 v${S.larp_update.latest}`, `Обновить до v${S.larp_update.latest}`);
      ubtn.disabled = busy || S.running || !S.larp_update.asset_name;
    } else {
      ls.textContent = tr(`LARP v${S.larp_update.current} — up to date with larpcity/larp.`, `LARP v${S.larp_update.current} —— 已与 larpcity/larp 保持最新。`, `LARP v${S.larp_update.current} — установлена актуальная версия larpcity/larp.`);
      ls.className = "state ok";
      ubtn.hidden = true;
    }
  } else if (S.launcher && S.launcher.family === "VODKA") {
    ls.hidden = false;
    const vv = S.launcher.version ? ` v${S.launcher.version}` : "";
    ls.textContent = tr(`VODKA${vv} detected — use VODKA Launcher for VODKA updates & launching (your BBC mods stay intact automatically).`, `已检测到 VODKA${vv} —— 请使用 VODKA Launcher 来更新和启动 VODKA（你的 BBC 模组会自动保持完好）。`, `Обнаружен VODKA${vv} — используйте VODKA Launcher для обновления и запуска VODKA (ваши моды BBC сохранятся автоматически).`);
    ls.className = "state ok";
    ubtn.hidden = true;
  } else {
    ls.hidden = true;
    ubtn.hidden = true;
  }
  // Step 2
  const st = $("install-state");
  let btn = tr("Install", "安装", "Установить");
  const blocked = S.launcher && !S.launcher.ok;
  const isVodka = S.launcher && S.launcher.family === "VODKA";
  const modeLabel = S.install_mode === "universal"
    ? (isVodka ? tr(" (Universal DLL — survives VODKA updates)", "（通用 DLL —— 不受 VODKA 更新影响）", " (Универсальная DLL — сохраняется при обновлениях VODKA)") : tr(" (Universal DLL — survives LARP updates)", "（通用 DLL —— 不受 LARP 更新影响）", " (Универсальная DLL — сохраняется при обновлениях LARP)"))
    : "";
  if (!S.root) { st.textContent = tr("Pick your launcher folder first.", "请先选择你的启动器文件夹。", "Сначала выберите папку лаунчера."); st.className = "state"; }
  else if (blocked && !S.installed) { st.textContent = localizeMessage(S.launcher.message); st.className = "state bad"; }
  else if (S.legacy_compiled_exe) { st.textContent = tr("Older compiled-in modded larp.exe is still in bin\\ — click Install/Update (restores backup) or Install Stock LARP in Step 1 so Custom Radio loads.", "内置旧版模组的 larp.exe 仍在 bin\\ 中 —— 请点击安装/更新（会还原备份），或在步骤 1 中安装原版 LARP，以便自定义电台正常加载。", "В bin\\ всё ещё находится устаревший larp.exe со вшитыми модами — нажмите «Обновить» (восстановит бэкап) или установите оригинальный LARP на Шаге 1."); st.className = "state warn"; btn = tr("Update", "更新", "Обновить"); }
  else if (S.installed && S.up_to_date) { st.textContent = tr(`Installed: v${S.installed}${modeLabel}. You're all set.`, `已安装：v${S.installed}${modeLabel}。一切就绪。`, `Установлено: v${S.installed}${modeLabel}. Всё готово.`); st.className = "state ok"; btn = tr("Reinstall", "重新安装", "Переустановить"); }
  else if (S.installed === "mismatch") { st.textContent = tr("Installed mod exe does not match this LARP version. Update or install universal mod support.", "已安装的模组 exe 与此 LARP 版本不匹配。请更新，或安装通用模组支持。", "Установленный exe модов не соответствует этой версии LARP. Обновите или установите универсальную поддержку модов."); st.className = "state warn"; btn = tr("Update", "更新", "Обновить"); }
  else if (S.installed === "outdated" || S.installed === "custom") { st.textContent = tr(`Outdated mod files installed${modeLabel}. Update to v${S.catalog.version} to get all latest mods & fixes.`, `已安装的模组文件已过期${modeLabel}。请更新到 v${S.catalog.version} 以获取全部最新模组和修复。`, `Установлены устаревшие файлы модов${modeLabel}. Обновите до v${S.catalog.version}, чтобы получить все новые моды и исправления.`); st.className = "state warn"; btn = tr("Update", "更新", "Обновить"); }
  else if (S.installed) { st.textContent = tr(`v${S.installed}${modeLabel} installed. v${S.catalog.version} is out.`, `已安装 v${S.installed}${modeLabel}。新版本 v${S.catalog.version} 已发布。`, `Установлена v${S.installed}${modeLabel}. Доступна v${S.catalog.version}.`); st.className = "state warn"; btn = tr("Update", "更新", "Обновить"); }
  else if (S.backup) { st.textContent = tr("Not installed: the launcher exe in place is stock (or changed by a launcher update).", "未安装：当前的启动器 exe 是原版（或被启动器更新替换过）。", "Не установлено: сейчас используется оригинальный exe лаунчера (или он был заменён обновлением)."); st.className = "state warn"; }
  else { st.textContent = tr("Not installed.", "未安装。", "Не установлено."); st.className = "state"; }
  $("step2").classList.toggle("done", !!S.installed && !!S.up_to_date);
  $("btn-install").textContent = btn;
  $("btn-install").disabled = !S.root || busy || S.running || blocked;
  // Local .zip manual install link is shown once a valid folder is picked (works offline / custom builds).
  $("btn-zip").hidden = !S.root;
  $("btn-zip").disabled = !S.root || busy || S.running;
  const found = S.launcher && S.launcher.ok ? localizeMessage(S.launcher.message) + " " : "";
  $("btn-getlarp").hidden = !blocked;
  const baseDesc = !S.root
    ? tr("Downloads and installs mod support automatically from github.com/fxceless/bbc-mods.", "自动从 github.com/fxceless/bbc-mods 下载并安装模组支持。", "Автоматически скачивает и устанавливает поддержку модов с github.com/fxceless/bbc-mods.")
    : blocked
      ? ""
      : S.launcher && S.launcher.universal
        ? (isVodka
            ? tr("Leaves vodka.exe untouched so future VODKA updates keep your mods working.", "不会改动 vodka.exe，因此后续 VODKA 更新后模组依然可用。", "Не изменяет vodka.exe, поэтому будущие обновления VODKA не сломают ваши моды.")
            : tr("Leaves bin\\larp.exe untouched so future LARP updates keep your mods working.", "不会改动 bin\\larp.exe，因此后续 LARP 更新后模组依然可用。", "Не изменяет bin\\larp.exe, поэтому будущие обновления LARP не сломают ваши моды."))
        : tr("Original files are backed up in bbc-backup first so you can restore anytime.", "原始文件会先备份到 bbc-backup，因此你随时可以还原。", "Оригинальные файлы сначала сохраняются в bbc-backup, чтобы их можно было восстановить в любой момент.");
  $("install-hint").textContent = `${found}${baseDesc}`.trim();
  // Step 3/4
  $("step3").classList.toggle("done", !!S.installed && Object.values(S.switches).some(Boolean));
  $("btn-restore").disabled = !S.backup || busy || S.running;

  const steps = [
    { el: $("step1"), btn: ubtn.hidden ? $("btn-pick") : ubtn, help: ubtn.hidden ? tr("Show the manager the LARP or VODKA folder you play from.", "告诉管理器你运行游戏所用的 LARP 或 VODKA 文件夹。", "Укажите менеджеру папку LARP или VODKA, из которой вы запускаете игру.") : tr("Updates LARP directly from larpcity/larp while keeping mods, launch.ps1/series-x.cmd/options.ini settings, custom radios, saves and shader cache intact.", "直接从 larpcity/larp 更新 LARP，同时保留模组、launch.ps1/series-x.cmd/options.ini 设置、自定义电台、存档和着色器缓存。", "Обновляет LARP напрямую с larpcity/larp, сохраняя моды, настройки launch.ps1/series-x.cmd/options.ini, радио, сохранения и кэш шейдеров.") },
    { el: $("step2"), btn: $("btn-install"), help: blockedHelp() || tr("Installs mod support into your LARP or VODKA folder. Universal mode works across LARP and VODKA updates without touching larp.exe or vodka.exe.", "将模组支持安装到你的 LARP 或 VODKA 文件夹。通用模式可在 LARP 和 VODKA 更新后继续工作，且不会改动 larp.exe 或 vodka.exe。", "Устанавливает поддержку модов в папку LARP или VODKA. Универсальный режим переживает обновления LARP и VODKA, не трогая larp.exe и vodka.exe.") },
    { el: $("step3"), btn: $("btn-gomods"), help: tr("Pick which mods are on.", "选择要启用哪些模组。", "Выберите, какие моды будут включены.") },
    { el: $("step4"), btn: $("btn-restore"), help: tr("Removes mod DLLs or restores backed-up original launcher files.", "移除模组 DLL，或还原备份的原始启动器文件。", "Удаляет DLL-файлы модов или восстанавливает резервные копии исходных файлов лаунчера.") },
  ];
  steps.forEach((s, i) => {
    s.el.onmouseenter = () => { n.idx[0] = i; applyFocus(); };
    zones[0].push({ el: s.el, help: s.help, act: () => s.btn.click(), disabled: s.btn.disabled });
  });
}

function blockedHelp() {
  return S.launcher && !S.launcher.ok ? localizeMessage(S.launcher.message) : "";
}

const settingsRows = () => [
  { name: tr("Start the game with", "启动游戏使用", "Запуск игры через"), help: tr("Which of your start files (or VODKA Launcher) the Play button uses.", "“启动游戏”按钮使用哪个启动文件（或 VODKA Launcher）。", "Какой файл запуска (или VODKA Launcher) использует кнопка «Играть».") },
  { name: tr("Launcher folder", "启动器文件夹", "Папка лаунчера"), help: tr("The LARP or VODKA folder you play from. Mod choices are saved in mods.ini there.", "你运行游戏所用的 LARP 或 VODKA 文件夹。模组选择保存在其中的 mods.ini 里。", "Папка LARP или VODKA, из которой вы играете. Выбор модов сохраняется там в mods.ini.") },
  { name: tr("Updates", "更新", "Обновления"), help: tr("Check for newer mod packages and newer upstream LARP releases from github.com/larpcity/larp.", "检查更新的模组包，以及 github.com/larpcity/larp 上更新的 LARP 上游版本。", "Проверка новых пакетов модов и свежих релизов LARP на github.com/larpcity/larp.") },
  { name: tr("About", "关于", "О программе"), help: tr("What this program does and doesn't do.", "本程序会做什么、不会做什么。", "Что делает и чего не делает эта программа.") },
];

function renderSettings() {
  const n = nav.settings;
  zones = [[], []];
  const list = $("settings-list");
  list.replaceChildren();
  settingsRows().forEach((row, i) => {
    const r = el("div", "row" + (i === n.idx[0] ? " selected" : ""));
    r.append(el("span", "name", row.name));
    r.onclick = () => { n.zone = 0; n.idx[0] = i; n.idx[1] = 0; render(); };
    list.append(r);
    const enter = () => { if (zones[1].length) { n.zone = 1; n.idx[1] = 0; render(); } };
    zones[0].push({ el: r, help: row.help, act: enter, right: enter, select: () => { n.idx[0] = i; n.idx[1] = 0; render(); } });
  });

  const d = $("settings-detail");
  d.replaceChildren();
  const hero = el("div", "hero menu");
  hero.append(el("h1", null, settingsRows()[n.idx[0]].name));
  d.append(hero);
  const addButton = (box, label, fn, help, disabled) => {
    const b = el("button", "btn", label);
    b.disabled = !!disabled;
    b.onclick = fn;
    box.append(b);
    zones[1].push({ el: b, act: fn, help, disabled });
  };

  if (n.idx[0] === 0) {
    if (!S.root) { d.append(el("div", "desc", tr("Pick your launcher folder first (Install tab).", "请先选择你的启动器文件夹（安装标签页）。", "Сначала выберите папку лаунчера (вкладка «Установка»)."))); return; }
    if (!S.scripts.length) { d.append(el("div", "desc", tr("No start files (.cmd, .bat, or vodka-launcher.exe) were found in your launcher folder.", "在你的启动器文件夹中没有找到启动文件（.cmd、.bat 或 vodka-launcher.exe）。", "В папке лаунчера не найдено файлов запуска (.cmd, .bat или vodka-launcher.exe)."))); return; }
    d.append(el("div", "section-title", tr("Start files found", "找到的启动文件", "Найденные файлы запуска")));
    const box = el("div", "switches");
    S.scripts.forEach((name) => {
      const r = el("div", "row");
      r.append(el("span", "name", name));
      const used = name === S.start;
      r.append(el("span", "val" + (used ? " on" : ""), used ? tr("In use", "使用中", "Выбран") : ""));
      const pick = async () => { S = await call("set_start", { name }); render(); };
      r.onclick = pick;
      box.append(r);
      zones[1].push({ el: r, act: pick, help: tr(`Play runs ${name}.`, `“启动游戏”会运行 ${name}。`, `Кнопка «Играть» запускает ${name}.`) });
    });
    d.append(box);
  } else if (n.idx[0] === 1) {
    const kv = el("div", "kv"); kv.append(el("b", null, tr("Folder", "文件夹", "Папка")), el("code", null, S.root || tr("Not picked yet", "尚未选择", "Ещё не выбрана")));
    const kv2 = el("div", "kv"); kv2.append(el("b", null, tr("Mod choices file", "模组选择文件", "Файл настроек модов")), el("code", null, S.ini || "-"));
    const kv3 = el("div", "kv"); kv3.append(el("b", null, tr("Launcher program", "启动器程序", "Программа лаунчера")), el("code", null, S.exe_name || "-"));
    d.append(kv, kv3, kv2);
    const box = el("div", "actions-row");
    addButton(box, tr("Open folder", "打开文件夹", "Открыть папку"), () => call("open_folder"), tr("Opens the launcher folder in Explorer.", "在资源管理器中打开启动器文件夹。", "Открывает папку лаунчера в Проводнике."), !S.root);
    addButton(box, S.root ? tr("Change", "更改", "Изменить") : tr("Browse", "浏览", "Обзор"), pickFolder, tr("Pick a different launcher folder.", "选择另一个启动器文件夹。", "Выбрать другую папку лаунчера."));
    d.append(box);
  } else if (n.idx[0] === 2) {
    const kv = el("div", "kv"); kv.append(el("b", null, tr("Mod list", "模组列表", "Список модов")), el("span", null, S.catalog_source === "online" ? tr("Online: newest release (fxceless/bbc-mods)", "在线：最新发布（fxceless/bbc-mods）", "Онлайн: последний релиз (fxceless/bbc-mods)") : tr("Built in (not checked online yet)", "内置（尚未在线检查）", "Встроенный (онлайн ещё не проверялся)")));
    const kv2 = el("div", "kv"); kv2.append(el("b", null, tr("Newest mod pack", "最新模组包", "Последний пакет модов")), el("span", null, "v" + S.catalog.version + (S.catalog.universal ? tr(" (Universal DLL)", "（通用 DLL）", " (Универсальная DLL)") : S.catalog.package ? "" : tr(" (no download yet)", "（暂无可下载文件）", " (загрузка пока недоступна)"))));
    const instText = !S.installed
      ? tr("No", "否", "Нет")
      : (S.installed === "outdated" || S.installed === "custom")
        ? tr(`Outdated (${S.install_mode || "universal"}) → v${S.catalog.version} available`, `已过期（${S.install_mode || "universal"}）→ 可更新到 v${S.catalog.version}`, `Устарело (${S.install_mode || "universal"}) → доступна v${S.catalog.version}`)
        : tr(`v${S.installed} (${S.install_mode || "legacy"})`, `v${S.installed}（${S.install_mode || "legacy"}）`, `v${S.installed} (${S.install_mode || "legacy"})`);
    const kv3 = el("div", "kv"); kv3.append(el("b", null, tr("Installed mods", "已安装模组", "Установленные моды")), el("span", null, instText));
    const isVodkaUpd = S.launcher && S.launcher.family === "VODKA";
    const kv4 = el("div", "kv");
    if (isVodkaUpd) {
      const vv = S.launcher.version ? `v${S.launcher.version} — ` : "";
      kv4.append(el("b", null, tr("VODKA launcher", "VODKA 启动器", "Лаунчер VODKA")), el("span", null, tr(`${vv}update via VODKA Launcher (BBC mods stay intact)`, `${vv}请通过 VODKA Launcher 更新（BBC 模组保持不变）`, `${vv}обновляйте через VODKA Launcher (моды BBC сохранятся)`)));
    } else {
      kv4.append(el("b", null, tr("Upstream LARP", "上游 LARP", "Оригинальный LARP")), el("span", null, S.larp_update ? (S.larp_update.available ? tr(`v${S.larp_update.current} → v${S.larp_update.latest} available`, `可更新：v${S.larp_update.current} → v${S.larp_update.latest}`, `Доступно обновление: v${S.larp_update.current} → v${S.larp_update.latest}`) : tr(`v${S.larp_update.current} (up to date)`, `v${S.larp_update.current}（已是最新）`, `v${S.larp_update.current} (актуально)`)) : tr("Not checked yet", "尚未检查", "Ещё не проверялось")));
    }
    const kv5 = el("div", "kv"); kv5.append(el("b", null, tr("Manager version", "管理器版本", "Версия менеджера")), el("span", null, "v" + (S.manager_version || "0.1.0") + (S.manager_update_available && S.catalog.manager ? tr(` → v${S.catalog.manager.version} available`, ` → 可更新到 v${S.catalog.manager.version}`, ` → доступна v${S.catalog.manager.version}`) : tr(" (up to date)", "（已是最新）", " (актуально)"))));
    d.append(kv, kv2, kv3, kv4, kv5);
    const box = el("div", "actions-row");
    addButton(
      box,
      S.auto_update_mods ? tr("Auto-update mods: On", "自动更新模组：开", "Автообновление модов: Вкл") : tr("Auto-update mods: Off", "自动更新模组：关", "Автообновление модов: Выкл"),
      async () => { S = await call("set_auto_update_mods", { on: !S.auto_update_mods }); render(); },
      tr("When on, automatically downloads and installs newer mod packs from fxceless/bbc-mods on launch.", "开启后，每次启动都会自动下载并安装 fxceless/bbc-mods 上更新的模组包。", "Если включено, при запуске автоматически скачивает и устанавливает новые пакеты модов с fxceless/bbc-mods.")
    );
    addButton(box, tr("Check for updates", "检查更新", "Проверить обновления"), checkUpdates, tr("Checks fxceless/bbc-mods and larpcity/larp for newer releases.", "检查 fxceless/bbc-mods 与 larpcity/larp 是否有更新的发布版本。", "Проверяет наличие новых релизов на fxceless/bbc-mods и larpcity/larp."));
    if (S.installed && !S.up_to_date && !S.running && (!S.launcher || S.launcher.ok)) {
      addButton(box, tr(`Update Mods to v${S.catalog.version}`, `将模组更新到 v${S.catalog.version}`, `Обновить моды до v${S.catalog.version}`), install, tr("Downloads and installs the newest mod DLLs and packs into your launcher folder.", "下载最新的模组 DLL 和模组包并安装到你的启动器文件夹。", "Скачивает и устанавливает новейшие DLL и пакеты модов в папку лаунчера."));
    }
    if (S.manager_update_available && S.catalog.manager) {
      addButton(box, tr(`Update Manager to v${S.catalog.manager.version}`, `将管理器更新到 v${S.catalog.manager.version}`, `Обновить менеджер до v${S.catalog.manager.version}`), updateManager, tr("Downloads and replaces BBC Mod Manager, then restarts.", "下载并替换 BBC Mod Manager，然后重启。", "Скачивает и заменяет BBC Mod Manager, затем перезапускает его."));
    }
    addButton(box, tr("Mod releases", "模组发布页", "Релизы модов"), () => call("open_releases"), tr("Opens the BBC Mods release page in your browser.", "在浏览器中打开 BBC Mods 的发布页面。", "Открывает страницу релизов BBC Mods в браузере."));
    addButton(box, tr("LARP releases", "LARP 发布页", "Релизы LARP"), () => call("open_larp_releases"), tr("Opens github.com/larpcity/larp/releases in your browser.", "在浏览器中打开 github.com/larpcity/larp/releases。", "Открывает github.com/larpcity/larp/releases в браузере."));
    addButton(box, tr("VODKA releases", "VODKA 发布页", "Релизы VODKA"), () => call("open_vodka_releases"), tr("Opens github.com/skuza-oss/vodka/releases in your browser.", "在浏览器中打开 github.com/skuza-oss/vodka/releases。", "Открывает github.com/skuza-oss/vodka/releases в браузере."));
    d.append(box);
  } else {
    d.append(el("div", "desc",
      tr("BBC Mod Manager puts the mods' launcher build in place, keeps a backup of what it replaces, and switches mods on and off. ", "BBC Mod Manager 会把模组所用的启动器版本放到合适位置、备份被替换的文件，并开关各个模组。", "BBC Mod Manager устанавливает поддержку модов в папку лаунчера, сохраняет резервные копии заменяемых файлов и позволяет включать и отключать моды. ") +
      tr("Downloads come only from the mods' own GitHub release page, and every download is checked (sha256) before anything is changed. ", "所有下载都只来自模组自己的 GitHub 发布页面，而且每次下载在改动任何东西之前都会校验（sha256）。", "Загрузки выполняются только с официальной страницы релизов на GitHub, и каждый файл проверяется по контрольной сумме (SHA-256) до внесения каких-либо изменений. ") +
      tr("It needs no administrator rights, changes nothing outside your launcher folder, and runs nothing in the background.", "它不需要管理员权限，不会改动你启动器文件夹之外的任何内容，也不会在后台运行任何程序。", "Программа не требует прав администратора, ничего не меняет за пределами папки лаунчера и не работает в фоне.")));
    d.append(el("div", "desc", tr("Free software under the GPL-3.0 licence. Fonts: Anton and Barlow Condensed (SIL Open Font License).", "基于 GPL-3.0 许可的自由软件。字体：Anton 与 Barlow Condensed（SIL Open Font License）。", "Свободное ПО под лицензией GPL-3.0. Шрифты: Anton и Barlow Condensed (SIL Open Font License).")));
  }
}

// ------------------------------------------------------------------ focus + help

function applyFocus() {
  document.querySelectorAll(".focus").forEach((e) => e.classList.remove("focus"));
  document.body.classList.toggle("zone-list", nav[tab].zone === 0);
  const n = nav[tab];
  let z = zones[n.zone] || [];
  if (!z.length && n.zone === 1) { n.zone = 0; z = zones[0]; }
  if (!z.length) { $("help").textContent = ""; renderHints(); return; }
  n.idx[n.zone] = Math.max(0, Math.min(n.idx[n.zone], z.length - 1));
  const item = z[n.idx[n.zone]];
  item.el.classList.add("focus");
  item.el.scrollIntoView({ block: "nearest" });
  $("help").textContent = item.help || "";
  renderHints();
}

function renderHints() {
  const h = $("hints");
  h.replaceChildren();
  const hint = (keys, text) => {
    const s = el("span");
    keys.forEach((k) => s.append(el("span", "key", k)));
    s.append(text);
    h.append(s);
  };
  const n = nav[tab];
  hint(["↑", "↓"], tr("Move", "移动", "Выбор"));
  if (tab === "mods" && n.zone === 1) { hint(["←", "→"], tr("Change", "切换", "Изменить")); hint(["Esc"], tr("Back", "返回", "Назад")); }
  else if (tab !== "install" && n.zone === 1) { hint(["Enter"], tr("Select", "选择", "Выбрать")); hint(["Esc"], tr("Back", "返回", "Назад")); }
  else hint(["Enter"], tr("Select", "选择", "Выбрать"));
  hint(["Q", "E"], tr("Tabs", "标签页", "Вкладки"));
  hint(["P"], tr("Play", "启动游戏", "Играть"));
}

function move(d) {
  const n = nav[tab];
  const z = zones[n.zone];
  if (!z.length) return;
  let i = n.idx[n.zone];
  for (let k = 0; k < z.length; k++) {
    i = (i + d + z.length) % z.length;
    if (!z[i].disabled || n.zone === 1 || tab !== "install") break;
  }
  n.idx[n.zone] = i;
  if (n.zone === 0 && z[i].select) z[i].select(); else applyFocus();
}

function current() {
  const n = nav[tab];
  return (zones[n.zone] || [])[n.idx[n.zone]];
}

function back() {
  const n = nav[tab];
  if (n.zone === 1) { n.zone = 0; render(); }
}

function setTab(t) {
  tab = t;
  render();
}

function key(k) {
  if (!$("modal").hidden) {
    if (k === "enter") confirmBox.open && confirmBox.open(true);
    if (k === "back") confirmBox.open && confirmBox.open(false);
    return;
  }
  const c = current();
  switch (k) {
    case "up": move(-1); break;
    case "down": move(1); break;
    case "left": if (c && c.left) c.left(); else back(); break;
    case "right": if (c && c.right) c.right(); break;
    case "enter": if (c && c.act && !c.disabled) c.act(); break;
    case "back": back(); break;
    case "prevtab": setTab(TABS[(TABS.indexOf(tab) + TABS.length - 1) % TABS.length]); break;
    case "nexttab": setTab(TABS[(TABS.indexOf(tab) + 1) % TABS.length]); break;
    case "play": play(); break;
  }
}

document.addEventListener("keydown", async (e) => {
  if (capturingPadAction) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      capturingPadAction = null;
      padCapFirstBtn = null;
      render();
    }
    return;
  }
  if (capturingKeyAction) {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      capturingKeyAction = null;
      kbCapMod = null;
      render();
      return;
    }
    if (e.key === "Meta") {
      return;
    }
    const modName = domModName(e);
    if (modName) {
      if (capturingKeyAction === "kb_move_mod") {
        commitKeyBind(capturingKeyAction, modName);
        return;
      }
      if (!kbCapMod) {
        kbCapMod = modName;
        render();
      }
      return;
    }
    const visfKey = domCodeToVisfKey(e);
    if (!visfKey) {
      toast(tr(`Unsupported key: ${e.code || e.key}`, `不支持的按键：${e.code || e.key}`, `Неподдерживаемая клавиша: ${e.code || e.key}`));
      return;
    }
    const act = capturingKeyAction;
    const mod = act === "kb_move_mod" ? null : activeEventMod(e);
    const val = mod && mod !== visfKey ? `${mod}+${visfKey}` : visfKey;
    commitKeyBind(act, val);
    return;
  }
  const map = {
    ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
    Enter: "enter", " ": "enter", Escape: "back", Backspace: "back",
    q: "prevtab", Q: "prevtab", e: "nexttab", E: "nexttab", p: "play", P: "play",
  };
  const k = map[e.key];
  if (k) { e.preventDefault(); key(k); }
});

document.addEventListener("keyup", (e) => {
  if (!capturingKeyAction || !kbCapMod) return;
  const modName = domModName(e);
  if (modName && modName === kbCapMod) {
    e.preventDefault();
    e.stopPropagation();
    commitKeyBind(capturingKeyAction, kbCapMod);
  }
});

document.addEventListener("mousedown", (e) => {
  if (!capturingKeyAction) return;
  const btnName = domMouseButtonToVisf(e.button);
  if (!btnName) return;
  const act = capturingKeyAction;
  const mod = act === "kb_move_mod" ? null : activeEventMod(e);
  // Let bare left-click interact with buttons (e.g. clicking the capturing button again to cancel);
  // capture LMB when paired with Alt/Ctrl/Shift, and capture RMB/MMB/Mouse4/Mouse5 anytime!
  if (btnName === "LMB" && !mod) return;
  e.preventDefault();
  e.stopPropagation();
  const val = mod ? `${mod}+${btnName}` : btnName;
  commitKeyBind(act, val);
}, true);

document.addEventListener("contextmenu", (e) => {
  if (capturingKeyAction || performance.now() < kbCapSuppressUntil) {
    e.preventDefault();
    e.stopPropagation();
  }
}, true);

document.addEventListener("auxclick", (e) => {
  if (capturingKeyAction || performance.now() < kbCapSuppressUntil) {
    e.preventDefault();
    e.stopPropagation();
  }
}, true);

document.addEventListener("click", (e) => {
  if (performance.now() < kbCapSuppressUntil) {
    e.preventDefault();
    e.stopPropagation();
  }
}, true);

document.addEventListener("wheel", (e) => {
  if (!capturingKeyAction) return;
  if (capturingKeyAction === "kb_move_mod") return;
  if (e.deltaY === 0) return;
  e.preventDefault();
  e.stopPropagation();
  const wName = e.deltaY < 0 ? "WheelUp" : "WheelDown";
  const mod = activeEventMod(e);
  const val = mod ? `${mod}+${wName}` : wName;
  commitKeyBind(capturingKeyAction, val);
}, { capture: true, passive: false });

// Controller: D-pad, A / B, LB / RB, Start.
// Only act when the manager window actually has OS focus so playing the game in the
// foreground with a controller never triggers background manager buttons (e.g. Open folder).
let winFocused = document.hasFocus();
window.addEventListener("focus", () => { winFocused = true; });
window.addEventListener("blur", () => { winFocused = false; });
listen("window-focus", (e) => { winFocused = !!e.payload; });

const padPrev = {};
async function commitPadBind(act, val) {
  capturingPadAction = null;
  padCapFirstBtn = null;
  try {
    S = await call("set_visf_padbind", { action: act, value: val });
    toast(tr(`Controller bound ${act.replace(/^pad_/, "")} → ${val}`, `手柄已绑定 ${act.replace(/^pad_/, "")} → ${val}`, `Геймпад: ${act.replace(/^pad_/, "")} → ${val}`), true);
  } catch { /* toast shown */ }
  render();
}

function pollPad() {
  const pads = navigator.getGamepads ? navigator.getGamepads() : [];
  const active = winFocused && document.hasFocus() && !document.hidden;

  if (capturingPadAction) {
    if (active) {
      const nowDown = snapshotPadButtons();
      for (const ign of [...padCapIgnore]) {
        if (!nowDown.has(ign)) padCapIgnore.delete(ign);
      }
      const fresh = [...nowDown].filter((i) => !padCapPrevDown.has(i) && !padCapIgnore.has(i));
      const released = [...padCapPrevDown].filter((i) => !nowDown.has(i) && !padCapIgnore.has(i));
      padCapPrevDown = nowDown;

      const act = capturingPadAction;
      if (fresh.length > 0) {
        const names = fresh.map((i) => PAD_BTN_NAMES[i]).filter(Boolean);
        if (padCapFirstBtn) {
          const second = names.find((n) => n !== padCapFirstBtn);
          if (second) commitPadBind(act, `${padCapFirstBtn}+${second}`);
        } else if (act === "pad_move_mod") {
          if (names[0]) commitPadBind(act, names[0]);
        } else if (names.length >= 2) {
          const first = names.find((n) => PAD_MOD_PREF.has(n)) || names[0];
          const second = names.find((n) => n !== first);
          if (second) commitPadBind(act, `${first}+${second}`);
        } else if (names[0]) {
          padCapFirstBtn = names[0];
          render();
        }
      } else if (padCapFirstBtn && released.some((i) => PAD_BTN_NAMES[i] === padCapFirstBtn)) {
        commitPadBind(act, padCapFirstBtn);
      }
    }
    // Keep padPrev synced so releasing captured buttons never triggers menu navigation next frame.
    for (const p of pads) {
      if (!p) continue;
      for (const b of [0, 1, 4, 5, 9, 12, 13, 14, 15]) {
        padPrev[p.index + ":" + b] = !!(p.buttons[b] && p.buttons[b].pressed);
      }
    }
    requestAnimationFrame(pollPad);
    return;
  }

  for (const p of pads) {
    if (!p) continue;
    const map = { 12: "up", 13: "down", 14: "left", 15: "right", 0: "enter", 1: "back", 4: "prevtab", 5: "nexttab", 9: "play" };
    for (const [b, k] of Object.entries(map)) {
      const down = !!(p.buttons[b] && p.buttons[b].pressed);
      const id = p.index + ":" + b;
      if (active && down && !padPrev[id]) key(k);
      padPrev[id] = down;
    }
    const ay = p.axes[1] || 0, ax = p.axes[0] || 0;
    const stick = ay < -0.6 ? "up" : ay > 0.6 ? "down" : ax < -0.6 ? "left" : ax > 0.6 ? "right" : null;
    const sid = p.index + ":stick";
    if (active && stick && padPrev[sid] !== stick) key(stick);
    padPrev[sid] = stick;
  }
  requestAnimationFrame(pollPad);
}
requestAnimationFrame(pollPad);

// ------------------------------------------------------------------ actions

function setBusy(b) {
  busy = b;
  $("ui-language").disabled = b;
  render();
}

function progress(show, stage, done, total) {
  $("progress").hidden = !show;
  const bar = $("bar");
  if (!show) return;
  const pct = total ? Math.round((done / total) * 100) : 0;
  bar.classList.toggle("indeterminate", !total);
  bar.style.width = pct + "%";
  const mb = (x) => (x / 1048576).toFixed(1);
  const downloading = stage.startsWith("Downloading");
  stage = localizeMessage(stage);
  $("progress-text").textContent = total && downloading
    ? `${stage}  ${mb(done)} / ${mb(total)} MB` : total ? `${stage}  ${pct}%` : stage + "…";
}

listen("progress", (e) => progress(true, e.payload.stage, e.payload.done, e.payload.total));

async function pickFolder() {
  try { S = await call("pick_folder"); } catch { return; }
  render();
  if (S.root) toast(tr("Launcher folder set.", "已设置启动器文件夹。", "Папка лаунчера выбрана."), true);
}

async function selectLauncher(path) {
  if (busy) return;
  try { S = await call("select_launcher", { path }); } catch { return; }
  render();
  const fam = S.launcher && S.launcher.family ? S.launcher.family : tr("Launcher", "启动器", "Лаунчер");
  toast(tr(`Switched to ${fam}.`, `已切换到 ${fam}。`, `Выбран лаунчер ${fam}.`), true);
}

async function pickGameDir() {
  if (busy || (S && S.running)) return;
  try { S = await call("pick_game_dir"); } catch { return; }
  render();
  if (S.mandy_patch && S.mandy_patch.game_dir) toast(tr("the Xbox title game folder set.", "已设置 Xbox 版游戏文件夹。", "Папка с игрой выбрана."), true);
}

async function applyMandyPatch() {
  if (busy || !S) return;
  if (S.running) { toast(tr("Close the Xbox title first before patching the texture file.", "请先关闭 Xbox 版游戏，再给贴图文件打补丁。", "Сначала закройте игру перед применением патча текстур.")); return; }
  const ok = await confirmBox(
    tr("Apply Mandy Skin/Areola Patch?", "应用 Mandy 皮肤/乳晕补丁？", "Применить патч кожи/ареол Мэнди?"),
    tr("Backs up data\\ttdb\\peds\\ttdb_peds_1_3.ttpf to ttdb_peds_1_3.ttpf.bbc-orig and patches ONLY Mandy's chest diffuse (#988) with tone-matched rosy-tan areolas (takes ~2 seconds). Lucia, Vicki, and all other textures stay untouched.", "会把 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf 备份为 ttdb_peds_1_3.ttpf.bbc-orig，并仅修补 Mandy 的胸部漫反射贴图（#988），换上肤色匹配的玫瑰棕色乳晕（约需 2 秒）。Lucia、Vicki 以及所有其它贴图都不会被改动。", "Создаст резервную копию data\\ttdb\\peds\\ttdb_peds_1_3.ttpf (в ttdb_peds_1_3.ttpf.bbc-orig) и пропатчит ТОЛЬКО диффузную текстуру груди Мэнди (#988) (~2 секунды). Текстуры Люсии, Вики и все остальные файлы останутся нетронутыми."),
    tr("Apply Patch", "应用补丁", "Применить патч")
  );
  if (!ok) return;
  setBusy(true);
  progress(true, tr("Preparing Mandy areola patch", "正在准备 Mandy 乳晕补丁", "Подготовка патча ареол Мэнди"), 0, 0);
  try {
    S = await call("apply_mandy_patch");
    if (S.mandy_patch && S.mandy_patch.state === "patched") {
      banner(tr("Mandy Areola Patch Applied", "Mandy 乳晕补丁已应用", "Патч ареол Мэнди применён"), tr("Original backed up as ttdb_peds_1_3.ttpf.bbc-orig.", "原始文件已备份为 ttdb_peds_1_3.ttpf.bbc-orig。", "Оригинал сохранён как ttdb_peds_1_3.ttpf.bbc-orig."));
    } else {
      toast(tr("Patch cancelled — no the Xbox title folder selected.", "补丁已取消 —— 未选择 Xbox 版游戏文件夹。", "Патч отменён — папка с игрой не выбрана."), true);
    }
  } catch {
    banner(tr("Mandy Patch Failed", "Mandy 补丁失败", "Ошибка патча Мэнди"), tr("See the message on the right.", "请查看右侧的提示信息。", "Подробности в сообщении справа."), true);
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function restoreMandyPatch() {
  if (busy || !S) return;
  if (S.running) { toast(tr("Close the Xbox title first before restoring the texture file.", "请先关闭 Xbox 版游戏，再还原贴图文件。", "Сначала закройте игру перед восстановлением файла текстур.")); return; }
  const ok = await confirmBox(
    tr("Restore Original Texture?", "还原原始贴图？", "Восстановить исходную текстуру?"),
    tr("Restores the untouched stock ttdb_peds_1_3.ttpf from ttdb_peds_1_3.ttpf.bbc-orig.", "从 ttdb_peds_1_3.ttpf.bbc-orig 还原未经修改的原版 ttdb_peds_1_3.ttpf。", "Восстановит нетронутый оригинальный ttdb_peds_1_3.ttpf из ttdb_peds_1_3.ttpf.bbc-orig."),
    tr("Restore", "还原", "Восстановить")
  );
  if (!ok) return;
  setBusy(true);
  progress(true, tr("Restoring original texture", "正在还原原始贴图", "Восстановление исходной текстуры"), 0, 0);
  try {
    S = await call("restore_mandy_patch");
    banner(tr("Original Texture Restored", "原始贴图已还原", "Исходная текстура восстановлена"), tr("Mandy's texture is back to stock.", "Mandy 的贴图已恢复为原版。", "Текстура Мэнди возвращена к оригиналу."));
  } catch {
    banner(tr("Restore Failed", "还原失败", "Ошибка восстановления"), tr("See the message on the right.", "请查看右侧的提示信息。", "Подробности в сообщении справа."), true);
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function applyPesterPatch(skipConfirm) {
  if (busy || !S) return false;
  if (S.running) { toast(tr("Close the Xbox title first before patching the UI archive.", "请先关闭 Xbox 版游戏，再给 UI 归档打补丁。", "Сначала закройте игру перед применением патча архива UI.")); return false; }
  if (skipConfirm !== true) {
    const ok = await confirmBox(
      tr("Apply Pester & Fappages UI Art Patch?", "应用 Pester 与 Fappages 界面美术补丁？", "Применить патч графики Pester и Fappages?"),
      tr("Backs up data\\ttdb\\ui\\ttdb_ui.ttpf to ttdb_ui.ttpf.bbc-orig and patches ONLY 52 unused slots with 50 AI Pester portraits plus custom Pester (flame) and Fappages (\"FP\") phone app icons (takes ~0.5 seconds). All stock UI and HUD textures stay untouched.", "会把 data\\ttdb\\ui\\ttdb_ui.ttpf 备份为 ttdb_ui.ttpf.bbc-orig，并仅修补 52 个未使用的槽位，写入 50 张 Pester AI 头像以及自定义的 Pester（火焰）和 Fappages（\"FP\"）手机应用图标（约需 0.5 秒）。所有原版 UI 和 HUD 贴图都不会被改动。", "Создаст резервную копию data\\ttdb\\ui\\ttdb_ui.ttpf (в ttdb_ui.ttpf.bbc-orig) и пропатчит ТОЛЬКО 52 неиспользуемых слота, добавив 50 ИИ-портретов Pester и кастомные иконки приложений Pester (огонь) и Fappages (\"FP\") (~0,5 сек). Все оригинальные текстуры UI и HUD останутся нетронутыми."),
      tr("Apply Patch", "应用补丁", "Применить патч")
    );
    if (!ok) return false;
  }
  setBusy(true);
  progress(true, tr("Applying Pester & Fappages UI art patch", "正在应用 Pester 与 Fappages 界面美术补丁", "Применение патча графики Pester и Fappages"), 0, 0);
  try {
    S = await call("apply_pester_patch");
    if (S.pester_patch && S.pester_patch.state === "patched") {
      banner(tr("Pester & Fappages UI Patch Applied", "Pester 与 Fappages 界面补丁已应用", "Патч графики Pester и Fappages применён"), tr("Original backed up as ttdb_ui.ttpf.bbc-orig.", "原始文件已备份为 ttdb_ui.ttpf.bbc-orig。", "Оригинал сохранён как ttdb_ui.ttpf.bbc-orig."));
      return true;
    } else {
      toast(tr("Patch cancelled — no the Xbox title folder selected.", "补丁已取消 —— 未选择 Xbox 版游戏文件夹。", "Патч отменён — папка с игрой не выбрана."), true);
      return false;
    }
  } catch {
    banner(tr("Pester UI Patch Failed", "Pester 界面补丁失败", "Ошибка патча Pester UI"), tr("See the message on the right.", "请查看右侧的提示信息。", "Подробности в сообщении справа."), true);
    return false;
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function restorePesterPatch() {
  if (busy || !S) return;
  if (S.running) { toast(tr("Close the Xbox title first before restoring the UI archive.", "请先关闭 Xbox 版游戏，再还原 UI 归档。", "Сначала закройте игру перед восстановлением архива UI.")); return; }
  const ok = await confirmBox(
    tr("Restore Original UI Archive?", "还原原始 UI 归档？", "Восстановить исходный архив UI?"),
    tr("Restores the untouched stock ttdb_ui.ttpf from ttdb_ui.ttpf.bbc-orig.", "从 ttdb_ui.ttpf.bbc-orig 还原未经修改的原版 ttdb_ui.ttpf。", "Восстановит нетронутый оригинальный ttdb_ui.ttpf из ttdb_ui.ttpf.bbc-orig."),
    tr("Restore", "还原", "Восстановить")
  );
  if (!ok) return;
  setBusy(true);
  progress(true, tr("Restoring original UI archive", "正在还原原始 UI 归档", "Восстановление исходного архива UI"), 0, 0);
  try {
    S = await call("restore_pester_patch");
    banner(tr("Original UI Archive Restored", "原始 UI 归档已还原", "Исходный архив UI восстановлен"), tr("ttdb_ui.ttpf is back to stock.", "ttdb_ui.ttpf 已恢复为原版。", "Файл ttdb_ui.ttpf возвращён к оригиналу."));
  } catch {
    banner(tr("Restore Failed", "还原失败", "Ошибка восстановления"), tr("See the message on the right.", "请查看右侧的提示信息。", "Подробности в сообщении справа."), true);
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function updateLarp() {
  if (busy || !S || !S.larp_update) return;
  if (!S.larp_update.available && !S.legacy_compiled_exe) return;
  const title = S.legacy_compiled_exe
    ? tr(`Install stock LARP v${S.larp_update.latest}?`, `要安装原版 LARP v${S.larp_update.latest} 吗？`, `Установить оригинальный LARP v${S.larp_update.latest}?`)
    : tr(`Update LARP to v${S.larp_update.latest}?`, `要将 LARP 更新到 v${S.larp_update.latest} 吗？`, `Обновить LARP до v${S.larp_update.latest}?`);
  const ok = await confirmBox(
    title,
    tr(`Downloads official stock LARP v${S.larp_update.latest} from github.com/larpcity/larp and updates your folder in place. Your Universal mods, mods.ini, custom radios, saves and shader cache stay untouched.`, `会从 github.com/larpcity/larp 下载官方原版 LARP v${S.larp_update.latest} 并就地更新你的文件夹。你的通用模组、mods.ini、自定义电台、存档和着色器缓存都会保持不变。`, `Скачает официальный оригинальный LARP v${S.larp_update.latest} с github.com/larpcity/larp и обновит вашу папку. Ваши универсальные моды, mods.ini, радиостанции, сохранения и кэш шейдеров останутся нетронутыми.`),
    S.legacy_compiled_exe ? tr("Install Stock LARP", "安装原版 LARP", "Установить оригинал LARP") : tr("Update LARP", "更新 LARP", "Обновить LARP")
  );
  if (!ok) return;
  setBusy(true);
  progress(true, tr("Checking larpcity/larp releases", "正在检查 larpcity/larp 的发布版本", "Проверка релизов larpcity/larp"), 0, 0);
  try {
    S = await call("update_larp");
    banner(tr(`Stock LARP v${S.larp_update ? S.larp_update.current : ""} ready`, `原版 LARP v${S.larp_update ? S.larp_update.current : ""} 已就绪`, `Оригинальный LARP v${S.larp_update ? S.larp_update.current : ""} готов`), tr("Your mods, custom radios and saves were kept.", "你的模组、自定义电台和存档均已保留。", "Ваши моды, радиостанции и сохранения сохранены."));
  } catch {
    banner(tr("LARP update failed", "LARP 更新失败", "Ошибка обновления LARP"), tr("See the message on the right.", "请查看右侧的提示信息。", "Подробности в сообщении справа."), true);
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function installStockLarp() {
  if (busy) return;
  if (!S || !S.larp_update) {
    try { S = await call("check_larp_update"); render(); } catch { setTab("install"); return; }
  }
  await updateLarp();
}

async function install() {
  if (busy) return;
  setBusy(true);
  progress(true, tr("Starting", "正在开始", "Запуск"), 0, 0);
  try {
    S = await call("install_online");
    banner(tr("Mod support installed", "模组支持已安装", "Поддержка модов установлена"), tr("Pick your mods, then hit Play.", "选择你的模组，然后点击“启动游戏”。", "Выберите нужные моды и нажмите «Играть»."));
  } catch {
    banner(tr("Install failed", "安装失败", "Ошибка установки"), tr("Nothing was changed. See the message on the right.", "没有改动任何内容。请查看右侧的提示信息。", "Ничего не изменено. Подробности в сообщении справа."), true);
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function installZip() {
  if (busy) return;
  setBusy(true);
  try {
    let r = await call("install_file", { path: null, force: false });
    if (r.unknown) {
      setBusy(false);
      const ok = await confirmBox(tr("Unknown package", "未知的安装包", "Неизвестный пакет"),
        tr("This zip isn't the one the newest release lists, so it can't be checked. Only install it if you trust where it came from. Install anyway?", "这个 zip 不在最新发布版本列出的清单中，因此无法校验。只有在你信任它的来源时才安装。仍要安装吗？", "Этого zip-архива нет в списке последнего релиза, поэтому его нельзя проверить. Устанавливайте только если доверяете источнику. Всё равно установить?"),
        tr("Install anyway", "仍然安装", "Всё равно установить"));
      if (!ok) return;
      setBusy(true);
      r = await call("install_file", { path: r.path, force: true });
    }
    if (r.status) { S = r.status; banner(tr("Mod support installed", "模组支持已安装", "Поддержка модов установлена"), tr("Pick your mods, then hit Play.", "选择你的模组，然后点击“启动游戏”。", "Выберите нужные моды и нажмите «Играть».")); }
  } catch {
    banner(tr("Install failed", "安装失败", "Ошибка установки"), tr("See the message on the right.", "请查看右侧的提示信息。", "Подробности в сообщении справа."), true);
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function restore() {
  if (busy) return;
  const ok = await confirmBox(tr("Restore the original?", "要还原为原始文件吗？", "Восстановить оригинал?"),
    tr("This puts back the launcher files that were there before mod support was installed. Your mod choices stay saved in mods.ini.", "这会把启动器文件恢复成安装模组支持之前的样子。你在 mods.ini 中的模组选择仍会保留。", "Это вернёт файлы лаунчера в состояние до установки поддержки модов. Ваш выбор модов останется в mods.ini."),
    tr("Restore", "还原", "Восстановить"));
  if (!ok) return;
  setBusy(true);
  try {
    S = await call("restore");
    banner(tr("Original restored", "已还原为原始文件", "Оригинал восстановлен"), tr("Mod support is off. Install it again any time.", "模组支持已关闭。随时可以重新安装。", "Поддержка модов отключена. Вы можете установить её снова в любое время."));
  } catch { /* toast shown */ } finally { setBusy(false); }
}

async function play() {
  if (!S || $("btn-play").disabled) return;
  if (needsPesterPatch()) {
    const applyNow = await confirmBox(
      tr("Pester & Fappages UI Art Patch Not Applied", "Pester 与 Fappages 界面美术补丁尚未应用", "Патч графики Pester и Fappages не применён"),
      tr("VISF is enabled, but the Pester & Fappages UI Art Patch isn't applied yet (Pester will show stock placeholder cards and icons).\n\nClick Apply Now to patch in ~0.4 seconds before playing, or Launch Anyway.", "VISF 已启用，但 Pester 与 Fappages 界面美术补丁尚未应用（Pester 只会显示原版的占位卡片和图标）。\n\n点击“立即应用”可在约 0.4 秒内完成打补丁后再启动，或选择“仍然启动”。", "VISF включён, но патч графики Pester и Fappages ещё не применён (в Pester будут отображаться стандартные заглушки).\n\nНажмите «Применить сейчас», чтобы пропатчить за ~0,4 сек перед запуском, или «Запустить всё равно»."),
      tr("Apply Now", "立即应用", "Применить сейчас"),
      tr("Launch Anyway", "仍然启动", "Запустить всё равно")
    );
    if (applyNow) {
      const ok = await applyPesterPatch(true);
      if (!ok) return;
    }
  }
  try {
    const isVodkaGui = S.launcher && S.launcher.family === "VODKA" && S.start && S.start.toLowerCase() === "vodka-launcher.exe";
    S = await call("play");
    banner(
      tr("Starting", "正在启动", "Запуск"),
      isVodkaGui
        ? tr("VODKA Launcher opened — click Play inside VODKA Launcher with your BBC mods active.", "已打开 VODKA Launcher —— 请在 VODKA Launcher 中点击 Play 启动游戏（你的 BBC 模组会生效）。", "Открыт VODKA Launcher — нажмите Play внутри VODKA Launcher, чтобы запустить игру с модами BBC.")
        : tr("The game opens in its own window.", "游戏会在独立窗口中打开。", "Игра откроется в отдельном окне.")
    );
  } catch { /* toast shown */ }
  render();
}

async function updateManager() {
  if (busy) return;
  setBusy(true);
  progress(true, tr("Checking manager release", "正在检查管理器发布版本", "Проверка релиза менеджера"), 0, 0);
  try {
    await call("update_manager");
  } catch {
    banner(tr("Manager update failed", "管理器更新失败", "Ошибка обновления менеджера"), tr("See the message on the right.", "请查看右侧的提示信息。", "Подробности в сообщении справа."), true);
    progress(false);
    setBusy(false);
  }
}

async function autoUpdateModsIfReady() {
  if (busy || !S || !S.auto_update_mods || !S.root || !S.installed || S.up_to_date || S.running) return;
  if (S.catalog_source !== "online") return;
  if (S.launcher && !S.launcher.ok) return;
  setBusy(true);
  progress(true, tr(`Auto-updating mods to v${S.catalog.version}`, `正在自动更新模组到 v${S.catalog.version}`, `Автообновление модов до v${S.catalog.version}`), 0, 0);
  try {
    S = await call("install_online");
    banner(tr(`Mods auto-updated to v${S.catalog.version}`, `模组已自动更新到 v${S.catalog.version}`, `Моды обновлены до v${S.catalog.version}`), tr("Latest mods from fxceless/bbc-mods are ready.", "来自 fxceless/bbc-mods 的最新模组已就绪。", "Новейшие моды с fxceless/bbc-mods готовы к работе."));
  } catch {
    toast(tr("Auto-update failed — click Update Mods to retry.", "自动更新失败 —— 请点击“更新模组”重试。", "Автообновление не удалось — нажмите «Обновить моды», чтобы повторить."));
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function checkUpdates() {
  try {
    S = await call("refresh_catalog");
    if (S.installed && !S.up_to_date && S.auto_update_mods && !S.running && (!S.launcher || S.launcher.ok)) {
      await autoUpdateModsIfReady();
    } else if (S.installed && !S.up_to_date) {
      toast(tr(`v${S.catalog.version} is out — click Update Mods to install the latest DLLs.`, `v${S.catalog.version} 已发布 —— 请点击“更新模组”安装最新的 DLL。`, `Вышла v${S.catalog.version} — нажмите «Обновить моды», чтобы установить свежие DLL.`), true);
    } else {
      toast(tr("Mods are up to date.", "模组已是最新版本。", "Установлена последняя версия модов."), true);
    }
  } catch { /* toast shown */ }
  render();
}

$("btn-pick").onclick = pickFolder;
$("btn-update-larp").onclick = updateLarp;
$("btn-getlarp").onclick = () => call("open_larp_releases");
$("btn-getlarp2").onclick = () => call("open_larp_releases");
$("btn-getvodka").onclick = () => call("open_vodka_releases");
$("btn-install").onclick = install;
$("btn-zip").onclick = installZip;
$("btn-restore").onclick = restore;
$("btn-gomods").onclick = () => setTab("mods");
$("btn-play").onclick = play;
$("ui-language").onclick = () => {
  if (busy || !$("modal").hidden || capturingKeyAction || capturingPadAction) return;
  cycleUILanguage();
  if (S) render();
};
applyUILanguage();
$("win-min").onclick = () => appWindow.minimize();
$("win-close").onclick = () => appWindow.close();
document.querySelectorAll(".tabs button").forEach((b) => (b.onclick = () => setTab(b.dataset.tab)));
document.addEventListener("contextmenu", (e) => e.preventDefault());

// ------------------------------------------------------------------ the skyline

(function skyline() {
  const svg = $("skyline");
  let seed = 7;
  const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  let x = 0, d = "M0 300";
  while (x < 1600) {
    const w = 26 + rnd() * 60;
    const h = 40 + rnd() * (x > 520 && x < 900 ? 230 : 120);
    d += ` L${x.toFixed(0)} ${300 - h} L${(x + w).toFixed(0)} ${300 - h}`;
    if (rnd() > 0.82) d += ` L${(x + w / 2).toFixed(0)} ${300 - h - 30} L${(x + w / 2 + 2).toFixed(0)} ${300 - h}`;
    x += w;
  }
  d += " L1600 300 Z";
  const p = document.createElementNS("http://www.w3.org/2000/svg", "path");
  p.setAttribute("d", d);
  p.setAttribute("fill", "#1a0830");
  svg.append(p);
})();

// ------------------------------------------------------------------ start

(async () => {
  await refresh();
  if (S && !S.root) setTab("install");
  invoke("refresh_catalog").then(async (s) => {
    S = s;
    render();
    await autoUpdateModsIfReady();
  }).catch(() => {});
  setInterval(async () => {
    if (busy || !$("modal").hidden) return;
    try {
      const s = await invoke("get_status");
      const changed = !S
        || s.running !== S.running
        || s.installed !== S.installed
        || s.install_mode !== S.install_mode
        || s.legacy_compiled_exe !== S.legacy_compiled_exe
        || (s.larp_update && s.larp_update.latest) !== (S.larp_update && S.larp_update.latest)
        || (s.mandy_patch && s.mandy_patch.state) !== (S.mandy_patch && S.mandy_patch.state)
        || (s.mandy_patch && s.mandy_patch.backup) !== (S.mandy_patch && S.mandy_patch.backup)
        || (s.mandy_patch && s.mandy_patch.game_dir) !== (S.mandy_patch && S.mandy_patch.game_dir)
        || (s.pester_patch && s.pester_patch.state) !== (S.pester_patch && S.pester_patch.state)
        || (s.pester_patch && s.pester_patch.backup) !== (S.pester_patch && S.pester_patch.backup)
        || (s.pester_patch && s.pester_patch.game_dir) !== (S.pester_patch && S.pester_patch.game_dir)
        || JSON.stringify(s.switches) !== JSON.stringify(S.switches)
        || JSON.stringify(s.visf_keybinds) !== JSON.stringify(S.visf_keybinds);
      S = s;
      if (changed && !capturingKeyAction && !capturingPadAction) render(); else renderPlay();
    } catch { /* ignore */ }
  }, 3000);
})();
