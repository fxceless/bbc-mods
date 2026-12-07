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
  t.textContent = text;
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

function confirmBox(title, text, yes) {
  return new Promise((resolve) => {
    $("modal-title").textContent = title;
    $("modal-text").textContent = text;
    $("modal-yes").textContent = yes || "OK";
    $("modal").hidden = false;
    const done = (v) => { $("modal").hidden = true; $("modal-yes").onclick = $("modal-no").onclick = null; confirmBox.open = null; resolve(v); };
    $("modal-yes").onclick = () => done(true);
    $("modal-no").onclick = () => done(false);
    confirmBox.open = done;
  });
}

function modsWithSwitches() { return S ? S.catalog.mods : []; }

function switchOn(key) { return !!(S && S.switches[key]); }

function labelOf(key) {
  for (const m of modsWithSwitches()) for (const s of m.switches) if (s.key === key) return s.label;
  return key;
}

function modValue(m) {
  if (m.always_on) return S.installed ? { text: "Included", on: true } : { text: "Not installed", on: false };
  const n = m.switches.filter((s) => switchOn(s.key)).length;
  if (n === 0) return { text: "Off", on: false };
  if (n === m.switches.length) return { text: "On", on: true };
  return { text: `${n} of ${m.switches.length} on`, on: true };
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
  if (!S.root) { c.className = "chip bad"; c.append("launcher folder not picked"); return; }
  if (S.installed && S.up_to_date) { c.className = "chip ok"; c.append("Mod support ", el("b", null, "v" + S.installed)); return; }
  if (S.installed) { c.className = "chip warn"; c.append("Update ready ", el("b", null, "v" + S.catalog.version)); return; }
  c.className = "chip bad"; c.append("Mod support not installed");
}

function renderPlay() {
  const p = $("btn-play");
  p.classList.toggle("running", !!S.running);
  p.firstElementChild.textContent = S.running ? "Running" : "Play";
  p.disabled = !S.root || !S.start || S.running || busy;
}

function renderMods() {
  const notice = $("mods-notice");
  notice.replaceChildren();
  notice.hidden = true;
  const goInstall = (label) => { const b = el("button", null, label); b.onclick = () => setTab("install"); return b; };
  if (!S.root) {
    notice.append(el("span", null, "First, show the manager where your launcher is."), goInstall("Set up"));
    notice.hidden = false;
  } else if (!S.installed) {
    notice.append(el("span", null, "Mod support isn't installed yet, so these switches do nothing in game."), goInstall("Install"));
    notice.hidden = false;
  } else if (S.running) {
    notice.append(el("span", null, "The game is running. Change mods in the pause menu › Mod Settings, or close the game to change them here."));
    notice.hidden = false;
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
  hero.append(el("h1", null, m.name), el("div", "meta", `v${m.version}  ·  ${m.tag || "MOD"}`));
  d.append(hero, el("div", "desc", m.description));
  if (m.always_on) {
    d.append(el("div", "included", S.installed
      ? "Included with mod support. Press ESC in game: you'll find it below Settings."
      : "Comes with mod support: install it on the Install tab."));
    return;
  }
  d.append(el("div", "section-title", "Switches"));
  const box = el("div", "switches changer");
  m.switches.forEach((s, j) => {
    const needsOff = s.needs && !switchOn(s.needs);
    const locked = S.running || !S.root;
    const r = el("div", "row" + (needsOff ? " disabled" : ""));
    r.append(el("span", "name", s.label));
    if (needsOff) r.append(el("span", "needs", "Needs " + labelOf(s.needs)));
    const on = switchOn(s.key);
    r.append(el("span", "val" + (on ? " on" : ""), on ? "On" : "Off"));
    const toggle = async (want) => {
      if (needsOff || locked) {
        if (S.running) toast("Close the game first, or use the pause menu › Mod Settings.");
        else if (!S.root) toast("Pick your launcher folder first (Install tab).");
        else toast(`Turn on ${labelOf(s.needs)} first.`);
        return;
      }
      const to = want === undefined ? !on : want;
      if (to === on) return;
      S = await call("set_switch", { key: s.key, on: to });
      render();
    };
    r.onclick = () => { n.zone = 1; n.idx[1] = j; toggle(); };
    box.append(r);
    zones[1].push({ el: r, help: s.help, act: () => toggle(), left: () => toggle(false), right: () => toggle(true), disabled: needsOff });
  });
  d.append(box);
}

function renderInstall() {
  const n = nav.install;
  zones = [[], []];
  // Step 1
  $("root-path").textContent = S.root || "Not picked yet";
  $("step1").classList.toggle("done", !!S.root);
  $("btn-pick").textContent = S.root ? "Change" : "Browse";
  // Step 2
  const st = $("install-state");
  let btn = "Install";
  const blocked = S.launcher && !S.launcher.ok;
  if (!S.root) { st.textContent = "Pick your launcher folder first."; st.className = "state"; }
  else if (blocked && !S.installed) { st.textContent = S.launcher.message; st.className = "state bad"; }
  else if (S.installed && S.up_to_date) { st.textContent = `Installed: v${S.installed}. You're all set.`; st.className = "state ok"; btn = "Reinstall"; }
  else if (S.installed) { st.textContent = `v${S.installed} installed. v${S.catalog.version} is out.`; st.className = "state warn"; btn = "Update"; }
  else if (S.backup) { st.textContent = "Not installed: the launcher exe in place is not one of ours (changed by another install?)."; st.className = "state warn"; }
  else { st.textContent = "Not installed."; st.className = "state"; }
  $("step2").classList.toggle("done", !!S.installed);
  $("btn-install").textContent = btn;
  $("btn-install").disabled = !S.root || busy || S.running || blocked;
  $("btn-zip").disabled = !S.root || busy || S.running || blocked;
  const found = S.launcher && S.launcher.ok ? S.launcher.message + " " : "";
  $("btn-getcnf").hidden = !blocked;
  $("install-hint").textContent = `${found}Made for ${S.catalog.base}. Before anything changes, your original files are copied to the bbc-backup folder, so you can put them back any time.`;
  // Step 3/4
  $("step3").classList.toggle("done", !!S.installed && Object.values(S.switches).some(Boolean));
  $("btn-restore").disabled = !S.backup || busy || S.running;

  const steps = [
    { el: $("step1"), btn: $("btn-pick"), help: "Show the manager the launcher folder you play from." },
    { el: $("step2"), btn: $("btn-install"), help: blockedHelp() || "Puts your launcher (same version) with every mod inside (all switched off) in place of your launcher, with its own shader files. Your files are backed up first. About 1 minute." },
    { el: $("step3"), btn: $("btn-gomods"), help: "Pick which mods are on." },
    { el: $("step4"), btn: $("btn-restore"), help: "Puts your original launcher files back." },
  ];
  steps.forEach((s, i) => {
    s.el.onmouseenter = () => { n.idx[0] = i; applyFocus(); };
    zones[0].push({ el: s.el, help: s.help, act: () => s.btn.click(), disabled: s.btn.disabled });
  });
}

function blockedHelp() {
  return S.launcher && !S.launcher.ok ? S.launcher.message : "";
}

const SETTINGS_ROWS = [
  { name: "Start the game with", help: "Which of your start files the Play button uses." },
  { name: "launcher folder", help: "The launcher folder you play from (LARP or BBC-CNF). Mod choices are saved in mods.ini there." },
  { name: "Updates", help: "Where the mod list comes from, and checking for a newer release." },
  { name: "About", help: "What this program does and doesn't do." },
];

function renderSettings() {
  const n = nav.settings;
  zones = [[], []];
  const list = $("settings-list");
  list.replaceChildren();
  SETTINGS_ROWS.forEach((row, i) => {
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
  hero.append(el("h1", null, SETTINGS_ROWS[n.idx[0]].name));
  d.append(hero);
  const addButton = (box, label, fn, help, disabled) => {
    const b = el("button", "btn", label);
    b.disabled = !!disabled;
    b.onclick = fn;
    box.append(b);
    zones[1].push({ el: b, act: fn, help, disabled });
  };

  if (n.idx[0] === 0) {
    if (!S.root) { d.append(el("div", "desc", "Pick your launcher folder first (Install tab).")); return; }
    if (!S.scripts.length) { d.append(el("div", "desc", "No start files (.cmd) were found in your launcher folder.")); return; }
    d.append(el("div", "section-title", "Start files found"));
    const box = el("div", "switches");
    S.scripts.forEach((name) => {
      const r = el("div", "row");
      r.append(el("span", "name", name));
      const used = name === S.start;
      r.append(el("span", "val" + (used ? " on" : ""), used ? "In use" : ""));
      const pick = async () => { S = await call("set_start", { name }); render(); };
      r.onclick = pick;
      box.append(r);
      zones[1].push({ el: r, act: pick, help: `Play runs ${name}.` });
    });
    d.append(box);
  } else if (n.idx[0] === 1) {
    const kv = el("div", "kv"); kv.append(el("b", null, "Folder"), el("code", null, S.root || "Not picked yet"));
    const kv2 = el("div", "kv"); kv2.append(el("b", null, "Mod choices file"), el("code", null, S.ini || "-"));
    const kv3 = el("div", "kv"); kv3.append(el("b", null, "Launcher program"), el("code", null, S.exe_name || "-"));
    d.append(kv, kv3, kv2);
    const box = el("div", "actions-row");
    addButton(box, "Open folder", () => call("open_folder"), "Opens the launcher folder in Explorer.", !S.root);
    addButton(box, S.root ? "Change" : "Browse", pickFolder, "Pick a different launcher folder.");
    d.append(box);
  } else if (n.idx[0] === 2) {
    const kv = el("div", "kv"); kv.append(el("b", null, "Mod list"), el("span", null, S.catalog_source === "online" ? "Online: newest release" : "Built in (not checked online yet)"));
    const kv2 = el("div", "kv"); kv2.append(el("b", null, "Newest version"), el("span", null, "v" + S.catalog.version + (S.catalog.package ? "" : " (no download yet)")));
    const kv3 = el("div", "kv"); kv3.append(el("b", null, "Installed"), el("span", null, S.installed ? "v" + S.installed : "No"));
    d.append(kv, kv2, kv3);
    const box = el("div", "actions-row");
    addButton(box, "Check for updates", checkUpdates, "Asks GitHub for the newest release.");
    addButton(box, "Release page", () => call("open_releases"), "Opens the release page in your browser.");
    d.append(box);
  } else {
    d.append(el("div", "desc",
      "BBC Mod Manager puts the mods' launcher build in place, keeps a backup of what it replaces, and switches mods on and off. " +
      "Downloads come only from the mods' own GitHub release page, and every download is checked (sha256) before anything is changed. " +
      "It needs no administrator rights, changes nothing outside your launcher folder, and runs nothing in the background."));
    d.append(el("div", "desc", "Free software under the GPL-3.0 licence. Fonts: Anton and Barlow Condensed (SIL Open Font License)."));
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
  hint(["↑", "↓"], "Move");
  if (tab === "mods" && n.zone === 1) { hint(["←", "→"], "Change"); hint(["Esc"], "Back"); }
  else if (tab !== "install" && n.zone === 1) { hint(["Enter"], "Select"); hint(["Esc"], "Back"); }
  else hint(["Enter"], "Select");
  hint(["Q", "E"], "Tabs");
  hint(["P"], "Play");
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

document.addEventListener("keydown", (e) => {
  const map = {
    ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
    Enter: "enter", " ": "enter", Escape: "back", Backspace: "back",
    q: "prevtab", Q: "prevtab", e: "nexttab", E: "nexttab", p: "play", P: "play",
  };
  const k = map[e.key];
  if (k) { e.preventDefault(); key(k); }
});

// Controller: D-pad, A / B, LB / RB, Start.
const padPrev = {};
function pollPad() {
  const pads = navigator.getGamepads ? navigator.getGamepads() : [];
  for (const p of pads) {
    if (!p) continue;
    const map = { 12: "up", 13: "down", 14: "left", 15: "right", 0: "enter", 1: "back", 4: "prevtab", 5: "nexttab", 9: "play" };
    for (const [b, k] of Object.entries(map)) {
      const down = p.buttons[b] && p.buttons[b].pressed;
      const id = p.index + ":" + b;
      if (down && !padPrev[id]) key(k);
      padPrev[id] = down;
    }
    const ay = p.axes[1] || 0, ax = p.axes[0] || 0;
    const stick = ay < -0.6 ? "up" : ay > 0.6 ? "down" : ax < -0.6 ? "left" : ax > 0.6 ? "right" : null;
    const sid = p.index + ":stick";
    if (stick && padPrev[sid] !== stick) key(stick);
    padPrev[sid] = stick;
  }
  requestAnimationFrame(pollPad);
}
requestAnimationFrame(pollPad);

// ------------------------------------------------------------------ actions

function setBusy(b) {
  busy = b;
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
  $("progress-text").textContent = total && stage === "Downloading"
    ? `${stage}  ${mb(done)} / ${mb(total)} MB` : total ? `${stage}  ${pct}%` : stage + "…";
}

listen("progress", (e) => progress(true, e.payload.stage, e.payload.done, e.payload.total));

async function pickFolder() {
  try { S = await call("pick_folder"); } catch { return; }
  render();
  if (S.root) toast("launcher folder set.", true);
}

async function install() {
  if (busy) return;
  setBusy(true);
  progress(true, "Starting", 0, 0);
  try {
    S = await call("install_online");
    banner("Mod support installed", "Pick your mods, then hit Play.");
  } catch {
    banner("Install failed", "Nothing was changed. See the message on the right.", true);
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
      const ok = await confirmBox("Unknown package",
        "This zip isn't the one the newest release lists, so it can't be checked. Only install it if you trust where it came from. Install anyway?",
        "Install anyway");
      if (!ok) return;
      setBusy(true);
      r = await call("install_file", { path: r.path, force: true });
    }
    if (r.status) { S = r.status; banner("Mod support installed", "Pick your mods, then hit Play."); }
  } catch {
    banner("Install failed", "See the message on the right.", true);
  } finally {
    progress(false);
    setBusy(false);
  }
}

async function restore() {
  if (busy) return;
  const ok = await confirmBox("Restore the original?",
    "This puts back the launcher files that were there before mod support was installed. Your mod choices stay saved in mods.ini.",
    "Restore");
  if (!ok) return;
  setBusy(true);
  try {
    S = await call("restore");
    banner("Original restored", "Mod support is off. Install it again any time.");
  } catch { /* toast shown */ } finally { setBusy(false); }
}

async function play() {
  if (!S || $("btn-play").disabled) return;
  try {
    S = await call("play");
    banner("Starting", "The game opens in its own window.");
  } catch { /* toast shown */ }
  render();
}

async function checkUpdates() {
  try {
    S = await call("refresh_catalog");
    toast(S.installed && !S.up_to_date ? `v${S.catalog.version} is out: update it on the Install tab.` : "Mod list is up to date.", true);
  } catch { /* toast shown */ }
  render();
}

$("btn-pick").onclick = pickFolder;
$("btn-getcnf").onclick = () => call("open_cnf");
$("btn-getcnf2").onclick = () => call("open_cnf");
$("btn-install").onclick = install;
$("btn-zip").onclick = installZip;
$("btn-restore").onclick = restore;
$("btn-gomods").onclick = () => setTab("mods");
$("btn-play").onclick = play;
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
  invoke("refresh_catalog").then((s) => { S = s; render(); }).catch(() => {});
  setInterval(async () => {
    if (busy || !$("modal").hidden) return;
    try {
      const s = await invoke("get_status");
      const changed = !S || s.running !== S.running || s.installed !== S.installed;
      S = s;
      if (changed) render(); else renderPlay();
    } catch { /* ignore */ }
  }, 3000);
})();
