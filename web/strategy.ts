// The rules and available targets are supplied by Rust. This file owns the
// public, interactive view of those rules in the lobby and on the battlefield.
function groundText(c: Card) {
  return (
    (c.cost.length > 1 ? tr("横置登场，") : "") +
    fmt("横置产 1 点{0}色资源", colorText(c.cost))
  );
}
function cityRuleText(a: NonNullable<Card["ability"]>) {
  if (!a.detail) return tr(a.text);
  return language ? fmt("横置此地，{0}", tr(a.text)) : a.detail;
}
function production(c: Card) {
  return `<p class="production"><span class="yield">${icon("tap")}${tr("横置产出")}</span>${cityColors(c, true)}${c.cost.length > 1 ? `<span class="enters">${tr("横置登场")}</span>` : ""}</p>`;
}
function citySkill(c: Card, player?: Player, index?: number) {
  const a = c.ability!;
  let limit = tr("通常每城整局一次，每回合限一城。");
  if (player && index !== undefined) {
    const used = player.spent[index];
    const frequency = player.autonomous[index]
      ? tr(used ? "自治 · 每回合一次，本回合已用" : "自治 · 每回合一次")
      : used
        ? "本局已用"
        : "整局一次";
    limit = fmt(
      "{0}　已发动 {1} / {2} 城",
      tr(frequency),
      player.sitesUsed,
      player.siteLimit,
    );
  }
  return activeRule(a.name, cityRuleText(a) + (language ? "" : "。"), limit);
}
function dossier(f: number) {
  const d = decks[f],
    counts = deckFor(f);
  const people = d.cards.filter((c, i) => counts[i] && !c.land && c.max === 1);
  const base =
    load("roc-pool-v4-" + f) || load("roc-pool-v3-" + f)
      ? "我的牌组"
      : archetypes[f];
  const pick = d.variants.length
    ? `<div class="loadout" role="group" aria-label="${fmt("{0}出战牌组", tr(d.name))}">
      ${[{ id: f, name: base }, ...d.variants]
        .map(
          ({ id, name }) =>
            `<button type="button" aria-pressed="${rosters[f] === id}" data-do="roster:${id}">${tr(name)}</button>`,
        )
        .join("")}</div>`
    : "";
  return `<div class="muster">${pick}
      <div class="notables">${people.map((c) => btn("album:" + c.name, art(c.name) + "<span>" + tr(c.name) + "</span>", "notable")).join("")}
      ${people.length ? "" : `<small>${tr("当前牌组没有传奇人物")}</small>`}</div>
      ${btn("routes", icon("route") + tr("发展路线"), "plans-link")}
      ${btn("practice:" + rosters[f], icon("shine") + tr("领袖演练"), "plans-link lesson-link")}
      ${btn("practice:" + (archive.lessons.length + archive.battles.length + f), icon("shield") + tr("组织演练"), "plans-link council-link")}
    </div>
    <div class="identity"><b>${tr(d.name)} · ${tr(skills[f])}</b><span>${ruleIcons(skillText[f])}</span></div>`;
}
function routeName(p: Player) {
  return tr(p.route === null ? "尚未定策" : decks[p.f].routes[p.route].name);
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
          : tr("路线") + " " + p.lands.length + "/" + d.chooseAt
      : routeName(p);
  const tip =
    p.route === null
      ? "发展路线"
      : routeName(p) + " · " + tr(d.routes[p.route].order);
  return `<button type="button" data-do="routes:${side}" class="route-chip${ready ? " can-order" : ""}" title="${tr(tip)}" aria-label="${tr(side ? "对方发展路线" : "我方发展路线")} · ${tr(title)}">${icon("route")}${tr(title)}</button>`;
}
function routeShortcut() {
  const p = g.p[0],
    d = decks[p.f];
  if (p.route === null) {
    return btn(
      "routes:0",
      icon("route") +
        (available("route").length
          ? tr("选择发展路线")
          : tr("发展路线") + " " + p.lands.length + " / " + d.chooseAt),
      "plan-open" + (available("route").length ? " can-order" : ""),
    );
  }
  const r = d.routes[p.route],
    can = available("govern").length > 0;
  const note =
    p.lands.length < d.governAt
      ? tr("城市") + " " + p.lands.length + " / " + d.governAt
      : p.governed
        ? "本回合已用"
        : can
          ? "可施行"
          : "查看条件";
  return btn(
    "routes:0",
    icon("route") + tr(r.order) + "<small>" + tr(note) + "</small>",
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
    ? fmt(
        "拥有 {0} 座城市后，可在己方主阶段选定一条路线。本局不能更换，双方可见。拥有 {1} 座城市后，每个己方回合可施行一次。",
        d.chooseAt,
        d.governAt,
      )
    : tr(
        side
          ? "对方已选定此路线。施行限己方主阶段，每回合一次。"
          : "我方已选定此路线。施行限己方主阶段，每回合一次。",
      );
  const progress =
    !menu && p
      ? `<span class="threshold">${icon("terrain")}${fmt("{0} 座城市", p.lands.length)}</span>`
      : "";
  const list = d.routes
    .map((r, k) => {
      if (!preview && k !== current) return "";
      const select = pick.find((m) => m.a === k);
      const artClass = cards.get(r.art)?.site != null ? "place" : "person";
      const active = !!p && current === k;
      return `<article class="path ${artClass}">
       <div class="path-image">${art(r.art)}<div><small>${active ? tr("已定策") : language ? ["I", "II", "III"][k] : "壹贰叁"[k]}</small><h3>${tr(r.name)}</h3></div></div>
       <div class="path-copy">
        <div><strong>${fmt("{0} 城", d.chooseAt)} · ${tr(active ? "定策时" : "定策")}</strong><p>${ruleIcons(r.reward)}</p></div>
        <div><strong>${fmt("{0} 城", d.governAt)} · ${tr(r.order)}</strong><p>${ruleIcons(r.text)}</p></div>
       </div>
       ${select ? command(select, fmt("选定{0}", tr(r.name)), "primary") : ""}
    </article>`;
    })
    .join("");
  let actions = "";
  if (p && side === 0 && !orders.length) {
    const reason = p.routeReason;
    if (reason)
      actions = `<div class="reason">${icon("lock")}${eventText(reason)}</div>`;
  }
  if (orders.length && p) {
    const payment = p.routePayment
      ? `<p class="order-payment">${fmt("施行将使用 {0}", paymentList(p.routePayment))}</p>`
      : "";
    actions = payment + orderButtons(orders);
  }
  if (p && side === 1 && p.route !== null && g.active === 1)
    actions = `<p>${tr(p.governed ? "对方本回合已施行" : "对方本回合未施行")}</p>`;
  modal(
    tr(d.name) + " · " + (preview ? tr("发展路线") : routeName(p!)),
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
    moves
      .map((m) =>
        command(m, tr("发动") + " · " + eventText(m.label), "primary"),
      )
      .join("") +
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
      ? p.autonomous[index]
        ? "对方本回合已发动过此地"
        : "对方本局已发动过此地"
      : p.autonomous[index]
        ? "对方本回合尚未发动此地"
        : "对方本局尚未发动此地"
    : p.siteReasons[index];
  const has = (name: string) =>
    !p.spent[index] && p.units.some((u) => u.name === name);
  const bonus = [
    p.autonomous[index] && "民选县长 · 此地永久自治，陈炯明离场后仍然有效。",
    has("陈炯明") &&
      "联省自治 · 每回合可发动两座不同城市的能力。若发动两座且未进攻，回合结束时抽 1 张牌。",
    has("陈济棠") && "陈济棠在场，发动后额外获得 1 枚财富。",
    has("韩复榘") &&
      (card === "济南"
        ? "韩复榘在场，发动后生成两支 1/1 民团。"
        : "韩复榘在场，发动后生成一支 1/1 民团。"),
  ]
    .filter((t): t is string => !!t)
    .map((t) => "<p>" + tr(t) + "</p>")
    .join("");
  modal(
    card,
    inspect(
      card,
      `<b>${tr(side ? "对方地牌" : "我方地牌")} · ${tr("城市")}</b>${production(c)}<small>${tr(state)}</small>
    ${citySkill(c, p, index)}${bonus}`,
    ) +
      (moves.length
        ? orderButtons(moves)
        : `<div class="reason">${!side ? icon("lock") : ""}${eventText(reason)}</div>`),
  );
  dialog.scrollTop = 0;
}
function landRow(p: Player, side: number) {
  const name = tr(side ? "对方地牌" : "我方地牌");
  return `<div class="lands" role="group" aria-label="${name}">${
    p.lands.length
      ? p.lands
          .map(([card, tapped], i) => {
            const ready = side === 0 && available("site", i).length > 0;
            const c = cards.get(card)!,
              a = c.ability!;
            const status =
              (p.autonomous[i] ? tr("自治") + " · " : "") +
              (tapped ? tr("已横置") + " · " : "") +
              fmt("产 1 点{0}色资源", colorText(c.cost));
            const power = p.spent[i]
              ? tr(p.autonomous[i] ? "本回合已用，下回合恢复" : "本局已用")
              : ready
                ? fmt("可发动{0}", tr(a.name))
                : tr(a.name) +
                  (side ? "" : " · " + eventText(p.siteReasons[i]));
            return `<button class="land colors-${c.cost.length}${tapped ? " tapped" : ""}${ready ? " site-ready" : ""}" data-do="land:${side}:${i}" data-print="${card}"
        title="${tr(card)} · ${status} · ${power}" aria-label="${name} ${tr(card)} · ${status} · ${power}">
         ${art(card)}${cityColors(c)}${tapped ? icon("tap") : ready ? icon("shine") : p.spent[i] ? icon("check") : ""}
         <span class="land-name">${p.autonomous[i] ? '<b class="county-seal" aria-hidden="true">' + tr("自治") + "</b>" : ""}${tr(card)}</span></button>`;
          })
          .join("")
      : `<small>${icon("terrain")} ${tr("城市地牌区")}</small>`
  }</div>`;
}
