// The rules and available targets are supplied by Rust. This file owns the
// public, interactive view of those rules in the lobby and on the battlefield.
function groundText(c: Card) {
  const names = [...c.cost].join("或");
  return (
    (c.cost.length > 1 ? "横置登场，" : "") + "横置产 1 点" + names + "色资源"
  );
}
function production(c: Card) {
  return `<p class="production"><span class="yield">${icon("tap")}横置产出</span>${cityColors(c, true)}${c.cost.length > 1 ? '<span class="enters">横置登场</span>' : ""}</p>`;
}
function citySkill(c: Card, spent = false) {
  const a = c.ability!;
  return activeRule(
    a.name,
    (a.detail ?? a.text) + "。",
    spent ? "本局已用" : "每城限用一次，每回合限一城。",
  );
}
function dossier(f: number) {
  const d = decks[f],
    counts = deckFor(f);
  const people = d.cards.filter((c, i) => counts[i] && !c.land && c.max === 1);
  const pick = d.alternate
    ? `<div class="loadout" role="group" aria-label="革命派出战牌组">
    <button type="button" aria-pressed="${!useAlternate}" data-do="roster:0">${load("roc-pool-v4-" + f) || load("roc-pool-v3-" + f) ? "我的牌组" : "革命再起"}</button>
    <button type="button" aria-pressed="${useAlternate}" data-do="roster:1">粤军北伐</button></div>`
    : "";
  return `<div class="muster">${pick}
      <div class="notables">${people.map((c) => btn("album:" + c.name, art(c.name) + "<span>" + c.name + "</span>", "notable")).join("")}
      ${people.length ? "" : "<small>当前牌组没有传奇人物</small>"}</div>
      ${btn("routes", icon("route") + "发展路线", "plans-link")}
      ${btn("practice:" + (d.alternate && useAlternate ? decks.length : f), icon("shine") + "领袖演练", "plans-link lesson-link")}
      ${btn("practice:" + (archive.lessons.length + archive.battles.length + f), icon("shield") + "组织演练", "plans-link council-link")}
    </div>
    <div class="identity"><b>${d.name} · ${skills[f]}</b><span>${ruleIcons(skillText[f])}</span></div>`;
}
function routeName(p: Player) {
  return p.route === null ? "尚未定策" : decks[p.f].routes[p.route].name;
}

function strategyButton(side: number) {
  const p = g.p[side],
    d = decks[p.f];
  const ready =
    side === 0 &&
    (available("route").length > 0 || available("govern").length > 0);
  const title =
    p.route === null
      ? ready
        ? "选择路线"
        : side
          ? "尚未定策"
          : "路线 " + p.lands.length + "/" + d.chooseAt
      : routeName(p);
  const tip =
    p.route === null
      ? "发展路线"
      : routeName(p) + " · " + d.routes[p.route].order;
  return `<button type="button" data-do="routes:${side}" class="route-chip${ready ? " can-order" : ""}" title="${tip}" aria-label="${side ? "对方" : "我方"}发展路线 · ${title}">${icon("route")}${title}</button>`;
}
function routeShortcut() {
  const p = g.p[0],
    d = decks[p.f];
  if (p.route === null) {
    return btn(
      "routes:0",
      icon("route") +
        (available("route").length
          ? "选择发展路线"
          : "发展路线　" + p.lands.length + " / " + d.chooseAt),
      "plan-open" + (available("route").length ? " can-order" : ""),
    );
  }
  const r = d.routes[p.route],
    can = available("govern").length > 0;
  const note =
    p.lands.length < d.governAt
      ? "城市 " + p.lands.length + " / " + d.governAt
      : p.governed
        ? "本回合已用"
        : can
          ? "可施行"
          : "查看条件";
  return btn(
    "routes:0",
    icon("route") + r.order + "<small>" + note + "</small>",
    "plan-open" + (can ? " can-order" : ""),
  );
}

function routesPanel(side: number) {
  const p = menu ? null : g.p[side];
  const d = decks[p?.f ?? selected];
  const pick = !menu && side === 0 ? available("route") : [];
  const current = p?.route ?? null;
  const orders = p && side === 0 ? available("govern") : [];
  const preview = menu || current === null;
  const intro = preview
    ? "拥有 " +
      d.chooseAt +
      " 座城市后，可在己方主阶段选定一条路线。本局不能更换，双方可见。拥有 " +
      d.governAt +
      " 座城市后，每个己方回合可施行一次。"
    : (side ? "对方" : "我方") + "已选定此路线。施行限己方主阶段，每回合一次。";
  const progress =
    !menu && p
      ? `<span class="threshold">${icon("terrain")}${p.lands.length} 座城市</span>`
      : "";
  const list = d.routes
    .map((r, k) => {
      if (!preview && k !== current) return "";
      const select = pick.find((m) => m.a === k);
      const artClass = cards.get(r.art)?.site != null ? "place" : "person";
      const active = !!p && current === k;
      return `<article class="path ${artClass}">
       <div class="path-image">${art(r.art)}<div><small>${active ? "已定策" : "壹贰叁"[k]}</small><h3>${r.name}</h3></div></div>
       <div class="path-copy">
        <div><strong>${d.chooseAt} 城　${active ? "定策时" : "定策"}</strong><p>${ruleIcons(r.reward)}</p></div>
        <div><strong>${d.governAt} 城　${r.order}</strong><p>${ruleIcons(r.text)}</p></div>
       </div>
       ${select ? command(select, "选定" + r.name, "primary") : ""}
    </article>`;
    })
    .join("");
  let actions = "";
  if (p && side === 0 && !orders.length) {
    const reason = p.routeReason;
    if (reason) actions = `<div class="reason">${icon("lock")}${reason}</div>`;
  }
  if (orders.length && p) {
    const payment = p.routePayment
      ? `<p class="order-payment">施行将使用 ${paymentList(p.routePayment)}</p>`
      : "";
    actions = payment + orderButtons(orders);
  }
  if (p && side === 1 && p.route !== null && g.active === 1)
    actions = `<p>${p.governed ? "对方本回合已施行" : "对方本回合未施行"}</p>`;
  modal(
    d.name + " · " + (preview ? "发展路线" : routeName(p!)),
    `<div class="plan-intro">${progress}<p>${intro}</p></div>
   <div class="path-list ${preview ? "" : "chosen-path"}">${list}</div>${actions}`,
    preview,
  );
  dialog.classList.add("plan-dialog");
  dialog.scrollTop = 0;
  if (motionOn())
    dialog.querySelectorAll(".path").forEach((el, k) =>
      el.animate(
        [
          { transform: "translateY(10px)", opacity: 0 },
          { transform: "translateY(0)", opacity: 1 },
        ],
        { duration: 210, delay: k * 45, fill: "backwards" },
      ),
    );
}
function orderButtons(moves: Move[]) {
  return (
    '<div class="skill-options order-buttons">' +
    moves.map((m) => command(m, "发动 · " + m.label, "primary")).join("") +
    "</div>"
  );
}

function landPanel(side: number, index: number) {
  const p = g.p[side],
    [card, tapped] = p.lands[index];
  const c = cards.get(card)!;
  const state = tapped
    ? "已横置 · 下个己方回合重置"
    : "未横置 · 付费时可自动使用";
  const moves = side ? [] : available("site", index);
  const reason = side
    ? p.spent[index]
      ? "对方本局已发动过此地"
      : "对方尚未发动此地"
    : p.siteReasons[index];
  const bonus =
    p.units.some((u) => u.name === "陈济棠") && !p.spent[index]
      ? "<p>陈济棠在场，发动后额外获得 1 枚财富。</p>"
      : "";
  modal(
    card,
    inspect(
      card,
      `<b>${side ? "对方" : "我方"}地牌 · 城市</b>${production(c)}<small>${state}</small>
    ${citySkill(c, p.spent[index])}${bonus}`,
    ) +
      (moves.length
        ? orderButtons(moves)
        : `<div class="reason">${!side ? icon("lock") : ""}${reason}</div>`),
  );
  dialog.scrollTop = 0;
}
function landRow(p: Player, side: number) {
  const name = side ? "对方地牌" : "我方地牌";
  return `<div class="lands" role="group" aria-label="${name}">${
    p.lands.length
      ? p.lands
          .map(([card, tapped], i) => {
            const ready = side === 0 && available("site", i).length > 0;
            const c = cards.get(card)!,
              a = c.ability!;
            const status =
              (tapped ? "已横置 · " : "") +
              "产 1 点" +
              [...c.cost].join("或") +
              "色资源";
            const power = p.spent[i]
              ? "能力已用"
              : ready
                ? "可发动" + a.name
                : a.name + (side ? "" : " · " + p.siteReasons[i]);
            return `<button class="land colors-${c.cost.length}${tapped ? " tapped" : ""}${ready ? " site-ready" : ""}" data-do="land:${side}:${i}" data-print="${card}"
        title="${card} · ${status} · ${power}" aria-label="${name} ${card} · ${status} · ${power}">
         ${art(card)}${cityColors(c)}${tapped ? icon("tap") : ready ? icon("shine") : p.spent[i] ? icon("check") : ""}
         <span class="land-name">${card}</span></button>`;
          })
          .join("")
      : `<small>${icon("terrain")} 城市地牌区</small>`
  }</div>`;
}
