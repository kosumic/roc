/// <reference path="./i18n.js" />
/// <reference path="./combat.ts" />
/// <reference path="./influence.ts" />
/// <reference path="./keywords.ts" />
/// <reference path="./drag.ts" />
/// <reference path="./sound.ts" />
/// <reference path="./feedback.ts" />
/// <reference path="./portraits.ts" />
/// <reference path="./album.ts" />
/// <reference path="./strategy.ts" />
/// <reference path="./abilities.ts" />
/// <reference path="./legacy.ts" />
declare const TRANSLATIONS: string;
declare const WASM: string;
type Engine = {
  memory: WebAssembly.Memory;
  list(): number;
  archive(): number;
  length(): number;
  clear(): void;
  copies(f: number, k: number, n: number): void;
  start(f: number, e: number, seed: number): number;
  practice(preset: number): number;
  preview(index: number): number;
  replay_rules(version: number): number;
  step(index: number): number;
};
type Card = {
  name: string;
  cost: string;
  n: number;
  atk: number;
  hp: number;
  max: number;
  land: boolean;
  site: number | null;
  kind: string;
  ability: {
    name: string;
    text: string;
    detail?: string;
    fee?: string;
    limit?: string;
  } | null;
  alternative: {
    kind: "prepare" | "reinforce";
    fee: string;
    text: string;
  } | null;
  affiliation: string;
  rule: string;
  keywords: Keyword[];
};
type Route = {
  name: string;
  art: string;
  reward: string;
  order: string;
  text: string;
};
type Variant = {
  id: number;
  slug: string;
  name: string;
  summary: string;
  counts: number[];
};
type Faction = {
  name: string;
  org: string;
  powers: OrgPower[];
  cards: Card[];
  routes: Route[];
  chooseAt: number;
  governAt: number;
  variants: Variant[];
};
type Move = {
  k: string;
  a: number;
  b: number;
  label: string;
  payment?: Payment;
  targets?: number[];
  city?: number;
};
type Payment = { lands: number[]; gold: number };
type Unit = {
  id: number;
  name: string;
  army: boolean;
  atk: number;
  hp: number;
  tap: boolean;
  fresh: boolean;
  aim: number;
  guard: number;
  blocking?: [number, number];
  strikePreview?: [first: number, normal: number, spill: number];
  blocked: boolean;
  keywords: Keyword[];
  generated: boolean;
  reason: string;
};
type Player = {
  f: number;
  life: number;
  gold: number;
  hand: string[];
  size: number;
  pile: number;
  units: Unit[];
  lands: [string, boolean][];
  payments: (Payment | null)[];
  fees: string[];
  preparing: { name: string; turns: number } | null;
  assets: string[];
  org: number;
  fatigue: number;
  orgUsed: boolean;
  orgReasons: string[];
  skill: boolean;
  pending: string;
  policies: string[];
  placed: boolean;
  route: number | null;
  routeReason: string;
  routePayment: Payment | null;
  governed: boolean;
  sitesUsed: number;
  siteLimit: number;
  siteReasons: string[];
  spent: boolean[];
  autonomous: boolean[];
};
type State = {
  active: number;
  actor: number;
  turn: number;
  phase: string;
  winner: number;
  why: string;
  p: Player[];
  log: string[];
  stack: string[];
  strikes: [number, number, number][];
  firstStrikes: number;
  damageStep: "Single" | "First" | "Normal";
  splits: Split[];
  revealed: { source: string; hand: string[] } | null;
  draws: [source: string, card: string][];
  swaps: number[];
  moves: Move[];
  best: number;
};
type Save = {
  f: number;
  enemy: number;
  seed: number;
  cards: number[];
  actions: number[];
  // Cumulative action counts, including any older segments.
  v8Actions?: number;
  v9Actions?: number;
  v10Actions?: number;
  v11Actions?: number;
};
const engine = new WebAssembly.Instance(
  new WebAssembly.Module(Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0))),
).exports as unknown as Engine;
const decoder = new TextDecoder();
function read<T>(ptr: number): T {
  if (!ptr) throw Error(tr("无效的牌组或行动"));
  return JSON.parse(
    decoder.decode(new Uint8Array(engine.memory.buffer, ptr, engine.length())),
  );
}
const decks = read<Faction[]>(engine.list());
const archive = read<Archive>(engine.archive());
const cards = new Map(
  decks.flatMap((d) => d.cards.map((c) => [c.name, c] as const)),
);
const skills = [
  "整军",
  "拆借",
  "改组",
  "组阁",
  "扩军",
  "驰援",
  "联防",
  "复议",
  "联署",
  "市政改良",
  "分进合击",
];
const skillText = [
  "重置至多两支已横置的军队。",
  "获得两枚财富，下次少抽一张牌。",
  "将一张己方政策移回手牌，获得一枚财富。",
  "弃一张手牌，从弃牌堆取回一张政策。",
  "牺牲一座己方设施，部署一支 3/3 新编旅。",
  "本回合打出的下一支非衍生军队获得迅捷与铁蹄。",
  "立即生成两支 1/1 民团。",
  "将场上一张政策移回持有者手中。",
  "本回合下一张事件结算后，生成两名 1/1 学生。",
  "重置一座已横置的城市。若该城发动过能力，抽 1 张牌。重置不会增加发动次数。",
  "战前发动。两支以上军队进攻同一目标时，这些军队本回合力量 +1，并获得铁蹄。",
];
const archetypes = [
  "长驱直入",
  "银根",
  "革命再起",
  "内阁更迭",
  "重工备战",
  "出奇制胜",
  "乡团固守",
  "议会博弈",
  "讲坛风潮",
  "粤人治粤",
  "八桂合兵",
];
const bios = [
  "步兵压阵，以火力突破防线",
  "积累财富，扶植上海总商会",
  "联络侨界，以政策壮大支部",
  "收回旧政，重组内阁",
  "兴建工厂，调集新军",
  "山地奇袭，重兵突破",
  "集结乡勇，守住议会",
  "复议政策，稳固国会",
  "连发事件，动员学生",
  "发展市政，调动粤军",
  "分进合击，挥师北伐",
];
const effects: Record<string, string> = {
  广州市政厅:
    "设施登场或发动城市能力时增长。2 点生成工兵，4 点起每个己方回合首次发动城市能力后获得 1 枚财富。",
  广西省政府:
    "传奇人物登场或合攻时增长。2 点生成学员，4 点起合攻时抽 1 张牌。每次进攻只结算一次。",
  安福俱乐部:
    "政策登场或组阁时增长。2 点生成 2/2 警卫，4 点起首张政策抽 1 张。",
  东三省督军署:
    "设施、奉军步兵、装甲车队、张作霖或张宗昌登场时增长。2 点生成工兵，4 点起有设施时非衍生军队进攻 +1。",
  护国军政府:
    "基础力量至少 3 的非衍生军队登场时增长。2 点得 2 枚财富，4 点起这些军队获得铁蹄。",
  地方议会:
    "地或政策登场时增长。2 点恢复 2 统治力，4 点起民团和地方民团阻挡时力量 +1。",
  国会: "政策登场或复议时增长。2 点抽 1 张，4 点起己方回合开始恢复 1 统治力。",
  北京大学:
    "己方事件结算时增长。2 点生成两名学生，4 点起每回合首张事件额外抽 1 张。",
  参战军: "军队 · 皖系专属",
  警卫: "警卫衍生物",
  卫戍营: "军队 · 有己方政策时力量 +1",
  临时拨款: "登场获得 1 枚财富。下个己方回合开始时弃置此政策，抽 1 张。",
  教育章程: "政策登场时抽 1 张牌",
  乡团公约: "政策登场时生成一支 1/1 民团",
  奉军步兵: "军队 · 奉系专属",
  兵工厂: "登场获得 1 枚财富，奉系可将其用于扩军",
  滇军劲旅: "军队 · 滇系专属",
  山地炮队: "军队 · 滇系专属",
  桂军巡防营: "军队 · 旧桂系专属",
  议会卫队: "军队 · 有己方政策时力量 +1",
  公开讲演: "生成两名 1/1 学生，抽 1 张牌",
  号外: "抽 1 张牌",
  街头募捐: "获得 1 枚财富，生成一名 1/1 学生",
  学生: "学生衍生物",
  民团: "民团衍生物",
  新编旅: "军队 · 扩军衍生物",
  工兵: "军队 · 工兵衍生物",
  野战炮队: "军队",
  直系混成旅: "军队 · 直系专属",
  地方民团: "阻挡时防御 +2。己方有组织时失去守军。",
  护商队: "军队 · 持有财富时力量 +1",
  筑路工程师: "登场获得一枚财富",
  报社记者: "登场查看对方手牌，抽一张牌",
  革命军: "军队 · 有己方政策时力量 +1，支部影响力 +1",
  上海总商会: "己方回合花费财富时增长。2 点抽牌，4 点首座设施减费。",
  保定军校: "非衍生军队入场时增长。2 点生成学员，4 点起北洋步兵与学员进攻 +1。",
  革命党支部: "革命军入场时增长。2 点生成民兵，4 点革命军进攻 +1。",
  全民动员: "回合开始生成临时迅捷民兵",
  临时约法: "回合开始恢复 1 统治力",
  钱庄: "回合开始获得一枚财富",
  侨界联络: "外交 · 恢复 1 统治力。已选「海外筹款」时，额外抽 1 张牌。",
  招商募股: "获得两枚财富，抽一张牌",
  护国运动: "生成两支护国军。若能废除一张敌方政策，再生成一支。",
  穿插突击: "一支进攻单位本回合力量 +2，获得铁蹄",
  撤军: "将一个单位移回持有者手牌。衍生单位则直接离场。",
  严明军纪: "一个己方单位本回合获得保护",
  民兵: "民兵衍生物",
  学员: "军校衍生物",
  护国军: "军队 · 衍生物",
};
const paths: Record<string, string> = {
  route: "M4 20V5M4 5H13L16 8H21L18 12L21 16H13L10 13H4M2 20H7",
  shine: "M12 2L14.7 9.3L22 12L14.7 14.7L12 22L9.3 14.7L2 12L9.3 9.3Z",
  sound: "M3 9H7L12 5V19L7 15H3ZM16 8Q20 12 16 16M19 5Q26 12 19 19",
  muted: "M3 9H7L12 5V19L7 15H3ZM16 9L22 15M16 15L22 9",
  tap: "M5 18V9Q5 5 10 5H20M15 10L20 5L15 1M10 19H20V13",
  lock: "M5 11H19V21H5ZM8 11V7A4 4 0 0 1 16 7V11M12 15V17",
  terrain: "M2 19L9 6L13 13L16 8L22 19ZM6 12L9 14L11 10",
  book: "M12 6Q7 2 2 5V20Q7 17 12 21Q17 17 22 20V5Q17 2 12 6V21",
  cards: "M8 3H21V19H8ZM5 6L2 7L5 22L17 20",
  arrow: "M3 12H21M14 5L21 12L14 19",
  check: "M4 12L10 18L20 6",
  history: "M3 11A9 9 0 1 1 5 18M3 4V11H10M12 7V12L16 15",
  shield: "M12 2L21 6V12Q20 18 12 22Q4 18 3 12V6Z",
  coin: "M12 2A10 10 0 1 1 11.99 2M9 9H15V15H9Z",
  flag: "M5 22V3L12 5L21 3V14L12 16L5 14",
  menu: "M3 5H21M3 12H21M3 19H21",
  sword: "M3 21L10 14M4 12L12 20M8 12L17 3L21 3L21 7L12 16M13 7L18 12",
};
const icon = (k: string) =>
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="' +
  paths[k] +
  '"/></svg>';
// A cost requires every seal. One city supplies exactly one of its colours.
function seal(s: string) {
  return /[0-9]/.test(s)
    ? `<i title="${fmt("{0} 点通用费用", s)}">${s}</i>`
    : `<i class="${s}" title="${fmt("{0}色资源", tr(s))}">${tr(s)}</i>`;
}
function cost(symbols: string) {
  return symbols
    ? `<span class="cost">${[...symbols].map(seal).join("")}</span>`
    : "";
}
function colorText(symbols: string) {
  const or = language === 1 ? " or " : tr("或");
  return [...symbols].map((s) => tr(s)).join(or);
}
function feeText(symbols: string) {
  return [...symbols].map((s) => tr(s)).join(language === 1 ? " " : "");
}
function cityColors(c: Card, full = false) {
  const label = fmt("{0}每次产 1 点{1}色资源", tr(c.name), colorText(c.cost));
  const joiner = full ? `<span class="or">${tr("或")}</span>` : "";
  return `<span class="cost ${full ? "choices" : "source"}" role="img" aria-label="${label}" title="${label}">${[...c.cost].map(seal).join(joiner)}</span>`;
}
function cardPrice(n: string) {
  const c = cards.get(n);
  return c && !c.land ? cost(c.cost) : "";
}
function cardSymbols(c: Card) {
  return c.land ? cityColors(c) : cost(c.cost);
}
function sprite(
  file: string,
  cell: number,
  cols: number,
  rows: number,
  extra: string,
  overlay = "",
) {
  const x = ((cell % cols) * 100) / (cols - 1),
    y = (Math.floor(cell / cols) * 100) / (rows - 1);
  return `<span class="art ${extra}" style="background-image:url(web/art/${file}.webp);background-size:${cols * 100}% ${rows * 100}%;background-position:${x}% ${y}%">${overlay}</span>`;
}
function portrait(f: number, cls: string) {
  if (f === 9) return sprite("yue", 0, 3, 2, cls);
  if (f === 10) return sprite("newgui", 0, 3, 2, cls);
  return f < 3
    ? sprite("factions", f, 3, 2, cls)
    : sprite("leaders", f - 3, 3, 2, cls);
}
// Artwork is indexed in reading order, one row per line. Blank cells are
// unused parts of the original sheets or leader images used by portrait().
const scenes = new Map<string, [string, number, number, number]>();
function sheet(file: string, columns: number, names: string[]) {
  names.forEach((name, index) => {
    if (name) scenes.set(name, [file, index, columns, names.length / columns]);
  });
}

// prettier-ignore
sheet("cards", 4, [
  "", "工兵", "", "",
  "穿插突击", "野战炮队", "敢死队", "地方民团",
  "钱庄", "报社记者", "筑路工程师", "撤军",
  "保定军校", "临时约法", "北洋步兵", "侨界联络",
]);
// prettier-ignore
sheet("factions", 3, [
  "", "", "",
  "直系混成旅", "上海总商会", "革命党支部",
]);
// prettier-ignore
sheet("expansion", 4, [
  "安福俱乐部", "兵工厂", "护国军政府", "地方议会",
  "国会", "北京大学", "参战军", "临时拨款",
  "奉军步兵", "装甲车队", "山地炮队", "滇军劲旅",
  "桂军巡防营", "议会卫队", "号外", "公开讲演",
]);
// prettier-ignore
sheet("campaign", 4, [
  "北洋第三师", "第一次直奉战争", "大生纱厂", "招商局船队",
  "北伐誓师", "讨逆军", "西原借款", "东北航空队",
  "护国第一军", "棉花坡之战", "桂军第一师", "百色缴械",
  "重开国会", "天坛宪草", "商务印书馆", "白话文运动",
]);
// prettier-ignore
sheet("cities", 4, [
  "西安", "太原", "长沙", "佛山",
  "柳州", "襄阳", "九江", "镇江",
  "南通", "成都", "扬州", "贵阳",
  "哈尔滨", "蒙自", "兰州", "南昌",
]);
// prettier-ignore
sheet("civic", 3, [
  "上海商人", "街头募捐", "招商募股",
  "学生", "教育章程", "乡团公约",
]);
// prettier-ignore
sheet("oaths", 3, [
  "严明军纪", "全民动员", "护国运动",
  "东三省督军署", "侦骑", "学员",
]);
// prettier-ignore
sheet("patrol", 2, [
  "民兵", "护商队",
  "民团", "警卫",
]);
// prettier-ignore
sheet("columns", 2, [
  "护国军", "革命军",
  "卫戍营", "新编旅",
]);
// prettier-ignore
sheet("yue", 3, [
  "", "", "广州市政厅",
  "粤军第一师", "海珠桥", "粤军回师",
]);
// prettier-ignore
sheet("iron", 2, [
  "", "",
  "第四军", "汀泗桥之战",
]);
// prettier-ignore
sheet("newgui", 3, [
  "", "", "广西省政府",
  "第七军", "广西大学", "龙潭之战",
]);
function art(n: string, extra = "") {
  const tile = scenes.get(n);
  if (tile) return sprite(...tile, extra);
  const site = cards.get(n)?.site;
  if (site != null)
    return sprite(
      "sites" + "abcd"[Math.floor(site / 16)],
      site % 16,
      4,
      4,
      extra,
    );
  const portrait = portraits[n];
  if (portrait)
    return sprite(
      portrait.sheet,
      portrait.tile,
      portrait.columns,
      2,
      "illustration " + extra,
      extra === "titled" ? legendTitle(n) : "",
    );
  return sprite("cards", 13, 4, 4, extra);
}
// Search and accessibility use plain text, never HTML or CSS class names.
function description(n: string) {
  const c = cards.get(n);
  const f = decks.findIndex((d) => d.name === n);
  if (f >= 0)
    return tr("主动") + " · " + tr(skills[f]) + " · " + tr(skillText[f]);
  const text = c?.land ? groundText(c) : c?.rule || effects[n] || "";
  const a = c?.ability,
    alt = c?.alternative;
  return (
    [
      ...(c?.keywords ?? []).map(tr),
      ...(organization(n)?.powers.map((s) => tr(s.name) + " " + tr(s.text)) ??
        []),
      tr(text),
      ...(a
        ? [
            tr("主动"),
            tr(a.name),
            feeText(a.fee ?? ""),
            cityRuleText(a),
            tr(a.limit ?? ""),
          ]
        : []),
      ...(alt ? [tr(modeName(alt.kind)), feeText(alt.fee), tr(alt.text)] : []),
    ]
      .filter(Boolean)
      .join(" ") || tr("单位")
  );
}
function activeRule(name: string, text: string, limit = "", fee = "") {
  return `<p class="active-rule"><b>${icon("shine")}${tr("主动")} · ${tr(name)}${cost(fee)}</b>${ruleIcons(text)}${limit ? `<small>${tr(limit)}</small>` : ""}</p>`;
}
function cardRules(n: string, unit?: Unit, legendArmy = false) {
  const c = cards.get(n);
  const f = decks.findIndex((d) => d.name === n);
  if (f >= 0) return activeRule(skills[f], skillText[f], "每局限一次");
  if (c?.land) return production(c) + citySkill(c);
  const org = organization(n);
  if (org)
    return `<p>${ruleIcons(effects[n])}</p>${printedPowers(org)}<small>${tr("每个己方回合限一次 · 影响力归零时解散")}</small>`;
  const rule =
      legendArmy && c
        ? tr(c.rule).replace(/^(?:军队。?|軍隊。?|Army\.?\s*)/, "")
        : c?.rule || effects[n],
    a = c?.ability,
    alt = c?.alternative;
  return (
    keywordRow(unit?.keywords ?? c?.keywords ?? [], false, unit) +
      (rule ? `<p>${ruleIcons(rule)}</p>` : "") +
      (a
        ? activeRule(
            a.name,
            language ? tr(a.text) : a.text + "。",
            a.limit,
            a.fee,
          )
        : "") +
      (alt
        ? `<p class="active-rule alternate"><b>${badge(modeName(alt.kind))} ${cost(alt.fee)}</b>${alt.kind === "prepare" ? "" : ruleIcons(alt.text) + (language ? "" : "。")}</p>`
        : "") || `<p>${tr("单位")}</p>`
  );
}
function category(n: string) {
  const c = cards.get(n);
  if (c?.land) return "地牌";
  if (n in archive.tokens) return "衍生单位";
  if (decks.some((d) => d.name === n)) return "派系";
  if (c?.kind) return c.kind;
  if (c?.max === 1) return "传奇";
  if (c?.atk) return "单位";
  if (decks.some((d) => d.org === n)) return "组织";
  if (["穿插突击", "严明军纪", "撤军"].includes(n)) return "即时";
  return "事件";
}
const $ = (id: string) => document.getElementById(id)!;
const app = $("app"),
  dialog = $("modal") as HTMLDialogElement;
let selected = 0,
  foe = -1,
  menu = true,
  g: State,
  save: Save | null,
  lesson: number | null = null,
  timer = 0,
  messageTimer = 0;
const matchVersion = 12;
const key = "roc-match-v" + matchVersion;
// A player's saved list is the first choice for its own faction. Switching
// between theme decks never changes a saved list or a different faction.
const rosters = decks.map((_, f) => f);
const opponents = decks.flatMap((d, f) => [
  { f, id: f, name: d.name },
  ...d.variants.map((v) => ({ f, id: v.id, name: d.name + " · " + v.name })),
]);
function loadout(f: number) {
  return decks[f].variants.find((v) => v.id === rosters[f]);
}
function randomOpponent(f: number, seed: number) {
  const choices = opponents.filter((d) => d.f !== f);
  return choices[seed % choices.length].id;
}
function load<T>(key: string): T | null {
  try {
    return JSON.parse(localStorage.getItem(key) || "null");
  } catch {
    return null;
  }
}
// A finished match writes null. Never resurrect an older game then.
function previousMatch() {
  try {
    for (let version = matchVersion; version >= 5; version--) {
      const slot = "roc-match-v" + version;
      if (localStorage.getItem(slot) === null) continue;
      const match = load<Save>(slot);
      // Presets list home factions first, then variants. Keep each opponent
      // from before the two new home factions were inserted.
      if (match && version < 8 && match.enemy >= 9) match.enemy += 2;
      return { version, match };
    }
  } catch {
    /* Private browsing may prohibit storage. */
  }
  return { version: matchVersion, match: null };
}
const previous = previousMatch();
let saved = previous.match;
function store(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    toast("当前浏览器禁止存档，本局仅在内存中保留");
  }
}
function toast(s: string) {
  $("toast").textContent = tr(s);
  clearTimeout(messageTimer);
  messageTimer = window.setTimeout(() => ($("toast").textContent = ""), 2800);
}
const btn = (id: string, text: string, cls = "", disabled = false, card = "") =>
  '<button type="button" data-do="' +
  id +
  '" class="' +
  cls +
  '" ' +
  (card ? 'data-print="' + card + '" ' : "") +
  (disabled ? "disabled" : "") +
  ">" +
  tr(text) +
  "</button>";
function modal(title: string, body: string, wide = false) {
  dialog.className = wide ? "wide" : "";
  dialog.innerHTML =
    '<div class="top"><h2 id="modalTitle">' +
    tr(title) +
    "</h2>" +
    btn("close", "关闭", "ghost") +
    "</div>" +
    body;
  if (!dialog.open) dialog.showModal();
}
function header() {
  $("home").innerHTML = tr("民国风云") + "<span>" + tr("逐鹿") + "</span>";
  $("home").setAttribute("aria-label", tr("民国风云，返回主菜单"));
  const audioTitle = tr(sounds.enabled ? "关闭音效" : "开启音效");
  const item = (
    id: string,
    symbol: Parameters<typeof icon>[0],
    key: string,
  ) => {
    const label = tr(key);
    return `<button type="button" data-do="${id}" aria-label="${label}" title="${label}">${icon(symbol)}<span>${label}</span></button>`;
  };
  $("nav").innerHTML =
    `<button data-do="sound" aria-label="${audioTitle}" title="${audioTitle}">${icon(sounds.enabled ? "sound" : "muted")}</button>` +
    (menu
      ? item("album", "cards", "图鉴") + item("exercises", "flag", "战斗演练")
      : item("log", "history", "战报")) +
    item("help", "book", "规则") +
    (menu ? "" : item("lobby", "menu", "主菜单"));
}
function deckFor(f: number) {
  const d = decks[f];
  const variant = loadout(f);
  if (variant) return variant.counts.slice();
  const old = load<number[]>("roc-pool-v3-" + f);
  const named =
    load<Record<string, number>>("roc-pool-v4-" + f) ??
    (Array.isArray(old) ? oldDeck(f, old) : undefined);
  if (named) {
    const counts = d.cards.map((c) => named[c.name] ?? 0);
    if (
      counts.every(
        (n, i) => Number.isInteger(n) && n >= 0 && n <= d.cards[i].max,
      ) &&
      counts.reduce((a, b) => a + b, 0) === 40 &&
      legendCount(d, counts) <= 3
    )
      return counts;
  }
  return d.cards.map((c) => c.n);
}
function legendCount(d: Faction, counts: number[]) {
  return d.cards.reduce(
    (s, c, i) => s + (!c.land && c.max === 1 ? counts[i] : 0),
    0,
  );
}
function colors(f: number) {
  const counts = deckFor(f);
  return [..."白红蓝绿黑"]
    .filter((v) =>
      decks[f].cards.some((c, i) => !c.land && counts[i] && c.cost.includes(v)),
    )
    .join("");
}
function factionInfo() {
  return dossier(selected);
}
function lobby() {
  cancelDrag();
  $("fx").replaceChildren();
  clearTimeout(timer);
  menu = true;
  lesson = null;
  dialog.close();
  header();
  app.innerHTML =
    '<section class="lobby"><div class="eyebrow">' +
    tr("人机对战") +
    "</div><h1>" +
    tr("选择你的派系") +
    '</h1><div class="factions">' +
    decks
      .map(
        (d, f) =>
          '<button class="deck" aria-pressed="' +
          (f === selected) +
          '" data-do="choose:' +
          f +
          '">' +
          portrait(f, "face") +
          '<span class="tick">' +
          icon("check") +
          '</span><span class="info"><span class="style">' +
          tr(loadout(f)?.name ?? archetypes[f]) +
          '</span><span class="title">' +
          '<span class="faction-name">' +
          tr(d.name) +
          "</span>" +
          cost(colors(f)) +
          '</span><span class="desc">' +
          tr(loadout(f)?.summary ?? bios[f]) +
          "</span></span></button>",
      )
      .join("") +
    '</div><div id="factionInfo" aria-live="polite">' +
    factionInfo() +
    '</div><div class="actions">' +
    btn("edit", icon("cards") + tr("编辑牌组")) +
    `<label>${tr("对手")} <select aria-label="${tr("选择电脑对手")}" id="foe">` +
    [{ id: -1, name: "随机对手" }, ...opponents]
      .map(
        ({ id, name }) =>
          `<option value="${id}" ${foe === id ? "selected" : ""}>${eventText(name)}</option>`,
      )
      .join("") +
    "</select></label>" +
    btn("start", tr("开始对局") + " " + icon("arrow"), "primary") +
    '</div><div class="sub">' +
    (saved
      ? btn(
          "resume",
          icon("history") + tr("继续上局") + " · " + tr(decks[saved.f].name),
          "ghost",
        )
      : tr("40 张牌　·　20 点统治力　·　归零即败")) +
    "</div></section>";
  $("foe").onchange = (e) => {
    foe = Number((e.target as HTMLSelectElement).value);
  };
}
let editing: number[] = [];
function shortages(d: Faction) {
  const supplied = new Set<string>(),
    needed = new Set<string>();
  d.cards.forEach((c, i) => {
    if (editing[i])
      for (const symbol of c.cost)
        if (!/[0-9]/.test(symbol)) (c.land ? supplied : needed).add(symbol);
  });
  const missing = [...needed].filter((v) => !supplied.has(v));
  return missing.length
    ? fmt("地牌缺少 {0}，须靠财富补足。", cost(missing.join("")))
    : "";
}
const filters = [
  "已选",
  "非地牌",
  "城市地牌",
  "白",
  "蓝",
  "黑",
  "红",
  "绿",
  "多色",
  "传奇",
];
let filter = 0,
  buildTerm = "";
function matchesFilter(c: Card, i: number) {
  if (buildTerm) return matchesCard(c.name, buildTerm);
  if (filter === 0) return editing[i] > 0;
  if (filter === 1) return !c.land;
  if (filters[filter] === "传奇") return category(c.name) === "传奇";
  return (
    c.land &&
    (filter === 2 ||
      (filter === 8 ? c.cost.length > 1 : c.cost.includes(filters[filter])))
  );
}
function editor() {
  const d = decks[selected],
    legends = legendCount(d, editing),
    n = editing.reduce((a, b) => a + b, 0);
  const pos = dialog.open ? dialog.scrollTop : 0;
  modal(
    tr(d.name) + "　" + n + " / 40",
    `<p>${tr("每座城市限 1 张。传奇最多 3 位，每人限 1 张。点牌名查看能力和背景。")}<br>` +
      tr(skills[selected]) +
      " · " +
      ruleIcons(skillText[selected]) +
      '</p><div class="filters">' +
      filters
        .map((label, i) =>
          btn(
            "filter:" + i,
            /^[白蓝黑红绿]$/.test(label) ? cost(label) : label,
            filter === i ? "chosen" : "",
          ),
        )
        .join("") +
      `<input type="search" id="buildSearch" placeholder="${tr("搜牌名、称号、地标、技能")}" aria-label="${tr("在本派牌池搜索牌名、称号、地标或技能")}" autocomplete="off"></div>` +
      '<div class="editor" id="buildCards"></div>' +
      '<div class="editorBottom"><small>' +
      fmt(
        "城市 {0} 座　传奇 {1} / 3",
        d.cards.reduce((sum, c, i) => sum + (c.land ? editing[i] : 0), 0),
        legends,
      ) +
      "　" +
      shortages(d) +
      '</small><div class="actions">' +
      (d.variants.length
        ? `<select id="template" aria-label="${tr("套用预组")}"><option value="" selected disabled>${tr("套用预组")}</option>
        <option value="${selected}">${tr(archetypes[selected])}</option>
        ${d.variants.map((v) => `<option value="${v.id}">${tr(v.name)}</option>`).join("")}</select>`
        : btn("defaults", "恢复预组")) +
      btn(
        "saveDeck",
        n === 40 ? "保存牌组" : "需要 40 张",
        "primary",
        n !== 40 || legends > 3,
      ) +
      "</div></div>",
    true,
  );
  const template = dialog.querySelector<HTMLSelectElement>("#template");
  if (template)
    template.onchange = () => {
      const v = d.variants.find((v) => v.id === Number(template.value));
      editing = v ? v.counts.slice() : d.cards.map((c) => c.n);
      buildTerm = "";
      filter = 0;
      editor();
    };
  const input = $("buildSearch") as HTMLInputElement;
  input.value = buildTerm;
  const showCards = () => {
    dialog
      .querySelectorAll(".filters button")
      .forEach((b, i) =>
        b.classList.toggle("chosen", !buildTerm && filter === i),
      );
    $("buildCards").innerHTML =
      d.cards
        .map((c, i) =>
          !matchesFilter(c, i)
            ? ""
            : '<div class="edit"><button type="button" class="read-card" data-do="album:' +
              c.name +
              `" title="${tr("查看卡牌与背景")}">` +
              art(c.name) +
              "<b>" +
              tr(c.name) +
              " " +
              cardSymbols(c) +
              "<small>" +
              tr(category(c.name)) +
              (c.affiliation ? " · " + eventText(c.affiliation) : "") +
              (c.atk ? " " + c.atk + "/" + c.hp : "") +
              (c.land && c.cost.length > 1 ? " · " + tr("横置登场") : "") +
              editRules(c) +
              "</small></b></button>" +
              btn("less:" + i, "−", "", editing[i] === 0) +
              '<span class="num">' +
              editing[i] +
              "</span>" +
              btn(
                "more:" + i,
                "+",
                "",
                editing[i] >= c.max || (!c.land && c.max === 1 && legends >= 3),
              ) +
              "</div>",
        )
        .join("") || `<p>${tr("本派牌池中没有匹配的牌。")}</p>`;
  };
  input.oninput = () => {
    buildTerm = input.value.trim();
    showCards();
    dialog.scrollTop = 0;
  };
  showCards();
  dialog.scrollTop = pos;
}
const wealthTip =
  "1 枚财富能支付任意颜色的 1 点费用，也能支付 1 点通用费用。发动领袖技能时可以选择花多少财富。剩余财富会留到下一回合。";
function wealthRules() {
  return (
    "<p>" +
    tr(wealthTip) +
    "</p>" +
    "<p>" +
    fmt(
      "例如《撤军》需要 {0}。若只有一座产 {1} 的城市和 1 枚财富，城市支付 {2}，财富补上 {3}。",
      cost("1蓝"),
      cost("红"),
      cost("1"),
      cost("蓝"),
    ) +
    "</p>" +
    "<h3>" +
    tr("什么时候会花掉") +
    "</h3>" +
    "<p>" +
    tr(
      "出牌时系统先用对应颜色的地牌，缺色时用财富补足。通用费用通常先用地牌。《上海总商会》在场时，通用费用优先用财富支付。",
    ) +
    "</p>" +
    "<p>" +
    tr(
      "己方回合里，每花 1 枚财富，场上的《上海总商会》就增加 1 点影响力，每回合靠花费财富最多增加 2 点。组织技能的 ＋1 另计。对方回合花费财富不会增加影响力。",
    ) +
    "</p>" +
    "<p>" +
    fmt(
      "发动领袖技能时可自由选择财富用量。例如孙文的「号召革命」要 {0}，能用三座城市（至少一座产红）、两座城市和一枚财富，也可以只花三枚财富。",
      cost("2红"),
    ) +
    "</p>" +
    "<h3>" +
    tr("怎样获得") +
    "</h3>" +
    "<p>" +
    tr(
      "横置《上海商人》筹款、打出《筑路工程师》或发动江浙商帮的「拆借」都能获得财富。上海的「外滩押汇」能用 1 点统治力换 2 枚财富。陈济棠在场时，每次发动城市能力还会多得 1 枚。",
    ) +
    "</p>" +
    "<p>" +
    tr(
      "有些技能的效果取决于如何支付。宋子文的「中央银行」全用城市支付能积攒 3 枚财富，花费至少 1 枚财富则改为抽牌。",
    ) +
    "</p>"
  );
}

function help() {
  const license =
    '<a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noopener noreferrer">CC BY 4.0</a>';
  modal(
    "对战规则",
    btn(
      "motion",
      motionOn()
        ? "减少动态效果"
        : reducedMotion.matches
          ? "已跟随系统减少动态效果"
          : "开启动效",
      "",
      reducedMotion.matches,
    ) +
      "<h3>" +
      tr("如何取胜") +
      "</h3>" +
      "<p>" +
      tr(
        "双方各有 20 点统治力。让对方统治力降到 0 即获胜。牌库抽空后，每次需要抽牌却无牌可抽时，依次失去 1、2、3… 点统治力。",
      ) +
      "</p>" +
      "<h3>" +
      tr("组织与影响力") +
      "</h3>" +
      "<p>" +
      tr(
        "组织以 1 点影响力登场，可被进攻。每个组织在己方两个主阶段共用一次发动机会，登场回合也能用。点组织，选择技能，再确认发动。加点技能积蓄影响力，消耗技能以影响力支付，无需横置城市或花费财富。",
      ) +
      "</p>" +
      "<p>" +
      tr(
        "每个己方回合，按牌面条件自然增长至多 2 点。＋1 技能单独计算。首次到 2 点有奖励，达到 4 点开启常驻效果，跌破 4 点失效。8 点是上限。影响力降到 0 时组织解散，技能仍会结算。再次打出同名牌视为新组织。可以先试主菜单的「组织演练」。",
      ) +
      "</p>" +
      "<h3>" +
      tr("出牌与资源") +
      "</h3>" +
      `<div class="resource-key">${[..."白蓝黑红绿"].map((c) => `<span>${cost(c)} ${tr(c)}</span>`).join("")}</div>` +
      "<p>" +
      fmt(
        "每个彩色符号代表 1 点对应颜色的资源。数字可用任意颜色支付。出牌费用 {0} 共需 2 点，其中至少 1 点是 {1}。",
        cost("1蓝"),
        cost("蓝"),
      ) +
      "</p>" +
      "<p>" +
      fmt(
        "开局可换任意张一次。每回合可放一张地，每副牌同一座城市限 1 张。单色地可立即使用，多色地通常横置登场。多色地的符号表示可选颜色，如广州可产 {0}，每次只能选一种，产 1 点。",
        cityColors(cards.get("广州")!, true),
      ) +
      "</p>" +
      "<p>" +
      tr(
        "系统自动横置地牌付费。同色城市中，优先横置本局已经发动过能力的城市。每局有一次派系行动。",
      ) +
      "</p>" +
      keywordGuide() +
      "<h3>" +
      tr("发展路线") +
      "</h3>" +
      "<p>" +
      tr(
        "每派有三条路线。部署第三座城市时可选定一条，立即得到定策收益。也可关闭稍后选择。路线双方可见，本局不能更换。拥有五座城市后，每个己方回合可施行一次路线行动。点派系名下方的路线查看进度和条件。要求跳过进攻时，点「部署进攻」，不指定攻击者，再点「跳过进攻」。派系行动仍可另外使用一次。",
      ) +
      "</p>" +
      "<h3>" +
      tr("领袖演练") +
      "</h3>" +
      "<p>" +
      tr(
        "选好派系后，点「领袖演练」直接接手一局该派的中盘。领袖已在场，城市和财富可用。演练使用预组，不覆盖普通对局的存档。",
      ) +
      "</p>" +
      "<h3>" +
      tr("主动技能") +
      "</h3>" +
      "<p>" +
      fmt(
        "{0} 标出的技能由你选择发动。点按场上的单位、城市或派系行动即可查看条件和目标。",
        icon("shine"),
      ) +
      "</p>" +
      "<p>" +
      tr(
        "在己方主阶段点亮起的领袖，选择横置几座城市、消耗几枚财富，确认后发动。领袖刚登场也能用，同名付费技能每个己方回合一次，战前和战后共用次数。要横置自身的单位须等到下个己方回合。召来的部队可以阻挡，除非有迅捷，否则不能立刻进攻。衍生单位被《撤军》移回时直接消失。",
      ) +
      "</p>" +
      "<h3>" +
      tr("动员、筹备与增援") +
      "</h3>" +
      "<p>" +
      tr(
        "动员会根据场面降低费用，手牌显示实付费用。筹备时先付较少资源，第二个己方回合开始时自动完成，不再扣费。每人同时只能筹备一张。增援可以多付资源，额外获得牌面上的效果。费用均为总价。",
      ) +
      "</p>" +
      "<h3>" +
      tr("城市能力") +
      "</h3>" +
      "<p>" +
      tr(
        "64 座城市各有一项专属能力。在己方主阶段，点带星光的城市，横置并发动能力。通常每回合可发动一座，每座整局一次。陈炯明在场时可发动两座不同的城市。用「民选县长」选定的城市盖有「自治」印，能力每个己方回合可用一次，陈炯明离场后仍保留。打勾表示次数已用，重置后仍可产色。已横置的地要重置后才能发动能力。",
      ) +
      "</p>" +
      "<h3>" +
      tr("卡牌图鉴") +
      "</h3>" +
      "<p>" +
      tr(
        "点按卡牌查看规则与背景。传奇人物的竖签写有别称或代表性职衔。可按牌名、称号、诗句或出处搜索，按左右键或滑动牌面翻页。「文学」摘录诗词、散文和楹联，「史事」根据史料简述人物与事件，「原文」节选书信、演说或文献。引文按简体字排印。点按出处可查阅原文。",
      ) +
      "</p>" +
      btn("album", icon("cards") + tr("打开图鉴")) +
      "<h3>" +
      tr("财富怎么用") +
      "</h3>" +
      wealthRules() +
      "<h3>" +
      tr("进攻与阻挡") +
      "</h3>" +
      "<p>" +
      tr(
        "亮起的手牌可拖到战场使用，暗牌可点按查看原因。指定目标的牌请直接拖到高亮单位。悬停可预览将横置的地牌。拖回手牌或按 Esc 取消。新单位要等一回合才能攻击，迅捷除外。新桂系擅长合攻。至少两支军队进攻同一目标才算合攻，分攻政权和组织要分别计数。更改目标可预览加成，确认后即使有人撤离也保留本回合的加成。可将己方单位拖到对方头像或组织发起进攻，防守时可把多支部队拖到同一进攻者，也可点进攻者勾选阻挡者。每个阻挡者只能挡一路，可改挡或取消。进攻时单位会横置，有警戒的单位除外。已横置的单位不能阻挡。单位累计受到的伤害达到防御时阵亡。",
      ) +
      "</p>" +
      "<h3>" +
      tr("空军、防空与守军") +
      "</h3><p>" +
      tr(
        "空军只能被空军或防空单位阻挡，也能阻挡地面单位。卫戍营和两种炮队都有防空。守军不能进攻。己方有组织时，地方民团失去守军。「八桂出师」也能让它本回合出战。",
      ) +
      "</p><h3>" +
      tr("即时回应与分配伤害") +
      "</h3>" +
      "<p>" +
      tr(
        "完成阻挡后可以出即时牌，后出的牌先结算。双方没有可用牌时自动跳过。即使所有阻挡者都被撤回，进攻者仍算被阻挡。",
      ) +
      "</p><p>" +
      tr(
        "《严明军纪》让一个己方单位本回合获得保护。它免受所有伤害，仍照常造成伤害。对方的即时牌不能指定它，已经指定它的《撤军》也会失效。保护不改变铁蹄所需分配的点数。",
      ) +
      "</p><p>" +
      tr(
        "参战单位有先攻或连击时，先由它们交战。移除阵亡单位，再由存活的普通单位和连击单位交战。每次分伤各算一次，两次之间不能再出牌。掠夺让己方同时恢复等同于实际造成伤害的统治力。",
      ) +
      "</p><p>" +
      tr(
        "回应结束后，进攻方按每支部队的力量分配伤害。同一阶段的伤害同时结算，分到 0 点的阻挡者也能反击。铁蹄可以把多余伤害分给原目标，但每个在场的阻挡者都要先分到致命伤害。阻挡者全部离场时，铁蹄的全部伤害打到原目标。",
      ) +
      "</p>" +
      "<h3>" +
      tr("美术来源") +
      "</h3>" +
      "<p>" +
      tr(
        "卡牌插画由 AI 生成。传奇人物参考历史照片绘制，背景为场景演绎。图鉴中点插画可放大并对照原照。照片来自维基共享资源和美国国会图书馆，点姓名查看原件。",
      ) +
      portraitCredits() +
      "</p>" +
      "<p>" +
      fmt(
        "徐树铮像由 Georges Chevalier 于 1925 年拍摄，藏于阿尔贝·卡恩博物馆。原文件按 {0} 许可使用，插画参考原照重新绘制。",
        license,
      ) +
      "</p>",
  );
}
function start(resume: boolean) {
  const seed = crypto.getRandomValues(new Uint32Array(1))[0];
  const next: Save = resume
    ? { ...saved!, actions: [] }
    : {
        f: selected,
        enemy: foe < 0 ? randomOpponent(selected, seed) : foe,
        seed,
        cards: deckFor(selected),
        actions: [],
      };
  try {
    engine.clear();
    next.cards.forEach((n, k) => engine.copies(next.f, k, n));
    g = read(engine.start(next.f, next.enemy, next.seed));
    if (resume) {
      const version =
        saved === previous.match ? previous.version : matchVersion;
      // Old combat steps and legal targets affect the recorded move indices.
      const segments = ([8, 9, 10, 11] as const).map((rules) => {
        const field = `v${rules}Actions` as const;
        const end =
          version <= rules ? saved!.actions.length : (saved![field] ?? 0);
        return { rules, field, end };
      });
      let current = matchVersion;
      for (const [n, action] of saved!.actions.entries()) {
        const rules = segments.find((s) => n < s.end)?.rules ?? matchVersion;
        if (rules !== current) {
          g = read(engine.replay_rules(rules));
          current = rules;
        }
        // 陈炯明 was already in the old pool, but did not yet have a
        // paid action. Re-index only the old moves in a legacy replay.
        let index = action;
        if (version < 8) {
          const old = g.moves.filter(
            (m) =>
              m.k !== "activate" ||
              !g.p[g.actor].units.some(
                (u) => u.id === m.a && u.name === "陈炯明",
              ),
          );
          index = g.moves.indexOf(old[action]);
        }
        next.actions.push(index);
        g = read(engine.step(index));
        // Previously a single blocker always took lethal and all overflow
        // went to the objective. Replay that exact default in old matches.
        if (version === 5 && g.phase === "Assign") {
          next.actions.push(g.best);
          g = read(engine.step(g.best));
        }
        for (const { field, end } of segments)
          if (n + 1 === end) next[field] = next.actions.length;
      }
      if (current !== matchVersion) g = read(engine.replay_rules(matchVersion));
    }
  } catch {
    toast("无法读取牌组或存档，请恢复预组后开始");
    return;
  }
  lesson = null;
  save = next;
  menu = false;
  dialog.close();
  header();
  board();
  if (!resume) {
    sounds.play("deal");
    if (motionOn())
      app.querySelectorAll(".gamecard").forEach((el, i) => {
        el.animate(
          [
            { transform: "translateY(40px) rotate(4deg)", opacity: 0 },
            { transform: "none", opacity: 1 },
          ],
          { duration: 260, delay: i * 48, fill: "backwards" },
        );
      });
  }
}
function advance(index: number, origin?: Point) {
  if (menu || !g.moves[index] || g.winner !== 2) return;
  const before = g,
    move = g.moves[index];
  if (!origin && before.actor === 0 && isCast(move)) {
    origin = center(app.querySelector('[data-do="card:' + move.a + '"]')!);
  }
  if (move.k === "activate" || move.k === "suppress") {
    origin = center(app.querySelector('[data-do="unit:' + move.a + '"]')!);
  }
  save?.actions.push(index);
  g = read(engine.step(index));
  if (
    before.phase === "Assign" &&
    g.phase === "Assign" &&
    move.k !== "damage"
  ) {
    if (save) store(key, save);
    damagePanel();
    return;
  }
  if (move.k !== "guard" || !dialog.querySelector(".guard-list"))
    dialog.close();
  board({ before, move, origin });
}
const phaseNames: Record<string, string> = {
  Mulligan: "起手换牌",
  Main: "第一主阶段",
  Attack: "宣告进攻",
  Block: "选择阻挡",
  Assign: "分配伤害",
  React: "即时回应",
  Second: "第二主阶段",
  Discard: "弃置手牌",
};
const hints: Record<string, string> = {
  Mulligan: "点选换牌，长按或右键看牌。建议留 2–3 张地。",
  Main: "拖亮起的手牌到战场，或点按查看。",
  Attack: "拖动单位到敌方政权或组织。",
  Block: "点进攻者选阻挡者，或拖多支部队合挡。",
  Assign: "分完伤害后，结算本阶段的交战。",
  React: "将即时牌拖到目标单位，或让对方行动。",
  Second: "继续出牌，或留资源应对敌方。",
  Discard: "点击一张手牌弃置。",
};
function available(kind: string, a?: number) {
  return g.actor === 0 && g.winner === 2
    ? g.moves.filter((m) => m.k === kind && (a === undefined || m.a === a))
    : [];
}
function skillHint(p: Player) {
  if (p.pending === "分进合击")
    return "将至少两支军队派往同一目标，确认进攻时生效。";
  if (p.pending) return "等待本回合的下一张对应牌。";
  if (p.skill) return "本局已用。";
  if (p.f === 9 && !p.lands.some(([, tapped]) => tapped))
    return "先横置一座城市来支付费用或发动城市能力。";
  if (p.f === 10) return "战前主阶段需要两支可进攻的军队。";
  return "请在己方主阶段满足发动条件。";
}
function attackHint(p: Player) {
  if (!available("aim").length && p.units.some((u) => u.keywords.includes("守军")))
    return "守军不能进攻。";
  if (p.f !== 10 && !p.units.some((u) => u.name === "第七军"))
    return hints.Attack;
  const armies = p.units.filter((u) => u.army && u.aim);
  if (armies.some((u) => armies.some((v) => u !== v && v.aim === u.aim)))
    return "已形成合攻，力量已计入加成。";
  return "两支军队进攻同一目标可合攻。";
}
function command(m: Move, label = eventText(m.label), cls = "") {
  return btn("do:" + g.moves.indexOf(m), label, cls);
}
function shown(n: string) {
  const c = cards.get(n) ?? archive.tokens[n];
  return c?.atk ? "" + c.atk + "/" + c.hp : "";
}
function resources(side: number, detailed = false) {
  const p = g.p[side];
  const free = p.lands.filter((l) => !l[1]);
  const balance = icon("coin") + tr("财富") + " " + p.gold;
  return (
    `<span class="meta"><span title="${tr("可用地牌 / 地牌总数")}">${tr("地")} ` +
    free.length +
    "/" +
    p.lands.length +
    "</span>" +
    (detailed
      ? `<span class="sources">${free.map(([n]) => cityColors(cards.get(n)!)).join("")}</span>`
      : "") +
    (detailed
      ? '<span class="wealth">' + balance + "</span>"
      : `<button type="button" class="wealth" data-do="wealth:${side}" title="${tr(wealthTip)}" aria-label="${fmt(side ? "对方财富 {0} 枚，查看用途" : "我方财富 {0} 枚，查看用途", p.gold)}">${balance}</button>`) +
    "</span>"
  );
}
function wealthPanel(side: number) {
  const p = g.p[side];
  const examples =
    side === 0
      ? p.hand.flatMap((name, i) => {
          const amount = p.payments[i]?.gold;
          return amount && available("play", i).length
            ? [fmt("《{0}》需用 {1} 枚财富", tr(name), amount)]
            : [];
        })
      : [];
  if (side === 0) {
    for (const u of p.units) {
      const moves = paidMoves(u.id);
      const min = moves[0]?.payment?.gold,
        max = moves.at(-1)?.payment?.gold;
      if (max)
        examples.push(
          tr(u.name) +
            " · " +
            tr(cards.get(u.name)!.ability!.name) +
            " · " +
            (min === max
              ? fmt("需用 {0} 枚财富", max)
              : fmt("可用 {0} 至 {1} 枚财富", min ?? 0, max)),
        );
    }
    for (const m of [...available("prepare"), ...available("reinforce")]) {
      if (m.payment?.gold)
        examples.push(
          fmt(
            "{0}《{1}》需用 {2} 枚财富",
            tr(modeName(m.k)),
            tr(p.hand[m.a]),
            m.payment.gold,
          ),
        );
    }
  }
  modal(
    fmt(side ? "对方财富 · {0} 枚" : "我方财富 · {0} 枚", p.gold),
    (examples.length
      ? `<div class="wealth-preview"><b>${tr("当前可以使用财富的行动")}</b><br>` +
        [...new Set(examples)].join("<br>") +
        "</div>"
      : "") + wealthRules(),
  );
}
function info(i: number) {
  const p = g.p[i],
    d = decks[p.f];
  return (
    '<div class="side ' +
    (i ? "rival" : "mine") +
    '"><div class="leader">' +
    portrait(p.f, "avatar") +
    '<div class="banner"><h3><small>' +
    tr(i ? "电脑" : "我方") +
    "</small>" +
    "<span>" +
    tr(d.name) +
    "</span>" +
    "</h3>" +
    strategyButton(i) +
    `</div><strong class="life" title="${tr("统治力")}">` +
    icon("shield") +
    `<span><small>${tr("统治力")}</small>` +
    p.life +
    "</span></strong></div>" +
    landRow(p, i) +
    '<div class="chips">' +
    projectChip(i) +
    (p.pending
      ? '<span class="armed">' + fmt("{0}待触发", tr(p.pending)) + "</span>"
      : "") +
    orgChip(i) +
    [...new Set(p.assets)]
      .map((n) =>
        btn(
          "asset:" + n,
          tr(n) + " ×" + p.assets.filter((x) => x === n).length,
          "",
          false,
          n,
        ),
      )
      .join("") +
    "</div>" +
    '<div class="status">' +
    resources(i) +
    "<small>" +
    fmt("手牌 {0}　牌库 {1}", p.size, p.pile) +
    (!p.pile
      ? `<span class="empty-pile">${fmt("再抽 −{0} 统治力", p.fatigue + 1)}</span>`
      : "") +
    "</small></div></div>"
  );
}
function troops(i: number) {
  const p = g.p[i],
    enemy = g.p[1 - i];
  return (
    '<div class="lineup ' +
    (i ? "rival" : "mine") +
    '">' +
    (p.units.length
      ? p.units
          .map((u) => {
            const blockedBy = guardsOf(u, enemy).length,
              guards = enemy.units.find((v) => v.id === u.guard);
            const movable = i === 0 && unitOrders(u.id).length > 0;
            const skill = i === 0 && skillReady(u);
            const can = skill || movable;
            const target = tr(u.aim === 2 ? "组织" : "政权");
            const label = u.aim
              ? blockedBy
                ? fmt("{0}·{1}挡", target, blockedBy)
                : u.blocked
                  ? fmt("{0}·已挡", target)
                  : fmt("攻{0}", target)
              : guards
                ? tr("阻挡") + " #" + guards.id
                : tr(
                    u.tap
                      ? "横置"
                      : u.keywords.includes("守军")
                        ? "守军"
                        : u.fresh
                          ? "新兵"
                          : "就绪",
                  );
            return btn(
              "unit:" + u.id,
              art(u.name, "titled") +
                keywordRow(u.keywords, true, u) +
                '<span class="unit-tag">' +
                (skill ? skillBadge(u) : "#" + u.id + " " + label) +
                '</span><span class="uname">' +
                "<span>" +
                tr(u.name) +
                "</span>" +
                " <b>" +
                u.atk +
                "/" +
                u.hp +
                "</b></span>",
              "unit " +
                (skill ? "armed-unit " : "") +
                (u.aim || guards ? "attacking " : can ? "ready " : "") +
                (movable ? "draggable " : "") +
                (i === 0 &&
                !can &&
                !u.aim &&
                !guards &&
                (g.phase === "Attack" || g.phase === "Block") &&
                g.actor === 0
                  ? "inactive "
                  : "") +
                (u.tap && !u.aim ? "spent" : ""),
              false,
              u.name,
            );
          })
          .join("")
      : `<small>${tr("暂无单位")}</small>`) +
    "</div>"
  );
}
function cardBody(n: string, index: number) {
  const c = cards.get(n);
  return (
    art(n, "titled") +
    '<span class="card-title">' +
    tr(n) +
    '</span><span class="type">' +
    tr(c?.land && c.cost.length > 1 ? "横置登场" : category(n)) +
    " " +
    (c ? handPrice(c, index) : "") +
    "<b>" +
    shown(n) +
    '</b></span><span class="text"><span>' +
    (c ? compactRule(c, index) : description(n)) +
    "</span></span>"
  );
}
function unitOrders(id: number) {
  return [...available("aim", id), ...available("guard", id)].filter(
    (m) => m.b !== 0,
  );
}
function cardMoves(index: number) {
  if (g.phase === "Mulligan") return available("swap", index);
  if (g.phase === "Discard") return available("discard", index);
  return [
    ...available("play", index),
    ...available("prepare", index),
    ...available("reinforce", index),
  ];
}
function unavailableReason(index: number) {
  return tr(unavailableKey(index));
}
function unavailableKey(index: number) {
  const p = g.p[0],
    n = p.hand[index];
  if (g.winner !== 2) return "对局已结束";
  if (g.actor !== 0) return "等待对方完成行动";
  if (g.phase === "Attack" || g.phase === "Block" || g.phase === "Assign")
    return "先完成攻防部署";
  if (g.phase === "React" && category(n) !== "即时") return "当前只能用即时牌";
  if (cards.get(n)?.land && p.placed) return "本回合已部署地牌";
  if (decks[p.f].org === n && p.org) return "场上已有同名组织";
  if (["穿插突击", "严明军纪"].includes(n) && g.phase !== "React")
    return "等待即时回应阶段";
  if (n === "张宗昌" && p.life <= 2) return "统治力须超过 2 才能征召张宗昌";
  if (n === "西原借款" && p.life <= 2) return "统治力须超过 2 才能借款";
  if (!p.payments[index]) return "可用资源不足或颜色不符";
  return "当前没有合法目标";
}
function hand() {
  return (
    '<div class="hand">' +
    g.p[0].hand
      .map((n, k) => {
        const moves = cardMoves(k),
          exchange = g.swaps.includes(k);
        const style = !moves.length
          ? "inactive"
          : g.phase === "Mulligan"
            ? exchange
              ? "replace draggable"
              : "draggable"
            : "ready draggable";
        const note = moves.length
          ? moves[0].b
            ? tr("拖至目标单位")
            : eventText(moves[0].label)
          : unavailableReason(k);
        return `<button data-do="card:${k}" data-print="${n}" class="gamecard ${style}" title="${note}" aria-label="${tr(n)} · ${portraits[n] ? tr(portraits[n].title) + " · " : ""}${cards.get(n)?.land ? "" : tr("费用") + " " + feeText(g.p[0].fees[k]) + " · "}${description(n)} · ${note}">
          ${cardBody(n, k)}
          ${exchange ? `<span class="swap">${tr("换掉")}</span>` : ""}
          ${!moves.length ? '<span class="locked">' + icon("lock") + "</span>" : ""}
          </button>`;
      })
      .join("") +
    "</div>"
  );
}
function bar() {
  if (g.winner !== 2) return btn("result", "查看结果", "primary");
  if (g.actor !== 0)
    return `<span class="thinking">${tr("对方行动中…")}</span>`;
  if (g.phase === "Assign") return btn("allocation", "分配伤害", "primary");
  const commands = g.moves.filter((m) =>
    ["combat", "charge", "keep", "defend", "end", "pass"].includes(m.k),
  );
  const all =
    g.phase === "Attack"
      ? btn("all", "全军进攻", "", !available("aim").some((m) => m.b === 1))
      : "";
  return (
    all +
    commands.map((m, i) => command(m, undefined, i ? "" : "primary")).join("")
  );
}
function board(change?: { before: State; move: Move; origin?: Point }) {
  cancelDrag();
  clearTimeout(timer);
  // Empty priority windows need no input, even during a saved replay.
  while (
    g.phase === "React" &&
    g.moves.length === 1 &&
    g.moves[0].k === "pass"
  ) {
    save?.actions.push(0);
    g = read(engine.step(0));
  }
  if (save) {
    saved = g.winner === 2 ? save : null;
    store(key, saved);
  }
  const p = g.p[0],
    done = g.winner !== 2,
    phase = done ? "对局结束" : phaseNames[g.phase];
  const heading = g.turn
    ? fmt("第 {0} 回合　{1}", g.turn, tr(g.active === 0 ? "我方" : "对方"))
    : tr(g.active === 0 ? "我方先手" : "对方先手");
  const ready = p.units.find((u) => paidMoves(u.id).length > 0);
  const hint = done
    ? eventText(g.why)
    : g.actor === 1
      ? "对方正在行动"
      : ready
        ? fmt(
            "点{0}发动「{1}」",
            tr(ready.name),
            tr(cards.get(ready.name)!.ability!.name),
          )
        : available("influence").length
          ? fmt("点{0}，选择组织技能。", tr(decks[p.f].org))
          : available("route").length
            ? "可选发展路线，点派系名下方定策。"
            : available("govern").length
              ? fmt("可施行「{0}」。", tr(decks[p.f].routes[p.route!].order))
              : available("site").length
                ? "点带星光的城市可发动能力。"
                : ["Main", "Second"].includes(g.phase) && !g.moves.some(isCast)
                  ? "暂无可出手牌"
                  : g.phase === "Block"
                    ? guardHint()
                    : g.phase === "Attack"
                      ? attackHint(p)
                      : hints[g.phase];
  const log = g.log.slice(-6).reverse().map(logText);
  const body =
    '<div class="battlefield">' +
    info(1) +
    troops(1) +
    '<div class="middle"><span>' +
    (lesson !== null ? tr("演练") + " · " : "") +
    heading +
    "</span><b>" +
    tr(phase) +
    '</b><span class="' +
    (g.phase === "Mulligan"
      ? "swap-hint"
      : g.phase === "Block"
        ? "guard-hint"
        : "") +
    '">' +
    tr(hint) +
    "</span></div>" +
    troops(0) +
    info(0) +
    "</div>";
  const scrollables = ".hand, .lineup, .lands";
  const offsets = Array.from(
    app.querySelectorAll(scrollables),
    (e) => e.scrollLeft,
  );
  const lines = change ? captureCombat(change.before, g) : [];
  const organizations = change
    ? [".mine", ".rival"].map((s) => {
        const source = app.querySelector(".side" + s + " .org");
        return source ? center(source) : undefined;
      })
    : [];
  app.innerHTML =
    '<section class="match"><div class="columns">' +
    body +
    "<aside><h3>" +
    icon("flag") +
    " " +
    tr(skills[p.f]) +
    ` <small>${tr("派系行动")}</small></h3><p>` +
    ruleIcons(skillText[p.f]) +
    "</p>" +
    btn(
      "skill",
      p.pending
        ? fmt("{0}待触发", tr(p.pending))
        : p.skill
          ? "本局已用"
          : fmt("发动{0}", tr(skills[p.f])),
      available("skill").length ? "" : "explain",
    ) +
    routeShortcut() +
    `<div class="report"><h3>${tr("战报")}</h3>` +
    log.map((s) => "<p>" + s + "</p>").join("") +
    '</div><div class="hover-preview" aria-hidden="true" inert></div></aside></div>' +
    (g.stack.length
      ? `<div class="pending">${tr("待结算")}　` +
        [...g.stack].reverse().map(logText).join("　→　") +
        "</div>"
      : "") +
    '<div class="row controls"><div class="mobile">' +
    btn(
      "skill",
      p.pending || skills[p.f],
      available("skill").length ? "" : "explain",
    ) +
    '</div><div class="last">' +
    (log[0] || tr("选好起手牌后开始。")) +
    '</div><div class="row">' +
    bar() +
    "</div></div>" +
    hand() +
    "</section>";
  app.querySelectorAll(scrollables).forEach((e, i) => {
    e.scrollLeft = offsets[i] || 0;
  });
  markFights();
  if (change)
    feedback(
      change.before,
      g,
      change.move,
      lines,
      organizations,
      change.origin,
    );
  if (done) {
    if (change && motionOn())
      timer = window.setTimeout(
        () => {
          if (!dialog.open && !album.open) result();
        },
        lines.length ? 740 : 360,
      );
    else result();
    return;
  }
  if (
    change &&
    change.move.k === "play" &&
    change.before.actor === 0 &&
    change.before.p[0].lands.length < decks[p.f].chooseAt &&
    available("route").length
  ) {
    routesPanel(0);
    return;
  }
  if (g.phase === "Assign" && g.actor === 0) {
    damagePanel();
    return;
  }
  if (change && g.revealed !== null) {
    showReport(g.revealed.source, g.revealed.hand);
    return;
  }
  if (change && g.draws.length) {
    toast(
      g.draws
        .map(([source, card]) =>
          fmt("{0}抽到《{1}》", eventText(source), tr(card)),
        )
        .join("　"),
    );
  }
  scheduleAI();
}
function showReport(source: string, hand: string[]) {
  const picture = (n: string) =>
    `<button class="report-card" data-do="album:${n}" aria-label="${fmt("查看《{0}》", tr(n))}">${art(n)}</button>`;
  const draws = g.draws
    .map(
      ([source, name]) =>
        `<div class="drawn">${picture(name)}<div><small>${fmt("由《{0}》触发", logText(source))}</small>
    <b>${fmt("抽到《{0}》", logText(name))}</b></div>${cardSymbols(cards.get(name)!)}</div>`,
    )
    .join("");
  const list = hand
    .map(
      (name) =>
        `<li>${picture(name)}<div><div class="row"><b>${logText(name)}</b><small>${tr(category(name))} ${shown(name)}</small>${cardPrice(name)}</div>
    <div class="report-rules">${cardRules(name)}</div></div></li>`,
    )
    .join("");
  modal(
    tr(source) + " · " + tr("登场"),
    `<div class="dispatch">${draws}<h3>${fmt("对方手牌 · {0} 张", hand.length)}</h3>
    ${hand.length ? "<ul>" + list + "</ul>" : `<p>${tr("对方没有手牌。")}</p>`}
    <div class="actions">${btn("close", "继续对战", "primary")}</div></div>`,
  );
  dialog.scrollTop = 0;
  if (motionOn()) {
    dialog.querySelectorAll(".dispatch li").forEach((el, i) =>
      el.animate(
        [
          { opacity: 0, transform: "translateY(9px)" },
          { opacity: 1, transform: "none" },
        ],
        { duration: 180, delay: Math.min(i, 7) * 35, fill: "backwards" },
      ),
    );
  }
}
function scheduleAI() {
  clearTimeout(timer);
  if (g.actor === 1) {
    const delay = g.phase === "Attack" || g.phase === "Block" ? 260 : 480;
    timer = window.setTimeout(() => {
      if (!menu && !dialog.open && !album.open) advance(g.best);
    }, delay);
  }
}
function result() {
  clearTimeout(timer);
  modal(
    g.winner === 0
      ? fmt("胜利 · {0}", tr(decks[g.p[0].f].name))
      : fmt("落败 · {0}获胜", tr(decks[g.p[1].f].name)),
    `<h3>${eventText(g.why)}</h3><p>${fmt("我方 · {0}　对方 · {1}", routeName(g.p[0]), routeName(g.p[1]))}</p>
    <p>${fmt("第 {0} 回合结束。统治力 {1} 比 {2}，组织影响力 {3} 比 {4}。", g.turn, g.p[0].life, g.p[1].life, g.p[0].org, g.p[1].org)}</p><div class="actions">` +
      btn("lobby", "选择派系") +
      btn("log", "查看战报") +
      btn("again", lesson === null ? "再来一局" : "重新演练", "primary") +
      "</div>",
  );
}
function inspect(n: string, body: string, controls = "") {
  return `<div class="inspect">${art(n, "titled")}<div>${body}</div></div>${controls}${inscription(n)}`;
}
function paymentList(plan: Payment) {
  return [
    ...plan.lands.map((i) => tr(g.p[0].lands[i][0])),
    ...(plan.gold ? [fmt("{0} 枚财富", plan.gold)] : []),
  ].join(listSeparator());
}
function chooseCard(k: number) {
  const n = g.p[0].hand[k];
  if (g.phase === "Mulligan") {
    advance(g.moves.findIndex((m) => m.k === "swap" && m.a === k));
    return;
  }
  const actions = cardMoves(k);
  if (cards.get(n)?.alternative && g.phase !== "Discard") {
    castPanel(k, actions);
    return;
  }
  const choices = actions
    .map((m) => {
      const id = m.b;
      const side = g.p[0].units.some((u) => u.id === id) ? "我方" : "对方";
      return command(
        m,
        id ? tr(side) + " #" + id + " " + eventText(m.label) : undefined,
        "primary",
      );
    })
    .join("");
  const plan = g.p[0].payments[k];
  const pay =
    actions[0]?.k === "play" && plan && !cards.get(n)?.land
      ? `<p>${fmt("出牌将使用 {0}", paymentList(plan))}</p>`
      : "";
  modal(
    tr(n) + (cards.get(n)?.land ? "" : "　" + cost(g.p[0].fees[k])),
    inspect(
      n,
      "<b>" +
        tr(category(n)) +
        (cards.get(n)?.affiliation
          ? " · " + eventText(cards.get(n)!.affiliation)
          : "") +
        "　" +
        shown(n) +
        "</b>" +
        cardRules(n) +
        discount(n, k) +
        resources(0, true) +
        pay,
    ) +
      (description(n).includes(tr("财富")) || (pay && plan?.gold)
        ? "<small>" + tr(wealthTip) + "</small>"
        : "") +
      '<div class="actions">' +
      (choices || unavailableReason(k)) +
      "</div>",
  );
}
function unitPanel(id: number) {
  const who = g.p[0].units.some((u) => u.id === id) ? 0 : 1;
  const u = g.p[who].units.find((u) => u.id === id)!;
  const moves = who
    ? []
    : [
        ...["aim", "guard", "money"].flatMap((k) => available(k, id)),
        ...(u.name === "蒋介石" ? available("command") : []),
      ];
  const guarding = who === 1 ? defenseOptions(u) : "";
  const defending =
    !who && g.actor === 0 && g.phase === "Attack" && u.keywords.includes("守军");
  modal(
    tr(u.name) + " #" + id + "　" + u.atk + "/" + u.hp,
    inspect(
      u.name,
      "<b>" +
        tr(category(u.name)) +
        (cards.get(u.name)?.affiliation
          ? " · " + eventText(cards.get(u.name)!.affiliation)
          : "") +
        (u.generated ? " · " + tr("衍生") : "") +
        "</b>" +
        cardRules(u.name, u) +
        (defending ? `<p>${tr("守军不能进攻。")}</p>` : "") +
        (guarding ? "" : combatDetails(u, g.p[1 - who])),
      guarding || (who ? "" : activationPanel(u)),
    ) +
      '<div class="actions">' +
      moves
        .map((m) =>
          command(
            m,
            eventText(m.label) + (m.k === "guard" && m.b ? " #" + m.b : ""),
            "primary",
          ),
        )
        .join("") +
      "</div>",
  );
}
function act(action: string) {
  const [cmd, arg] = action.split(":"),
    k = Number(arg);
  switch (cmd) {
    case "allocation":
      damagePanel();
      break;
    case "cover":
      cover(k, Number(action.split(":")[2]));
      break;
    case "exercises":
      combatLessons();
      break;
    case "sound":
      sounds.toggle();
      header();
      break;
    case "motion":
      store("roc-still", motionOn());
      help();
      break;
    case "close":
      dialog.close();
      break;
    case "lobby":
      lobby();
      break;
    case "help":
      help();
      break;
    case "album":
      openAlbum(arg);
      break;
    case "choose":
      sounds.play("lift");
      selected = k;
      $("factionInfo").innerHTML = factionInfo();
      document
        .querySelectorAll(".deck")
        .forEach((b, j) => b.setAttribute("aria-pressed", String(j === k)));
      break;
    case "roster":
      rosters[selected] = k;
      lobby();
      break;
    case "routes":
      routesPanel(k || 0);
      break;
    case "filter":
      buildTerm = "";
      filter = k;
      editor();
      dialog.scrollTop = 0;
      break;
    case "edit":
      buildTerm = "";
      filter = 0;
      editing = deckFor(selected);
      editor();
      break;
    case "less":
      editing[k]--;
      editor();
      break;
    case "more":
      if (
        editing[k] >= decks[selected].cards[k].max ||
        (category(decks[selected].cards[k].name) === "传奇" &&
          legendCount(decks[selected], editing) >= 3)
      )
        break;
      editing[k]++;
      editor();
      break;
    case "defaults":
      editing = decks[selected].cards.map((c) => c.n);
      editor();
      break;
    case "saveDeck":
      if (
        editing.reduce((a, b) => a + b, 0) !== 40 ||
        legendCount(decks[selected], editing) > 3
      )
        break;
      store(
        "roc-pool-v4-" + selected,
        Object.fromEntries(
          decks[selected].cards.map((c, i) => [c.name, editing[i]]),
        ),
      );
      rosters[selected] = selected;
      dialog.close();
      lobby();
      toast(fmt("已保存{0}牌组", tr(decks[selected].name)));
      break;
    case "practice":
      startLesson(k);
      break;
    case "resume":
      start(true);
      break;
    case "start":
      if (saved)
        modal(
          "开启新对局？",
          `<p>${tr("新对局会替换当前自动存档。")}</p><div class="actions">` +
            btn("resume", "继续上局") +
            btn("new", "开始新对局", "primary") +
            "</div>",
        );
      else start(false);
      break;
    case "new":
      start(false);
      break;
    case "again":
      if (lesson !== null) return startLesson(lesson);
      if (!save) return;
      const counts = save.cards;
      selected = save.f;
      rosters[selected] =
        decks[selected].variants.find((v) =>
          v.counts.every((n, i) => (counts[i] ?? 0) === n),
        )?.id ?? selected;
      foe = save.enemy;
      start(false);
      break;
    case "result":
      result();
      break;
    case "log": {
      const entries = g.log
        .slice()
        .reverse()
        .map((s) => "<p>" + logText(s) + "</p>")
        .join("");
      modal(
        "本局战报",
        `<div class="log-entries">${entries || `<p>${tr("等待双方开局")}</p>`}</div>`,
      );
      dialog.classList.add("log-panel");
      break;
    }
    case "do":
      advance(k);
      break;
    case "card":
      chooseCard(k);
      break;
    case "land":
      landPanel(k, Number(action.split(":")[2]));
      break;
    case "wealth":
      wealthPanel(k);
      break;
    case "unit":
      unitPanel(k);
      break;
    case "project":
      projectPanel(k);
      break;
    case "asset":
      modal(
        arg,
        inspect(arg, "<b>" + tr(category(arg)) + "</b>" + cardRules(arg)),
      );
      break;
    case "org":
      organizationPanel(k);
      break;
    case "skill":
      modal(
        skills[g.p[0].f],
        "<p>" +
          ruleIcons(skillText[g.p[0].f]) +
          ` ${tr("每局限用一次。")}</p>` +
          (skillText[g.p[0].f].includes("财富")
            ? "<p>" + tr(wealthTip) + "</p>"
            : "") +
          (g.p[0].f === 3
            ? `<p>${tr("弃牌堆中的政策")} · ` +
              (g.p[0].policies.map(tr).join(listSeparator()) || tr("暂无")) +
              "</p>"
            : "") +
          (available("skill").length
            ? ""
            : "<p>" + tr(skillHint(g.p[0])) + "</p>") +
          inscription(decks[g.p[0].f].name) +
          '<div class="skill-options">' +
          available("skill")
            .map((m) => command(m, undefined, "primary"))
            .join("") +
          "</div>",
      );
      break;
    case "all": {
      for (;;) {
        const index = g.moves.findIndex((m) => m.k === "aim" && m.b === 1);
        if (index < 0) break;
        save?.actions.push(index);
        g = read(engine.step(index));
      }
      board();
      break;
    }
  }
}
document.addEventListener("click", (event) => {
  const target = event.target as HTMLElement;
  const button = target.closest<HTMLButtonElement>("button[data-do]");
  if (button && !button.disabled) act(button.dataset.do!);
});
dialog.addEventListener("change", updateActivation);
dialog.addEventListener("close", () => {
  if (!menu && g.actor === 1 && g.winner === 2 && !dialog.open) scheduleAI();
});
$("home").onclick = lobby;
const sounds = createSounds();
const cancelDrag = bindBoardGestures();
const album = $("album") as HTMLDialogElement;
const openAlbum = bindAlbum();
let logText = createLogRenderer();
bindCardPreview();
bindKeywords();
bindLanguage(() => {
  logText = createLogRenderer();
  $("toast").textContent = "";
  if (menu) lobby();
  else {
    header();
    board();
  }
});
lobby();
function showLinkedPage() {
  const params = new URLSearchParams(location.hash.slice(1));
  const hero = params.get("practice");
  const lessons = lessonNames();
  const preset = hero ? lessons.findIndex((name) => sameLabel(hero, name)) : -1;
  if (menu && preset >= 0) {
    startLesson(preset);
    return;
  }
  const deck = params.get("deck");
  if (menu && deck) {
    const variant = (v: Variant) => v.slug === deck || sameLabel(deck, v.name);
    const f = decks.findIndex(
      (d) => sameLabel(deck, d.name) || d.variants.some(variant),
    );
    if (f >= 0) {
      selected = f;
      rosters[f] = decks[f].variants.find(variant)?.id ?? f;
      album.close();
      lobby();
    }
  }
  const name = params.get("album");
  if (name !== null) openAlbum(localAlbumTarget(name));
}
window.addEventListener("hashchange", showLinkedPage);
showLinkedPage();
