"use strict";

// Translate presentation fields only. Keep the catalog used by the installer intact.
const UI_LANGS = ["en", "ru", "zh"];
let uiLang = "en";
try {
  const saved = localStorage.getItem("bbc.ui.language");
  if (saved && UI_LANGS.includes(saved)) {
    uiLang = saved;
  } else {
    const nav = (navigator.language || "").toLowerCase();
    if (nav.startsWith("ru")) uiLang = "ru";
    else if (nav.startsWith("zh")) uiLang = "zh";
  }
} catch { /* session only */ }

function tr(en, zh, ru) {
  if (uiLang === "ru") return ru;
  if (uiLang === "zh") return zh;
  return en;
}

function cycleUILanguage() {
  uiLang = UI_LANGS[(UI_LANGS.indexOf(uiLang) + 1) % UI_LANGS.length];
  try { localStorage.setItem("bbc.ui.language", uiLang); } catch { /* session only */ }
  applyUILanguage();
}

const staticUI = {
  zh: new Map(Object.entries({
    "MOD MANAGER": "MOD MANAGER",
    "Mods": "模组",
    "Install": "安装",
    "Settings": "设置",
    "Your launcher folder": "你的启动器文件夹",
    "Not picked yet": "尚未选择",
    "Pick either a ": "选择 ",
    " (": "（",
    ") or ": "）或 ",
    ") folder. No launcher yet? ": "）文件夹。还没有启动器？",
    "Get LARP": "获取 LARP",
    "Get VODKA": "获取 VODKA",
    "Update LARP": "更新 LARP",
    "Browse": "浏览",
    "Mod support": "模组支持",
    "Manual install (.zip)": "手动安装（.zip）",
    "Pick your mods": "选择你的模组",
    "Switch mods on and off here, or in game: pause menu › ": "在此处或游戏内开关模组：暂停菜单 › ",
    "Mod Settings": "模组设置",
    ".": "。",
    "Go to mods": "前往模组",
    "Remove mod support": "移除模组支持",
    "Removes installed mod DLLs (or restores backed-up launcher files). Your mod choices in mods.ini and custom-radios stay untouched.": "移除已安装的模组 DLL（或还原备份的启动器文件）。你在 mods.ini 中的模组选择和 custom-radios 保持不受影响。",
    "Restore": "还原",
    "Play": "启动游戏",
    "Cancel": "取消",
    "OK": "确定"
  })),
  ru: new Map(Object.entries({
    "MOD MANAGER": "МЕНЕДЖЕР МОДОВ",
    "Mods": "Моды",
    "Install": "Установка",
    "Settings": "Настройки",
    "Your launcher folder": "Папка вашего лаунчера",
    "Not picked yet": "Ещё не выбрана",
    "Pick either a ": "Выберите папку ",
    " (": " (",
    ") or ": ") или ",
    ") folder. No launcher yet? ": "). Ещё нет лаунчера? ",
    "Get LARP": "Скачать LARP",
    "Get VODKA": "Скачать VODKA",
    "Update LARP": "Обновить LARP",
    "Browse": "Обзор",
    "Mod support": "Поддержка модов",
    "Manual install (.zip)": "Ручная установка (.zip)",
    "Pick your mods": "Выберите моды",
    "Switch mods on and off here, or in game: pause menu › ": "Включайте и отключайте моды здесь или в игре: меню паузы › ",
    "Mod Settings": "Настройки модов",
    ".": ".",
    "Go to mods": "К модам",
    "Remove mod support": "Удалить поддержку модов",
    "Removes installed mod DLLs (or restores backed-up launcher files). Your mod choices in mods.ini and custom-radios stay untouched.": "Удаляет установленные DLL-файлы модов (или восстанавливает резервные копии файлов лаунчера). Ваши настройки в mods.ini и папка custom-radios останутся нетронутыми.",
    "Restore": "Восстановить",
    "Play": "Играть",
    "Cancel": "Отмена",
    "OK": "ОК"
  }))
};

const translatedNodes = [];
const nodes = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
while (nodes.nextNode()) {
  const node = nodes.currentNode;
  if (staticUI.ru.has(node.nodeValue) || staticUI.zh.has(node.nodeValue)) {
    translatedNodes.push([node, node.nodeValue]);
  }
}

function applyUILanguage() {
  document.documentElement.lang = uiLang === "ru" ? "ru" : uiLang === "zh" ? "zh-CN" : "en";
  document.title = uiLang === "ru" ? "BBC Менеджер модов" : "BBC Mod Manager";
  const table = staticUI[uiLang];
  for (const [node, original] of translatedNodes) {
    if (node.isConnected) {
      node.nodeValue = table && table.has(original) ? table.get(original) : original;
    }
  }
  const button = document.getElementById("ui-language");
  button.textContent = uiLang === "ru" ? "Русский" : uiLang === "zh" ? "简体中文" : "English";
  button.title = tr("Switch manager language", "切换管理器语言", "Переключить язык менеджера");
  document.getElementById("win-min").title = tr("Minimize", "最小化", "Свернуть");
  document.getElementById("win-close").title = tr("Close", "关闭", "Закрыть");
}

const modText = {
  zh: {
    "bbcvi-hook": { name: "BBCVIHook", description: "脚本类模组可正常运行。动画类模组可能因冲突而无法运行。" },
    "mod-settings": {
      "name": "模组设置",
      "tag": "菜单",
      "description": "在暂停菜单（ESC）中新增一个「模组设置」入口，就在「设置」下方。下面每个模组都会在那里拥有自己的标签页，因此你可以在游玩过程中随时开关模组，无需重启。你在这里或游戏内所做的任何选择都会保存到 mods.ini。"
    },
    "custom-radio": {
      "name": "自定义电台 & 免费 Spotify",
      "tag": "音频",
      "description": "把原生的 Spotify、YouTube 和本地音乐电台直接加入游戏的电台轮盘；在 Jason 的智能手机上新增原生「电台」应用（全屏播放器，带专辑封面、进度条，以及原生的 A / 十字键 / R3 / B 提示，兼容 VISF 的 Pester 与 Fappages）；还会在世界中生成实体收音机（25 米内的房屋 / 健身房收音机，支持距离衰减与原生 Y 键音量）。特色功能：专用自定义图标方块、原厂风格电台名、步行时的耳机模式（可用手机应用或 RB + 十字键下切换）、曲目切换与音量的原生帮助文本通知（步行与车内可分别开关）、跟随游戏语言设置的 12 种游戏内语言、带边框的实时 Spotify 专辑封面、车载收音机开关检测、与原版匹配的车内音量，以及通话和过场动画期间自动压低音量。电台轮盘：LT/RT 切歌、R3 音量、X 暂停 —— 也可随时用 RB + 十字键 右/左/下/R3。"
    },
    "undress-wardrobe": {
      "name": "脱衣、角色替换 & 衣柜",
      "tag": "衣柜",
      "description": "在装备轮盘中新增服装标签页，可用 RB 或 Q 切换。使用 A、叉键、回车或方向键下切换衣物和配饰。通过模组设置在 Lucia、Mandy 和 Vicki 之间切换，保留各自的身体细节。支持 Mandy 纹理补丁、自动备份与还原，以及安全屋衣柜中的 33 套服装和单品。"
    },
    "car-wardrobe": {
      "name": "后备箱衣柜",
      "tag": "衣柜",
      "description": "站在你的个人载具或你最后驾驶的车辆后方，会出现原生的 3D 悬浮「衣柜」按键提示（键鼠、Xbox 和 DualSense 手柄均可用）。按下后会在车尾立即打开游戏真正的安全屋衣柜 —— 借助后台目录预热可以瞬间打开、零等待，支持完整存档持久化、镜头、颜色样本、VI CBBE 身材工作室 + 裸体衣柜，以及 Jason 与 Lucia 均可使用的 Mandy 与 Vicki 标签页。"
    },
    "lucia-emotes": {
      "name": "Lucia 表情",
      "tag": "表情",
      "description": "为 Lucia 及女性角色替换（Mandy、Vicki 等 —— 在 Jason 身上会自动隐藏）在装备轮盘径向菜单中直接新增原生的第 4 个「表情」（EMOTES）标签页（武器 | 物品 | 表情 | 服装，用 RB / Q 切换）。包含 71 个原生 anim.rpf 电臀舞、诱惑舞、脱衣挑逗、地面 / 沙发、调情 / 模特动画片段，12 个初始自定义单人 .panim 姿势（并支持直接放入 mods/lucia_emotes/poses/），8 个自定义 128x128 轮盘图标，5 种原生 FaceEngine 面部情绪，以及右下角原生 CUiPrompt 操作提示（Y/E 下一变体、X/R 面部情绪、B/V 停止）。"
    },
    "classic-mode": {
      "name": "经典模式",
      "tag": "玩法",
      "description": "以老派方式游玩。任何地方枪械都能用；可以用原版 the Xbox title 的破窗 / 小游戏机制偷走任何车辆（包括街区车辆和上锁车辆），并伴随完整的警方警报；没有角色受剧情保护；你的选择不会损失声望；还可以在 暂停菜单 > 模组设置 > 经典模式 中把 Lucia / 整体声望与关系实时重置回正向 / 满值。"
    },
    "first-person": {
      "name": "第一人称",
      "tag": "镜头",
      "description": "第一人称镜头，步行与车内均可用，作为游戏自带镜头选择器的第 4 个视角。按住 十字键下 + X（键盘：按住 Z 或下方向键 + 空格）切换镜头，或按 F4。在瞄准、射击以及上下车时都会保持第一人称。"
    },
    "chainsaw": {
      "name": "电锯武器（开发中）",
      "tag": "开发中",
      "description": "开发中（WIP）—— 在游戏的武器轮盘中新增一把原生可玩的汽油电锯（近战扇区，与你的猎刀共存，带自定义 256×256 图标和「电锯」标签）。特性包括：真实的 Vice City 二冲程拉绳启动、怠速与轰油门音效；带拉绳启动曲柄的双手程序化手臂 IK；原地挥砍连招；向前突刺（按住 R2 / RT / 鼠标左键）；大范围水平横扫（按住 L2+R2 / LT+RT / 鼠标右键+左键）；下蹲姿态支持；完整的 PlayStation DualSense 支持（模拟 R2/L2、自适应扳机，以及 48 kHz USB 高清触觉反馈）；还有游戏内原生的血腥 / 断肢、动脉喷血、车辆火花和手柄震动。可随时在 暂停菜单 > 模组设置 > 电锯 中配置栏位、扇区、音量、DualSense 高清触觉、自适应扳机或「立即装备」。WIP 说明：一只手臂的轻微穿模仍在后续更新中打磨。"
    },
    "salon-plus": {
      "name": "沙龙增强 —— 保留发型与妆容 + 每个沙龙提供全部造型",
      "tag": "衣柜",
      "description": "独立通用插件（mods/salon_plus.dll）：在睡觉、洗澡、梳洗或使用「穿好衣服」后，保留你在沙龙和身材工作室设置的发型、发色、胡须和妆容；并在每个沙龙、美发店和理发店解锁全地图提供的所有发型、发色、妆容和胡须造型。"
    },
    "vi-body": {
      "name": "VI CBBE —— 身材工作室、OBody NPC 切换器与裸体衣柜",
      "tag": "身材",
      "description": "关闭 Jason 身材预设即可保留游戏中的肌肉水平，同时让 Lucia 使用自定义预设。身材工作室将控制项分为九类，包括角色替换。可以实时预览兼容的脸型、发型与身材组合。还包括独立的面部与身材预设、妆容、穿孔与牙饰、纹身、身体细节、VI OBody、造型与配饰保存、初始预设和 VI-Body-Preset-Installer.exe。可在下方使用 Mandy 纹理补丁。独立项目位于 github.com/fxceless/VICBBE。"
    },
    "intimacy": {
      "name": "VISF —— VI 亲密框架（开发中）",
      "tag": "开发中",
      "description": "开发中的 VISF 双人动画与互动框架，支持 Jason 和 Lucia，也支持替换后的 Mandy 和 Vicki。第一人称与特写视角均可环顾和缩放，切换姿势时保留速度设置。包含搭讪对话、手机联系人、上门服务、俱乐部工作、公寓表演、触觉反馈和自定义按键。自由移动场景默认关闭。也可单独关闭 Jason 和 Lucia 之间的互动提示。与其他模组同时启用时可能发生冲突。独立项目位于 github.com/fxceless/VISF。"
    }
  },
  ru: {
    "bbcvi-hook": { name: "BBCVIHook", description: "Скриптовые моды работают без проблем. Моды с анимациями могут не работать из-за конфликтов." },
    "mod-settings": {
      "name": "Настройки модов",
      "tag": "МЕНЮ",
      "description": "Добавляет пункт «Настройки модов» в меню паузы (ESC) прямо под «Настройками». У каждого мода ниже появляется собственная вкладка, поэтому вы можете включать и отключать моды прямо во время игры без перезапуска. Все изменения здесь и в игре сохраняются в mods.ini."
    },
    "custom-radio": {
      "name": "Своё радио и бесплатный Spotify",
      "tag": "АУДИО",
      "description": "Добавляет нативные станции Spotify, YouTube и локальной музыки прямо в колесо радио, нативное приложение «Радио» на смартфон Джейсона (полноэкранный плеер с обложками, полосой прогресса и нативными подсказками A / крестовина / R3 / B, совместимое с Pester и Fappages из VISF), а также физические радиоприёмники в мире (в домах и спортзалах в радиусе 25 м с затуханием по расстоянию и нативной громкостью на Y). Возможности: собственные иконки, нативные названия станций, режим наушников пешком (включается через телефон или RB + крестовина вниз), нативные уведомления о смене трека и громкости (настраиваются отдельно пешком и в авто), 12 языков под язык игры, живые обложки Spotify, определение радио в авто, сбалансированная громкость и автоприглушение во время звонков и кат-сцен. Колесо радио: LT/RT — переключить трек, R3 — громкость, X — пауза (или в любой момент через RB + крестовина Вправо/Влево/Вниз/R3)."
    },
    "undress-wardrobe": {
      "name": "Раздевание, смена персонажа и гардероб",
      "tag": "ГАРДЕРОБ",
      "description": "Добавляет отдельную вкладку «ОДЕЖДА» в колесо снаряжения (переключение через RB или Q; снятие/надевание элементов одежды и аксессуаров через A, Крест, Enter или Стрелку вниз). Позволяет играть за Люсию, Мэнди или Вики через Меню паузы > Настройки модов > Undress с сохранением уникальных особенностей тела каждого персонажа. Включает патч текстур кожи и ареол Мэнди в 1 клик (с автобэкапом и восстановлением), а также вкладку «Mandy and Vicki» с 33 нарядами и элементами одежды в гардеробе убежища."
    },
    "car-wardrobe": {
      "name": "Гардероб в багажнике",
      "tag": "ГАРДЕРОБ",
      "description": "Встаньте позади своего личного или последнего управляемого автомобиля, чтобы появилась нативная 3D-подсказка «Гардероб» (работает на клавиатуре/мыши, Xbox и DualSense). Нажатие мгновенно открывает настоящий гардероб убежища прямо у багажника — с фоновой предзагрузкой каталога без задержек, полным сохранением, камерой, палитрой цветов, поддержкой VI CBBE Body Studio + «Голого гардероба» и вкладки Mandy & Vicki для Джейсона и Люсии."
    },
    "lucia-emotes": {
      "name": "Эмоции Люсии",
      "tag": "ЭМОЦИИ",
      "description": "Добавляет нативную 4-ю вкладку «ЭМОЦИИ» (EMOTES) прямо в радиальное колесо снаряжения (ОРУЖИЕ | ПРЕДМЕТЫ | ЭМОЦИИ | ОДЕЖДА через RB / Q) для Люсии и женских скинов (Мэнди, Вики и др. — автоматически скрывается у Джейсона). Включает 71 нативную анимацию из anim.rpf (тверк, соблазнительные танцы, стриптиз, позы на полу/диване, флирт и модельные позы), 12 стартовых кастомных соло-поз .panim (с поддержкой добавления своих в mods/lucia_emotes/poses/), 8 иконок 128×128, 5 нативных мимик FaceEngine и нативные подсказки управления в правом нижнем углу (Y/E — вариант, X/R — мимика, B/V — стоп)."
    },
    "classic-mode": {
      "name": "Классический режим",
      "tag": "ГЕЙМПЛЕЙ",
      "description": "Играйте по-старинке. Оружие работает везде; можно угонять любые машины (включая соседские и запертые) через оригинальную механику взлома/мини-игры с полноценной реакцией полиции; сюжетные персонажи больше не защищены; ваши поступки не снижают репутацию; а в Меню паузы > Настройки модов > Классический режим можно на лету сбросить репутацию и отношения с Люсией на максимум."
    },
    "first-person": {
      "name": "От первого лица",
      "tag": "КАМЕРА",
      "description": "Камера от первого лица пешком и в транспорте — добавляется как 4-й ракурс в стандартный переключатель камеры игры. Зажмите Крестовина вниз + X (клавиатура: Z или Стрелка вниз + Пробел) либо нажмите F4. Вид от первого лица сохраняется при прицеливании, стрельбе и посадке/выходе из авто."
    },
    "chainsaw": {
      "name": "Бензопила (в разработке)",
      "tag": "WIP",
      "description": "В РАЗРАБОТКЕ (WIP) — добавляет нативную играбельную бензопилу в колесо оружия (сектор ближнего боя рядом с охотничьим ножом, со своей иконкой 256×256 и подписью «Chainsaw»). Включает аутентичный двухтактный звук запуска, холостого хода и перегазовки из Vice City, процедурную IK-анимацию обеих рук с запуском стартера, комбо-удары на месте, выпад вперёд (удерживать R2 / RT / ЛКМ), широкий горизонтальный взмах (удерживать L2+R2 / LT+RT / ПКМ+ЛКМ), поддержку приседа, полную поддержку PlayStation DualSense (аналоговые R2/L2, адаптивные триггеры и HD-вибрация 48 кГц по USB), а также нативные эффекты крови, расчленения, искр от авто и вибрации геймпада. Настройки доступны в Меню паузы > Настройки модов > Chainsaw. Примечание WIP: лёгкое замятие одной руки ещё дорабатывается."
    },
    "salon-plus": {
      "name": "Salon Plus — сохранение причёсок и макияжа + все стили в каждом салоне",
      "tag": "ГАРДЕРОБ",
      "description": "Отдельный универсальный плагин (mods/salon_plus.dll): сохраняет причёски, цвет волос, бороду и макияж из салона и Body Studio после сна, душа, умывания или команды «Одеться», а также открывает все причёски, цвета, макияж и стили бороды со всей карты в каждом салоне и барбершопе."
    },
    "vi-body": {
      "name": "VI CBBE — Body Studio, OBody для NPC и «Голый гардероб»",
      "tag": "ТЕЛО",
      "description": "Отключите пресеты тела Джейсона, чтобы сохранить его игровой уровень мускулатуры, пока Люсия использует свой пресет. Body Studio делит настройки на девять категорий, включая смену персонажа, и позволяет в реальном времени комбинировать лица, причёски и тело с предпросмотром. Включает раздельные пресеты лица и тела, макияж, пирсинг и грилзы, татуировки, детали тела, VI OBody, сохранение укладки и аксессуаров, стартовые пресеты и VI-Body-Preset-Installer.exe. Патч текстур Мэнди доступен ниже. Отдельный проект: github.com/fxceless/VICBBE."
    },
    "intimacy": {
      "name": "VISF — VI Sex Framework (в разработке)",
      "tag": "WIP",
      "description": "В РАЗРАБОТКЕ (WIP) — нативный фреймворк парных анимаций и близости для обоих играбельных протагонистов (Джейсона и Люсии, включая взаимные сцены и заменённых Мэнди и Вики; отдельный репозиторий: github.com/fxceless/VISF). Включает обзор и зум в POV и крупном плане, сохранение скорости при смене поз, диалоги флирта, телефонные контакты (Strangers), эскорт, работу в стрип-клубе, шоу в апартаментах, тактильную отдачу и настраиваемое управление. Свободное перемещение сцен по умолчанию выключено. Также можно отключить подсказки взаимодействия между Джейсоном и Люсией. ВНИМАНИЕ: одновременная работа с другими модами может вызывать ошибки или конфликты. Ниже доступны 1-клик патчи для Pester/Fappages и ареол Мэнди."
    }
  }
};

const switchText = {
  zh: {
    "custom_radio.on": {
      "label": "自定义电台 & 免费 Spotify",
      "help": "把你的 Spotify、YouTube 和本地音乐电台加入游戏内电台轮盘。点击下方的「编辑电台」来管理你的播放列表。"
    },
    "undress.on": {
      "label": "脱衣轮盘（服装标签页）",
      "help": "为装备轮盘新增「服装」标签页（LB / Tab，用 RB / Q 循环；长按与松开两种装备轮盘模式均可用），可用 A / Cross / Enter 实时脱下或穿回单件衣物。"
    },
    "wardrobe.mv_tab": {
      "label": "Mandy 与 Vicki 衣柜分页",
      "help": "在 Lucia、Mandy 和 Vicki 的安全屋衣柜中添加含 33 套服装和单品的混搭分页。再次选择已穿戴的服装或单品即可脱下。"
    },
    "car_wardrobe.enabled": {
      "label": "后备箱衣柜",
      "help": "在你的个人载具或最后驾驶的车辆后方显示原生 3D「衣柜」提示，用于打开游戏的安全屋衣柜。"
    },
    "lucia_emotes.enabled": {
      "label": "启用 Lucia 表情标签页",
      "help": "为 Lucia 及女性角色替换在装备轮盘中新增原生「表情」标签页（武器 | 物品 | 表情 | 服装，用 Q / RB 切换）。"
    },
    "lucia_emotes.expressions": {
      "label": "启用面部表情",
      "help": "做表情时叠加原生的诱惑 FaceEngine 表情（娇笑、咬唇、嘟嘴、媚眼）。"
    },
    "lucia_emotes.move_to_cancel": {
      "label": "移动即取消表情",
      "help": "当你按 WASD 或推动左摇杆时，自动从任何进行中的表情或姿势中平滑退出。"
    },
    "lucia_emotes.panim_jiggle": {
      "label": "自定义 .panim 胸部与臀部晃动",
      "help": "在自定义 .panim 单人姿势期间启用实时的弹簧阻尼胸部与臀部物理。"
    },
    "classic_mode.free_combat": {
      "label": "自由战斗",
      "help": "任何地方枪械都能用：禁武器区域、平静区和受保护目标都不再阻止你。"
    },
    "classic_mode.steal_any_car": {
      "label": "偷取任意车辆",
      "help": "使用原版 the Xbox title 的破窗 / 小游戏机制偷走任何载具，包括街区车辆和上锁车辆（启用自由战斗时同样生效）。"
    },
    "classic_mode.kill_essential": {
      "label": "杀死关键角色",
      "help": "配合自由战斗：另一名主角、同伴和剧情角色也会受伤并可能死亡。"
    },
    "classic_mode.kill_allies": {
      "label": "杀死任务盟友",
      "help": "配合自由战斗：任务中站在你一边的盟友也会成为可攻击目标。"
    },
    "classic_mode.free_karma": {
      "label": "自由因果",
      "help": "你的行为不会带来任何负面的声望或关系变化。"
    },
    "classic_mode.reset_karma_positive": {
      "label": "重置因果与关系为正向满值",
      "help": "在载入存档时把 Jason 与 Lucia 的关系拉满（100/100），并把所有声望 / 性情数值重置为正向满值（也可在 暂停菜单 > 模组设置 > 经典模式 中实时切换）。"
    },
    "first_person.enabled": {
      "label": "第一人称视角",
      "help": "把第一人称作为第 4 个镜头视角加入，步行与车内均可：按住 十字键下 + X 切换镜头，或按 F4。"
    },
    "chainsaw.on": {
      "label": "电锯武器",
      "help": "在原生武器轮盘中启用可玩的汽油电锯（按住 R2 / RT / 鼠标左键轰油门并切割；L2+R2 / LT+RT / 鼠标右键+左键 大范围水平横扫）。"
    },
    "chainsaw.auto_grant": {
      "label": "自动加入武器轮盘",
      "help": "进入自由探索时自动把电锯加入武器轮盘的近战扇区。"
    },
    "chainsaw.vfx": {
      "label": "血液与火花特效",
      "help": "触发游戏内原生的喷血、伤口贴花、车辆金属火花和二冲程排烟。"
    },
    "chainsaw.rumble": {
      "label": "手柄震动",
      "help": "轰油门和锯开目标时触发原生手柄震动。"
    },
    "chainsaw.ds_triggers": {
      "label": "DualSense 自适应扳机",
      "help": "在 PlayStation DualSense 手柄上驱动 L2/R2 自适应扳机阻力以及油门 / 切割震动。"
    },
    "salon_plus.retain": {
      "label": "保留沙龙发型与妆容",
      "help": "在睡觉、洗澡、梳洗或换装后自动保留并重新应用你的发型、发色、胡须和妆容。"
    },
    "salon_plus.all_salons": {
      "label": "每个沙龙提供全部造型",
      "help": "在每个沙龙、美发店和理发店解锁全部同性别发型、发色、妆容和胡须造型。"
    },
    "vi_body.enabled": {
      "label": "VI CBBE 身材工作室与裸体衣柜",
      "help": "启用原生的衣柜「身材工作室」标签页、「服装 -> 裸体」选项、VI OBody NPC 切换器，以及按角色自动载入身材预设。"
    },
    "vi_body.npcs": {
      "label": "把预设应用到世界与 VISF NPC",
      "help": "同时把已分配的同性别预设应用到匹配的世界、过场动画和 VISF NPC（Mandy、Vicky、Lucia、Jason）。"
    },
    "vi_body.obody.on": {
      "label": "VI OBody 实时 NPC 切换器（O / LB+下）",
      "help": "盯着任意女性 NPC，按 O（键盘）或 LB + 十字键下（手柄），即可在自由探索中实时打开游戏原生的悬浮 CBBE 预设列表窗口。"
    },
    "vi_body.obody.autodist": {
      "label": "VI OBody 世界自动分配（女性 NPC）",
      "help": "可选的 OBody NG 风格随机 CBBE 预设分配，应用于生成的街头与夜店环境女性 NPC。"
    },
    "intimacy.enabled": {
      "label": "VISF —— 亲密框架（开发中）",
      "help": "VISF 的总开关（默认关闭）。警告：同时运行其它模组可能出问题 —— 若遇到异常，请禁用其它模组。"
    },
    "intimacy.mandy_sink": {
      "label": "Mandy 修水槽任务挂钩",
      "help": "在 Pipework（COM_KBOS_NEIGHB）中修好 Mandy 的水槽后，提供原生选项让你留下陪她。"
    },
    "intimacy.mandy_bootycall": {
      "label": "Mandy 手机联系人（约炮）",
      "help": "在 Pipework 之后把 Mandy 加入 Jason 的原生「联系人」与 WhatUp! 应用，让你在自由探索中可以随时给她发消息（可在车上接她，或在住所上门；键鼠与手柄均有原生提示按键）。"
    },
    "intimacy.auto_undress": {
      "label": "自动脱去角色服装（Mandy 肤色身体）",
      "help": "为场景自动脱去角色服装，换上 Mandy 肤色匹配的阴道与乳头，并在退出时还原原本服装。"
    },
    "intimacy.erect_pose": {
      "label": "男性生殖器骨骼摆位",
      "help": "在场景进行中为 Jason 内嵌的生殖器骨骼摆位（小键盘 1/3 可实时调整角度）。"
    },
    "intimacy.breast_physics": {
      "label": "胸部晃动物理",
      "help": "对女性胸部骨骼施加实时的 3D 弹簧阻尼物理。"
    },
    "intimacy.butt_physics": {
      "label": "臀部晃动物理",
      "help": "对女性臀部与骨盆骨骼施加实时的 3D 弹簧阻尼物理。"
    },
    "intimacy.scene_camera": {
      "label": "场景环绕与视角镜头",
      "help": "允许在场景中用 F6 / LB+RB 循环切换自由环绕、Jason POV、Mandy POV 和特写镜头角度。"
    },
    "intimacy.scene_toasts": {
      "label": "场景状态通知",
      "help": "开始场景或切换阶段、镜头 / POV、速度、服装时显示屏幕弹窗（关闭可获得干净的 HUD）。"
    },
    "vi_body.jason_body": {
      "label": "Jason 身材预设",
      "help": "关闭后保留 Jason 在游戏中的体型和肌肉水平。仍会保留已选择的预设并应用面部调整。"
    },
    "intimacy.free_scene_movement": {
      "label": "自由移动场景",
      "help": "允许场景穿过墙壁、家具和地面。选择重置位置即可返回。默认关闭。"
    },
    "intimacy.partner_prompts": {
      "label": "Jason 与 Lucia 的互动提示",
      "help": "显示 Jason 与 Lucia 之间的共度时光、家具、墙壁和车辆提示。关闭后仍可使用送回家、快捷键和其他联系人。"
    },
    "intimacy.strangers": {
      "label": "陌生人（Jason 的手机）",
      "help": "Jason 搭讪后保存联系人。仅截取游戏窗口中的一张头像，保存在本机。关闭可隐藏应用并停止保存。"
    },
    "intimacy.strip_club_job": {
      "label": "脱衣舞俱乐部工作（Lucia）",
      "help": "在 Jack of Hearts、Delights Cabaret 或 NINE1NINE 打卡上班。返回舞池后仍在上班，打卡下班即可结束。"
    },
    "intimacy.club_happy_ending": {
      "label": "脱衣舞俱乐部 VIP 特殊服务（Jason）",
      "help": "按住 X 或 G 接受私人舞蹈中的邀请。在 Jack of Hearts，将剩余现金花到 250 美元或以下。在 Delights 和 NINE1NINE 给四次小费即可免费。仅在本机读取游戏界面的小块区域。"
    }
  },
  ru: {
    "custom_radio.on": {
      "label": "Своё радио и бесплатный Spotify",
      "help": "Добавляет ваши станции Spotify, YouTube и локальной музыки в игровое колесо радио. Нажмите «Редактировать радиостанции» ниже для управления плейлистами."
    },
    "undress.on": {
      "label": "Колесо раздевания (вкладка «Одежда»)",
      "help": "Добавляет вкладку «ОДЕЖДА» в колесо снаряжения (LB / Tab, переключение RB / Q; работает в обоих режимах колеса), позволяя снимать и надевать вещи на лету через A / Крест / Enter."
    },
    "wardrobe.mv_tab": {
      "label": "Вкладка гардероба Mandy & Vicki",
      "help": "Добавляет вкладку «Mandy and Vicki» (33 наряда и элемента) в гардероб убежища для Люсии, Мэнди и Вики. Повторный выбор надетой вещи снимает её."
    },
    "car_wardrobe.enabled": {
      "label": "Гардероб в багажнике",
      "help": "Показывает нативную 3D-подсказку «Гардероб» позади вашего личного или последнего управляемого авто для открытия гардероба убежища."
    },
    "lucia_emotes.enabled": {
      "label": "Включить вкладку «Эмоции Люсии»",
      "help": "Добавляет нативную вкладку «ЭМОЦИИ» в колесо снаряжения (ОРУЖИЕ | ПРЕДМЕТЫ | ЭМОЦИИ | ОДЕЖДА через Q / RB) для Люсии и женских скинов."
    },
    "lucia_emotes.expressions": {
      "label": "Включить мимику лица",
      "help": "Добавляет нативные соблазнительные выражения лица FaceEngine (кокетливая улыбка, прикус губы, поцелуй, томный взгляд) во время эмоций."
    },
    "lucia_emotes.move_to_cancel": {
      "label": "Отмена эмоции движением",
      "help": "Автоматически плавно прерывает любую активную эмоцию или позу при нажатии WASD или отклонении левого стика."
    },
    "lucia_emotes.panim_jiggle": {
      "label": "Физика груди и ягодиц для .panim",
      "help": "Включает пружинно-демпферную физику груди и ягодиц в реальном времени во время кастомных соло-поз .panim."
    },
    "classic_mode.free_combat": {
      "label": "Свободный бой",
      "help": "Оружие работает везде: зоны без оружия, мирные зоны и защищённые цели больше не ограничивают вас."
    },
    "classic_mode.steal_any_car": {
      "label": "Угон любых авто",
      "help": "Позволяет угонять любой транспорт с помощью оригинальной механики взлома/мини-игры, включая соседские и запертые машины (также активно при «Свободном бое»)."
    },
    "classic_mode.kill_essential": {
      "label": "Убийство ключевых персонажей",
      "help": "Работает со «Свободным боем»: второго протагониста, спутников и сюжетных персонажей можно ранить и убить."
    },
    "classic_mode.kill_allies": {
      "label": "Убийство союзников в миссиях",
      "help": "Работает со «Свободным боем»: союзников на вашей стороне в миссиях тоже можно атаковать."
    },
    "classic_mode.free_karma": {
      "label": "Свободная карма",
      "help": "Ваши действия не вызывают отрицательных изменений репутации и отношений."
    },
    "classic_mode.reset_karma_positive": {
      "label": "Сбросить карму и отношения на максимум",
      "help": "Выставляет отношения Джейсона и Люсии на максимум (100/100) и сбрасывает репутацию/характер на положительный максимум при загрузке сохранения (или на лету в Меню паузы > Настройки модов > Классический режим)."
    },
    "first_person.enabled": {
      "label": "Вид от первого лица",
      "help": "Добавляет вид от первого лица как 4-й режим камеры пешком и в транспорте: зажмите Крестовина вниз + X или нажмите F4."
    },
    "chainsaw.on": {
      "label": "Бензопила",
      "help": "Включает играбельную бензопилу в нативном колесе оружия (удерживайте R2 / RT / ЛКМ для пиления; L2+R2 / LT+RT / ПКМ+ЛКМ для широкого взмаха)."
    },
    "chainsaw.auto_grant": {
      "label": "Автовыдача в колесо оружия",
      "help": "Автоматически добавляет бензопилу в сектор ближнего боя колеса оружия при загрузке свободной игры."
    },
    "chainsaw.vfx": {
      "label": "Эффекты крови и искр",
      "help": "Включает нативные брызги крови, декали ран, металлические искры от авто и двухтактный дым."
    },
    "chainsaw.rumble": {
      "label": "Вибрация геймпада",
      "help": "Включает нативную вибрацию контроллера при перегазовке и распиливании целей."
    },
    "chainsaw.ds_triggers": {
      "label": "Адаптивные триггеры DualSense",
      "help": "Включает сопротивление адаптивных триггеров L2/R2 и тактильную вибрацию газа/пиления на PlayStation DualSense."
    },
    "salon_plus.retain": {
      "label": "Сохранять причёску и макияж из салона",
      "help": "Автоматически сохраняет и возвращает ваши причёску, цвет волос, бороду и макияж после сна, душа, умывания или переодевания."
    },
    "salon_plus.all_salons": {
      "label": "Все стили в каждом салоне",
      "help": "Открывает все причёски, цвета волос, макияж и стили бороды соответствующего пола в каждом салоне и барбершопе."
    },
    "vi_body.enabled": {
      "label": "VI CBBE Body Studio и «Голый гардероб»",
      "help": "Включает нативную вкладку «BODY STUDIO» в гардеробе, пункт «ОДЕЖДА -> Голый вид», переключатель NPC VI OBody и автозагрузку пресетов тела для персонажей."
    },
    "vi_body.jason_body": {
      "label": "Пресеты тела Джейсона",
      "help": "Отключите, чтобы сохранить игровое телосложение и мускулатуру Джейсона. Выбранный пресет останется сохранён, а правки лица продолжат применяться."
    },
    "vi_body.npcs": {
      "label": "Применять пресеты к мировым и VISF NPC",
      "help": "Также применяет назначенные пресеты по полу к соответствующим мировым, сюжетным и VISF NPC (Мэнди, Вики, Люсия, Джейсон)."
    },
    "vi_body.obody.on": {
      "label": "VI OBody — смена тела NPC на лету (O / LB+Вниз)",
      "help": "Посмотрите на любого женского NPC и нажмите O (клавиатура) или LB + Крестовина вниз (геймпад), чтобы открыть нативное окно списка пресетов CBBE прямо в игре."
    },
    "vi_body.obody.autodist": {
      "label": "VI OBody — автораспределение по миру (жен. NPC)",
      "help": "Опциональное случайное распределение пресетов CBBE (в стиле OBody NG) среди случайных женских NPC на улицах и в клубах."
    },
    "intimacy.enabled": {
      "label": "VISF — фреймворк близости (в разработке)",
      "help": "Главный переключатель VISF (выключен по умолчанию). ВНИМАНИЕ: одновременная работа с другими модами может вызывать сбои — отключите другие моды при проблемах."
    },
    "intimacy.mandy_sink": {
      "label": "Событие в миссии Мэнди с раковиной (Pipework)",
      "help": "Предлагает нативный выбор остаться с Мэнди после починки её раковины в миссии Pipework (COM_KBOS_NEIGHB)."
    },
    "intimacy.mandy_bootycall": {
      "label": "Контакт Мэнди в телефоне (вызов)",
      "help": "Добавляет Мэнди в нативные «Контакты» и WhatUp! Джейсона после Pipework, чтобы писать ей в свободной игре (подвоз на авто или визит домой; нативные подсказки для К+М и геймпада)."
    },
    "intimacy.free_scene_movement": {
      "label": "Свободное перемещение сцены",
      "help": "Позволяет двигать всю сцену сквозь стены, мебель и пол. Для возврата используйте «Сбросить позицию». По умолчанию выключено."
    },
    "intimacy.partner_prompts": {
      "label": "Подсказки Джейсона и Люсии",
      "help": "Показывает подсказки «Провести время» и взаимодействия у мебели, стен и авто между Джейсоном и Люсией. Отключение сохраняет «Отправить домой», горячие клавиши и другие контакты."
    },
    "intimacy.strangers": {
      "label": "Незнакомки (телефон Джейсона)",
      "help": "Сохраняет контакты после флирта Джейсона. Делает один портрет только из окна игры и хранит его локально на ПК. Отключите, чтобы скрыть приложение и остановить сохранение."
    },
    "intimacy.strip_club_job": {
      "label": "Работа в стрип-клубе (Люсия)",
      "help": "Отметьтесь на смене в Jack of Hearts, Delights Cabaret или NINE1NINE. Возврат в зал сохраняет смену активной, а выход со смены завершает её."
    },
    "intimacy.club_happy_ending": {
      "label": "VIP-финал в стрип-клубе (Джейсон)",
      "help": "Зажмите X или G, чтобы принять предложение во время приватного танца. В Jack of Hearts потратьте наличные до $250. В Delights и NINE1NINE четыре чаевых делают предложение бесплатным. Локально считывает небольшие участки игрового HUD."
    },
    "intimacy.auto_undress": {
      "label": "Автораздевание персонажей (тело в тон кожи Мэнди)",
      "help": "Автоматически снимает одежду персонажей для сцен, подбирает детали тела Мэнди в тон кожи и возвращает исходную одежду при выходе."
    },
    "intimacy.erect_pose": {
      "label": "Позиционирование мужского рига",
      "help": "Позиционирует встроенный мужской риг Джейсона во время активных сцен (Numpad 1/3 регулируют угол на лету)."
    },
    "intimacy.breast_physics": {
      "label": "Физика покачивания груди",
      "help": "3D-физика пружины и демпфера для костей женской груди в реальном времени."
    },
    "intimacy.butt_physics": {
      "label": "Физика покачивания ягодиц",
      "help": "3D-физика пружины и демпфера для костей женских ягодиц и таза в реальном времени."
    },
    "intimacy.scene_camera": {
      "label": "Орбитальная и POV-камера сцен",
      "help": "Позволяет клавишами F6 / LB+RB переключать свободную орбиту, POV Джейсона, POV Мэнди и крупный план во время сцен."
    },
    "intimacy.scene_toasts": {
      "label": "Уведомления о состоянии сцены",
      "help": "Показывает экранные уведомления при старте сцены или смене стадии, камеры/POV, скорости и одежды (отключите для чистого HUD)."
    }
  }
};

const localizedCatalogs = { zh: new WeakMap(), ru: new WeakMap() };
function localizedMods(catalog) {
  if (uiLang === "en") return catalog.mods;
  const cache = localizedCatalogs[uiLang];
  const mText = modText[uiLang] || {};
  const sText = switchText[uiLang] || {};
  if (!cache.has(catalog)) {
    cache.set(catalog, catalog.mods.map((mod) => ({
      ...mod,
      ...(Object.hasOwn(mText, mod.id) ? mText[mod.id] : {}),
      switches: mod.switches.map((sw) => ({
        ...sw,
        ...(Object.hasOwn(sText, sw.key) ? sText[sw.key] : {}),
      })),
    })));
  }
  return cache.get(catalog);
}

// Keep backend strings intact for installer state and progress checks. Match
// known messages at display time, leaving paths, versions and error details alone.
const messages = {
  zh: new Map(Object.entries({
    "That does not look like a LARP or VODKA folder. Pick the folder you play from (with \"bin\\larp.exe\" or \"vodka.exe\").": "这看起来不是 LARP 或 VODKA 文件夹。请选择你实际游玩的文件夹（其中应包含 \"bin\\larp.exe\" 或 \"vodka.exe\"）。",
    "This is an unsupported launcher family. Download LARP with the button below, set it up, then pick its folder here.": "这是不受支持的启动器系列。请用下方按钮下载 LARP，完成设置后再在这里选择它的文件夹。",
    "This is an AMD build. Legacy launcher builds are NVIDIA-only; install a universal DLL mod package instead.": "这是 AMD 构建。旧版启动器构建仅支持 NVIDIA；请改为安装通用 DLL 模组包。",
    "This is an AMD build. Legacy launcher builds are made for NVIDIA builds.": "这是 AMD 构建。旧版启动器构建是为 NVIDIA 构建制作的。",
    "Couldn't read the BBC-CNF version from BUILD.txt.": "无法从 BUILD.txt 读取 BBC-CNF 版本。",
    "Modifier and key must be two different keys.": "修饰键和主键必须是两个不同的按键。",
    "Pick your the Xbox title game folder (containing data\\ttdb\\peds\\ttdb_peds_1_3.ttpf) to apply Mandy's areola texture patch.": "请选择 the Xbox title 游戏文件夹（其中包含 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf）以应用 Mandy 乳晕贴图补丁。",
    "data\\ttdb\\peds\\ttdb_peds_1_3.ttpf was not found in that folder.": "在该文件夹中未找到 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf。",
    "Pick your the Xbox title game folder (containing data\\ttdb\\ui\\ttdb_ui.ttpf) to install Pester's 50 AI profile portraits and custom Pester & Fappages phone icons.": "请选择 the Xbox title 游戏文件夹（其中包含 data\\ttdb\\ui\\ttdb_ui.ttpf）以安装 Pester 的 50 个 AI 个人资料头像以及自定义 Pester & Fappages 手机图标。",
    "data\\ttdb\\ui\\ttdb_ui.ttpf was not found in that folder.": "在该文件夹中未找到 data\\ttdb\\ui\\ttdb_ui.ttpf。",
    "Pick your launcher folder first.": "请先选择你的启动器文件夹。",
    "No release with a mod list was found yet.": "尚未找到包含模组列表的发布版本。",
    "No Windows LARP release found on larpcity/larp.": "在 larpcity/larp 上没有找到 Windows 版 LARP 发布。",
    "Refused a download from an untrusted URL.": "拒绝从不受信任的 URL 下载。",
    "The package holds a file outside its own folder: refused.": "该压缩包包含其自身文件夹之外的文件：已拒绝。",
    "The launcher is outside the picked folder.": "启动器位于所选文件夹之外。",
    "The package has neither universal mod DLLs (xinput1_4.dll + bbc_mods.dll) nor a launcher .exe in bin/.": "该压缩包既没有通用模组 DLL（xinput1_4.dll + bbc_mods.dll），也没有 bin/ 下的启动器 .exe。",
    "Restoring stock launcher for Universal mods": "正在为通用模组还原原始启动器",
    "Installing": "正在安装",
    "Done": "完成",
    "There is no backup to restore.": "没有可还原的备份。",
    "The backup list is damaged.": "备份列表已损坏。",
    "LARP package contains an unsafe path.": "LARP 压缩包包含不安全的路径。",
    "This release archive does not contain bin/larp.exe.": "该发布压缩包中不包含 bin/larp.exe。",
    "Updating LARP": "正在更新 LARP",
    "Still working on the last job.": "上一个任务仍在处理中。",
    "Close the game first.": "请先关闭游戏。",
    "LARP auto-update only applies to LARP launcher folders (with a LARP BUILD.txt).": "LARP 自动更新仅适用于 LARP 启动器文件夹（包含 LARP 的 BUILD.txt）。",
    "Checking larpcity/larp releases": "正在检查 larpcity/larp 的发布版本",
    "Verifying LARP checksum": "正在核对 LARP 校验和",
    "LARP download checksum mismatch; nothing was changed. Try again.": "LARP 下载内容的校验和不匹配；未做任何更改。请重试。",
    "Pick your LARP or VODKA launcher folder": "选择你的 LARP 或 VODKA 启动器文件夹",
    "Checking manager release": "正在检查管理器发布版本",
    "This release does not include a manager self-update.": "该发布版本不包含管理器自更新。",
    "The release is missing the manager executable.": "该发布版本缺少管理器可执行文件。",
    "Verifying checksum": "正在核对校验和",
    "Manager download checksum mismatch; update aborted.": "管理器下载内容的校验和不匹配；已中止更新。",
    "That start file is not in your launcher folder.": "该启动文件不在你的启动器文件夹中。",
    "Unknown switch.": "未知的开关项。",
    "Checking for the newest version": "正在检查最新版本",
    "This release has no download for your launcher yet.": "该发布版本目前还没有适用于你的启动器的下载。",
    "The release is missing its mod package download.": "该发布版本缺少模组包下载文件。",
    "Downloading": "正在下载",
    "Checking the download": "正在校验下载内容",
    "The download doesn't match its checksum, so nothing was changed. Try again.": "下载内容的校验和不匹配，因此未做任何更改。请重试。",
    "Pick the mod package (.zip)": "选择模组压缩包（.zip）",
    "The game is already running.": "游戏已在运行。",
    "No start file (.cmd, .bat, or vodka-launcher.exe) found in your launcher folder: pick one in Settings.": "在你的启动器文件夹中没有找到启动文件（.cmd、.bat 或 vodka-launcher.exe）：请在设置中选择一个。",
    "Pick your the Xbox title game folder (containing data\\ttdb\\peds\\ttdb_peds_1_3.ttpf)": "选择 the Xbox title 游戏文件夹（其中包含 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf）",
    "That folder does not contain data\\ttdb\\peds\\ttdb_peds_1_3.ttpf. Pick your main the Xbox title game folder.": "该文件夹中不包含 data\\ttdb\\peds\\ttdb_peds_1_3.ttpf。请选择 the Xbox title 的主游戏文件夹。",
    "Close the Xbox title before patching the texture file.": "请先关闭 the Xbox title，再打贴图补丁。",
    "Close the Xbox title before restoring the texture file.": "请先关闭 the Xbox title，再还原贴图文件。",
    "No the Xbox title game folder is configured yet.": "尚未配置 the Xbox title 游戏文件夹。",
    "Close the Xbox title before patching the UI archive.": "请先关闭 the Xbox title，再给 UI 归档打补丁。",
    "Pick your the Xbox title game folder (containing data\\ttdb\\ui\\ttdb_ui.ttpf)": "选择 the Xbox title 游戏文件夹（其中包含 data\\ttdb\\ui\\ttdb_ui.ttpf）",
    "That folder does not contain data\\ttdb\\ui\\ttdb_ui.ttpf. Pick your main the Xbox title game folder.": "该文件夹中不包含 data\\ttdb\\ui\\ttdb_ui.ttpf。请选择 the Xbox title 的主游戏文件夹。",
    "Close the Xbox title before restoring the UI archive.": "请先关闭 the Xbox title，再还原 UI 归档。",
    "VI-Body-Preset-Installer.exe was not found in your launcher folder. Click Install / Update on the Install tab first.": "在你的启动器文件夹中没有找到 VI-Body-Preset-Installer.exe。请先在「安装」标签页点击「安装 / 更新」。"
  })),
  ru: new Map(Object.entries({
    "That does not look like a LARP or VODKA folder. Pick the folder you play from (with \"bin\\larp.exe\" or \"vodka.exe\").": "Это не похоже на папку LARP или VODKA. Выберите папку, из которой вы запускаете игру (с \"bin\\larp.exe\" или \"vodka.exe\").",
    "This is an unsupported launcher family. Download LARP with the button below, set it up, then pick its folder here.": "Это неподдерживаемое семейство лаунчеров. Скачайте LARP кнопкой ниже, настройте его и затем выберите его папку здесь.",
    "This is an AMD build. Legacy launcher builds are NVIDIA-only; install a universal DLL mod package instead.": "Это сборка для AMD. Устаревшие сборки лаунчера работают только на NVIDIA — установите универсальный DLL-пакет модов.",
    "This is an AMD build. Legacy launcher builds are made for NVIDIA builds.": "Это сборка для AMD. Устаревшие сборки лаунчера предназначены для сборок NVIDIA.",
    "Couldn't read the BBC-CNF version from BUILD.txt.": "Не удалось прочитать версию BBC-CNF из BUILD.txt.",
    "Modifier and key must be two different keys.": "Модификатор и клавиша должны быть двумя разными клавишами.",
    "Pick your the Xbox title game folder (containing data\\ttdb\\peds\\ttdb_peds_1_3.ttpf) to apply Mandy's areola texture patch.": "Выберите папку с игрой (содержащую data\\ttdb\\peds\\ttdb_peds_1_3.ttpf), чтобы применить патч текстур ареол Мэнди.",
    "data\\ttdb\\peds\\ttdb_peds_1_3.ttpf was not found in that folder.": "Файл data\\ttdb\\peds\\ttdb_peds_1_3.ttpf не найден в этой папке.",
    "Pick your the Xbox title game folder (containing data\\ttdb\\ui\\ttdb_ui.ttpf) to install Pester's 50 AI profile portraits and custom Pester & Fappages phone icons.": "Выберите папку с игрой (содержащую data\\ttdb\\ui\\ttdb_ui.ttpf), чтобы установить 50 ИИ-портретов Pester и кастомные иконки Pester и Fappages.",
    "data\\ttdb\\ui\\ttdb_ui.ttpf was not found in that folder.": "Файл data\\ttdb\\ui\\ttdb_ui.ttpf не найден в этой папке.",
    "Pick your launcher folder first.": "Сначала выберите папку лаунчера.",
    "No release with a mod list was found yet.": "Релиз со списком модов пока не найден.",
    "No Windows LARP release found on larpcity/larp.": "Релиз LARP для Windows не найден на larpcity/larp.",
    "Refused a download from an untrusted URL.": "Загрузка с недоверенного URL отклонена.",
    "The package holds a file outside its own folder: refused.": "Пакет содержит файл за пределами своей папки: отклонено.",
    "The launcher is outside the picked folder.": "Лаунчер находится за пределами выбранной папки.",
    "The package has neither universal mod DLLs (xinput1_4.dll + bbc_mods.dll) nor a launcher .exe in bin/.": "В пакете нет ни универсальных DLL модов (xinput1_4.dll + bbc_mods.dll), ни .exe лаунчера в bin/.",
    "Restoring stock launcher for Universal mods": "Восстановление оригинального лаунчера для универсальных модов",
    "Installing": "Установка",
    "Done": "Готово",
    "There is no backup to restore.": "Нет резервной копии для восстановления.",
    "The backup list is damaged.": "Список резервных копий повреждён.",
    "LARP package contains an unsafe path.": "Пакет LARP содержит небезопасный путь.",
    "This release archive does not contain bin/larp.exe.": "Этот архив релиза не содержит bin/larp.exe.",
    "Updating LARP": "Обновление LARP",
    "Still working on the last job.": "Предыдущая операция ещё выполняется.",
    "Close the game first.": "Сначала закройте игру.",
    "LARP auto-update only applies to LARP launcher folders (with a LARP BUILD.txt).": "Автообновление LARP применимо только к папкам лаунчера LARP (с файлом BUILD.txt от LARP).",
    "Checking larpcity/larp releases": "Проверка релизов larpcity/larp",
    "Verifying LARP checksum": "Проверка контрольной суммы LARP",
    "LARP download checksum mismatch; nothing was changed. Try again.": "Контрольная сумма загрузки LARP не совпала; ничего не изменено. Попробуйте снова.",
    "Pick your LARP or VODKA launcher folder": "Выберите папку лаунчера LARP или VODKA",
    "Checking manager release": "Проверка релиза менеджера",
    "This release does not include a manager self-update.": "Этот релиз не включает самообновление менеджера.",
    "The release is missing the manager executable.": "В релизе отсутствует исполняемый файл менеджера.",
    "Verifying checksum": "Проверка контрольной суммы",
    "Manager download checksum mismatch; update aborted.": "Контрольная сумма загрузки менеджера не совпала; обновление отменено.",
    "That start file is not in your launcher folder.": "Этот файл запуска не находится в папке вашего лаунчера.",
    "Unknown switch.": "Неизвестный переключатель.",
    "Checking for the newest version": "Проверка последней версии",
    "This release has no download for your launcher yet.": "В этом релизе пока нет загрузки для вашего лаунчера.",
    "The release is missing its mod package download.": "В релизе отсутствует архив пакета модов.",
    "Downloading": "Загрузка",
    "Checking the download": "Проверка загрузки",
    "The download doesn't match its checksum, so nothing was changed. Try again.": "Загруженный файл не прошёл проверку контрольной суммы, поэтому ничего не изменено. Попробуйте снова.",
    "Pick the mod package (.zip)": "Выберите пакет модов (.zip)",
    "The game is already running.": "Игра уже запущена.",
    "No start file (.cmd, .bat, or vodka-launcher.exe) found in your launcher folder: pick one in Settings.": "В папке лаунчера не найден файл запуска (.cmd, .bat или vodka-launcher.exe): выберите его в Настройках.",
    "Pick your the Xbox title game folder (containing data\\ttdb\\peds\\ttdb_peds_1_3.ttpf)": "Выберите папку с игрой (содержащую data\\ttdb\\peds\\ttdb_peds_1_3.ttpf)",
    "That folder does not contain data\\ttdb\\peds\\ttdb_peds_1_3.ttpf. Pick your main the Xbox title game folder.": "В этой папке нет data\\ttdb\\peds\\ttdb_peds_1_3.ttpf. Выберите основную папку с игрой.",
    "Close the Xbox title before patching the texture file.": "Закройте игру перед применением патча текстур.",
    "Close the Xbox title before restoring the texture file.": "Закройте игру перед восстановлением файла текстур.",
    "No the Xbox title game folder is configured yet.": "Папка с игрой ещё не указана.",
    "Close the Xbox title before patching the UI archive.": "Закройте игру перед применением патча архива UI.",
    "Pick your the Xbox title game folder (containing data\\ttdb\\ui\\ttdb_ui.ttpf)": "Выберите папку с игрой (содержащую data\\ttdb\\ui\\ttdb_ui.ttpf)",
    "That folder does not contain data\\ttdb\\ui\\ttdb_ui.ttpf. Pick your main the Xbox title game folder.": "В этой папке нет data\\ttdb\\ui\\ttdb_ui.ttpf. Выберите основную папку с игрой.",
    "Close the Xbox title before restoring the UI archive.": "Закройте игру перед восстановлением архива UI.",
    "VI-Body-Preset-Installer.exe was not found in your launcher folder. Click Install / Update on the Install tab first.": "Файл VI-Body-Preset-Installer.exe не найден в папке лаунчера. Сначала нажмите «Установить / Обновить» на вкладке «Установка»."
  }))
};

const messageTemplates = {
  zh: [
    ["", " found: universal mod support adds xinput1_4.dll + bbc_mods.dll without touching vodka.exe, works with VODKA Launcher, and stays intact across VODKA updates.", "已找到 ", "：通用模组支持会添加 xinput1_4.dll + bbc_mods.dll，不会改动 vodka.exe，可配合 VODKA Launcher 使用，并且在 VODKA 更新后依然保留。"],
    ["", " found: legacy launcher builds do not support VODKA — refresh online or install a universal DLL mod zip (.zip button below).", "已找到 ", "：旧版启动器构建不支持 VODKA —— 请在线刷新，或安装通用 DLL 模组压缩包（下方的 .zip 按钮）。"],
    ["Launcher found (", "): universal mod support adds xinput1_4.dll + bbc_mods.dll without replacing your launcher exe.", "已找到启动器（", "）：通用模组支持会添加 xinput1_4.dll + bbc_mods.dll，不会替换你的启动器 exe。"],
    ["Could not launch PowerShell for the Radio Station Editor: ", "", "无法为电台编辑器启动 PowerShell：", ""],
    ["Restored, but the backup folder could not be removed: ", "", "已还原，但无法删除备份文件夹：", ""],
    ["Could not launch VI-Body-Preset-Installer.exe: ", "", "无法启动 VI-Body-Preset-Installer.exe：", ""],
    ["Could not open the Radio Station Editor: ", "", "无法打开电台编辑器：", ""],
    ["Could not create custom-radios folder: ", "", "无法创建 custom-radios 文件夹：", ""],
    ["Unexpected response from LARP GitHub: ", "", "LARP GitHub 返回了意料之外的响应：", ""],
    ["Could not locate current manager exe: ", "", "无法定位当前管理器 exe：", ""],
    ["Could not write intimacy-keys.ini: ", "", "无法写入 intimacy-keys.ini：", ""],
    ["GitHub sent something unexpected: ", "", "GitHub 返回了意料之外的内容：", ""],
    ["Could not make the backup folder: ", "", "无法创建备份文件夹：", ""],
    ["Could not install manager update: ", "", "无法安装管理器更新：", ""],
    ["BBC-CNF v", " found: works with mods.", "已找到 BBC-CNF v", "：支持模组。"],
    ["Could not download the mod list: ", "", "无法下载模组列表：", ""],
    ["LARP package is not a valid zip: ", "", "LARP 压缩包不是有效的 zip：", ""],
    ["The package is not a valid zip: ", "", "该压缩包不是有效的 zip：", ""],
    ["Could not stage manager update: ", "", "无法准备管理器更新：", ""],
    ["Unknown VISF controller action: ", "", "未知的 VISF 手柄操作：", ""],
    ["Could not check LARP releases: ", "", "无法检查 LARP 发布版本：", ""],
    [" (legacy builds out for LARP ", ")", "（已发布的旧版构建：LARP ", "）"],
    ["Could not save the download: ", "", "无法保存下载内容：", ""],
    ["Could not open LARP package: ", "", "无法打开 LARP 压缩包：", ""],
    ["Unknown VISF keybind action: ", "", "未知的 VISF 按键绑定操作：", ""],
    ["Unknown VISF keybind preset: ", "", "未知的 VISF 按键绑定预设：", ""],
    ["Could not open the package: ", "", "无法打开压缩包：", ""],
    ["Could not write mods.ini: ", "", "无法写入 mods.ini：", ""],
    ["", " (missing animation packs)", "", "（缺少动画包）"],
    ["Could not save settings: ", "", "无法保存设置：", ""],
    ["The mod list is damaged: ", "", "模组列表已损坏：", ""],
    ["LARP package is damaged: ", "", "LARP 压缩包已损坏：", ""],
    ["Could not reach GitHub: ", "", "无法连接 GitHub：", ""],
    ["The package is damaged: ", "", "该压缩包已损坏：", ""],
    ["Backup list not saved: ", "", "备份列表未保存：", ""],
    ["Downloading Manager v", "", "正在下载管理器 v", ""],
    ["Download broke off: ", "", "下载中断：", ""],
    ["Downloading LARP v", "", "正在下载 LARP v", ""],
    ["Download failed: ", "", "下载失败：", ""],
    ["Backup failed: ", "", "备份失败：", ""],
  ],
  ru: [
    ["", " found: universal mod support adds xinput1_4.dll + bbc_mods.dll without touching vodka.exe, works with VODKA Launcher, and stays intact across VODKA updates.", "Найден ", ": универсальная поддержка модов добавляет xinput1_4.dll + bbc_mods.dll, не изменяя vodka.exe, работает с VODKA Launcher и сохраняется при обновлениях VODKA."],
    ["", " found: legacy launcher builds do not support VODKA — refresh online or install a universal DLL mod zip (.zip button below).", "Найден ", ": устаревшие сборки лаунчера не поддерживают VODKA — обновите список онлайн или установите универсальный DLL-архив модов (кнопка .zip ниже)."],
    ["Launcher found (", "): universal mod support adds xinput1_4.dll + bbc_mods.dll without replacing your launcher exe.", "Лаунчер найден (", "): универсальная поддержка модов добавляет xinput1_4.dll + bbc_mods.dll без замены исполняемого файла лаунчера."],
    ["Could not launch PowerShell for the Radio Station Editor: ", "", "Не удалось запустить PowerShell для редактора радиостанций: ", ""],
    ["Restored, but the backup folder could not be removed: ", "", "Восстановлено, но не удалось удалить папку резервной копии: ", ""],
    ["Could not launch VI-Body-Preset-Installer.exe: ", "", "Не удалось запустить VI-Body-Preset-Installer.exe: ", ""],
    ["Could not open the Radio Station Editor: ", "", "Не удалось открыть редактор радиостанций: ", ""],
    ["Could not create custom-radios folder: ", "", "Не удалось создать папку custom-radios: ", ""],
    ["Unexpected response from LARP GitHub: ", "", "Неожиданный ответ от GitHub LARP: ", ""],
    ["Could not locate current manager exe: ", "", "Не удалось определить текущий exe-файл менеджера: ", ""],
    ["Could not write intimacy-keys.ini: ", "", "Не удалось записать intimacy-keys.ini: ", ""],
    ["GitHub sent something unexpected: ", "", "GitHub вернул неожиданный ответ: ", ""],
    ["Could not make the backup folder: ", "", "Не удалось создать папку резервной копии: ", ""],
    ["Could not install manager update: ", "", "Не удалось установить обновление менеджера: ", ""],
    ["BBC-CNF v", " found: works with mods.", "Найден BBC-CNF v", ": совместим с модами."],
    ["Could not download the mod list: ", "", "Не удалось загрузить список модов: ", ""],
    ["LARP package is not a valid zip: ", "", "Пакет LARP не является корректным zip-архивом: ", ""],
    ["The package is not a valid zip: ", "", "Пакет не является корректным zip-архивом: ", ""],
    ["Could not stage manager update: ", "", "Не удалось подготовить обновление менеджера: ", ""],
    ["Unknown VISF controller action: ", "", "Неизвестное действие геймпада VISF: ", ""],
    ["Could not check LARP releases: ", "", "Не удалось проверить релизы LARP: ", ""],
    [" (legacy builds out for LARP ", ")", " (вышли устаревшие сборки для LARP ", ")"],
    ["Could not save the download: ", "", "Не удалось сохранить загрузку: ", ""],
    ["Could not open LARP package: ", "", "Не удалось открыть пакет LARP: ", ""],
    ["Unknown VISF keybind action: ", "", "Неизвестное действие клавиши VISF: ", ""],
    ["Unknown VISF keybind preset: ", "", "Неизвестный пресет клавиш VISF: ", ""],
    ["Could not open the package: ", "", "Не удалось открыть пакет: ", ""],
    ["Could not write mods.ini: ", "", "Не удалось записать mods.ini: ", ""],
    ["", " (missing animation packs)", "", " (отсутствуют пакеты анимаций)"],
    ["Could not save settings: ", "", "Не удалось сохранить настройки: ", ""],
    ["The mod list is damaged: ", "", "Список модов повреждён: ", ""],
    ["LARP package is damaged: ", "", "Пакет LARP повреждён: ", ""],
    ["Could not reach GitHub: ", "", "Не удалось подключиться к GitHub: ", ""],
    ["The package is damaged: ", "", "Пакет повреждён: ", ""],
    ["Backup list not saved: ", "", "Список резервных копий не сохранён: ", ""],
    ["Downloading Manager v", "", "Загрузка менеджера v", ""],
    ["Download broke off: ", "", "Загрузка прервалась: ", ""],
    ["Downloading LARP v", "", "Загрузка LARP v", ""],
    ["Download failed: ", "", "Ошибка загрузки: ", ""],
    ["Backup failed: ", "", "Ошибка резервного копирования: ", ""],
    ["Could not read ", "", "Не удалось прочитать ", ""],
    ["Could not write ", "", "Не удалось записать ", ""],
    ["Could not replace ", "", "Не удалось заменить ", ""],
    ["Could not remove ", "", "Не удалось удалить ", ""],
    ["Could not restore ", "", "Не удалось восстановить ", ""],
    ["Could not create ", "", "Не удалось создать ", ""],
    ["Could not make ", "", "Не удалось создать ", ""],
    ["Could not update ", "", "Не удалось обновить ", ""],
    ["Backup of ", "", "Ошибка резервного копирования ", ""],
  ]
};

function localizeMessage(text) {
  if (uiLang === "en" || !text) return text;
  const map = messages[uiLang];
  if (map && map.has(text)) return map.get(text);
  const templates = messageTemplates[uiLang] || [];
  for (const [prefix, suffix, before, after] of templates) {
    if (text.length >= prefix.length + suffix.length && text.startsWith(prefix) && text.endsWith(suffix)) {
      return before + text.slice(prefix.length, text.length - suffix.length) + after;
    }
  }
  return text;
}
