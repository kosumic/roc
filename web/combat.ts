// All edits are indexed legal engine choices. No hit points change until
// every attacker in the current step has assigned its power and the player confirms.
type Split = {
  attacker: number;
  counter: number;
  guards: [number, number][];
  direct: number;
  remaining: number;
  trample: boolean;
};

function combatLessons() {
  const scenes = [
    ["议会卫队", "合挡", "调动两支部队，拦住讨逆军。"],
    ["敢死队", "分配伤害", "4 点伤害，集中打击徐树铮还是卫戍营？"],
    ["新编旅", "铁蹄", "两支步兵各挡 2 点，剩下 1 点打向政权。"],
    ["第七军", "合攻", "派李宗仁和第七军进攻同一目标，比较合攻前后的力量。"],
    ["严明军纪", "保护", "用《严明军纪》挡下反击，保住北洋步兵。"],
    ["张宗昌", "掠夺", "张宗昌和新编旅都是 3/3，谁阻挡能恢复统治力？"],
    ["韩复榘", "先攻", "用 3/2 韩复榘拦住 3/3 野战炮队。"],
    ["白崇禧", "连击", "白崇禧被两支步兵合挡。第一击要不要集中火力？"],
    ["东北航空队", "空军", "航空队和装甲车队同时来袭。哪支部队能拦截空军？"],
    ["地方民团", "守军", "用地方民团挡住炮队，下回合打出广州市政厅再反攻。"],
  ];
  modal(
    "战斗演练",
    `<p>${tr("接手实战中的一刻。可继续对战，不覆盖普通存档。")}</p><div class="combat-lessons">` +
      scenes
        .map(([name, label, note], i) =>
          btn(
            "practice:" + (archive.lessons.length + i),
            art(name) +
              `<span><b>${tr(label)}</b><small>${tr(note)}</small></span>` +
              icon("arrow"),
          ),
        )
        .join("") +
      `</div><a class="puzzle-link" href="${inLanguage("demo.html")}">${tr("独立残局 · 商会危局与革命再起")} ` +
      icon("arrow") +
      "</a>",
  );
}
function guardsOf(u: Unit, enemy: Player) {
  return enemy.units.filter((v) => v.guard === u.id);
}
function counterForecast([first, normal]: NonNullable<Unit["strikePreview"]>) {
  return fmt("预计反击 · 先攻 {0} 点，普通 {1} 点", first, normal);
}
function counterText(u: Unit, guards: Unit[]) {
  const preview = u.strikePreview;
  const power = preview
    ? preview[0] + preview[1]
    : guards.reduce((n, v) => n + v.atk, 0);
  if (u.keywords.includes("保护")) return fmt("防止 {0} 点反击伤害", power);
  if (preview) return counterForecast(preview);
  return power >= u.hp
    ? fmt("反击 {0} 点，可击败", power)
    : fmt("反击 {0} 点，还差 {1} 点", power, u.hp - power);
}
// A tag always names the opposing attacker. Tint related tags together and
// highlight the entire fight even if two attackers share the same portrait.
function markFights() {
  const groups = new Map<number, HTMLElement[]>();
  for (const v of g.p[1 - g.active].units) {
    if (!v.guard) continue;
    const attacker = app.querySelector<HTMLElement>(
      `[data-do="unit:${v.guard}"]`,
    );
    const guard = app.querySelector<HTMLElement>(`[data-do="unit:${v.id}"]`);
    if (!attacker || !guard) continue;
    if (!groups.has(v.guard)) groups.set(v.guard, [attacker]);
    groups.get(v.guard)!.push(guard);
  }
  const colors = ["#156055", "#42598a", "#823e59", "#855025"];
  let i = 0;
  for (const group of groups.values()) {
    const color = colors[i++ % colors.length];
    const link = (on: boolean) => {
      for (const el of group) el.classList.toggle("linked", on);
    };
    for (const el of group) {
      el.style.setProperty("--fight", color);
      el.onpointerenter = el.onfocus = () => link(true);
      el.onpointerleave = el.onblur = () => link(false);
    }
  }
}
function guardHint() {
  const picked = g.p[0].units.filter((v) => v.guard);
  if (
    !picked.length &&
    g.p[1].units.some((u) => u.aim && u.keywords.includes("空军"))
  )
    return tr("只有空军和防空单位能拦截空军。");
  if (!picked.length) return tr(hints.Block);
  if (picked.some((v) => v.guard !== picked[0].guard))
    return fmt("已指派 {0} 支部队阻挡，点进攻者调整阻挡。", picked.length);
  const u = g.p[1].units.find((v) => v.id === picked[0].guard)!;
  return fmt(
    picked.length > 1 ? "{0} 支合挡{1}　{2}" : "{0} 支阻挡{1}　{2}",
    picked.length,
    tr(u.name),
    counterText(u, picked),
  );
}

// Tapping an attacker lets the defender select several units without
// closing the inspector. Dragging and the defender's own panel remain usable.
function defenseOptions(attacker: Unit) {
  if (!attacker.aim || g.phase !== "Block" || g.actor !== 0) return "";
  const chosen = guardsOf(attacker, g.p[0]);
  const rows = g.p[0].units
    .map((v) => {
      const guarding = v.guard === attacker.id;
      const move = available("guard", v.id).find(
        (m) => m.b === (guarding ? 0 : attacker.id),
      );
      if (!move) return "";
      const [atk, hp] = v.blocking ?? [v.atk, v.hp];
      const bonus = atk !== v.atk || hp !== v.hp;
      const label = guarding
        ? "已阻挡"
        : v.guard
          ? "改挡"
          : chosen.length
            ? "加入合挡"
            : "阻挡";
      return `<button type="button" class="guard-pick" aria-pressed="${guarding}" data-do="cover:${g.moves.indexOf(move)}:${attacker.id}" data-guard="${v.id}">
    ${art(v.name)}<span><b>${tr(v.name)} #${v.id}</b><small>${bonus ? tr("阻挡时") + " " : ""}${atk}/${hp} ${keywordRow(v.keywords, true, v)}${!guarding && v.guard ? "　" + tr("正阻挡") + " #" + v.guard : ""}</small></span>
    <strong>${guarding ? icon("check") : ""}${tr(label)}</strong></button>`;
    })
    .join("");
  const air = attacker.keywords.includes("空军");
  if (!rows)
    return `<p>${tr(air ? "没有可拦截的空军或防空单位。" : "没有可用的阻挡单位。")}</p>`;
  const gap =
    attacker.strikePreview?.[2] ??
    attacker.atk - chosen.reduce((n, v) => n + v.hp, 0);
  const excess =
    attacker.keywords.includes("铁蹄") && chosen.length && gap > 0
      ? `<p class="spill">${fmt("铁蹄最多还能对{0}造成 {1} 点伤害。", tr(attacker.aim === 1 ? "政权" : "组织"), gap)}</p>`
      : "";
  return `<section class="guard-list">
    <div class="row" aria-live="polite"><b>${tr("指派阻挡者")}</b><span>${chosen.length ? counterText(attacker, chosen) : tr("可选多支")}</span></div>
    ${air ? `<small>${tr("只有空军和防空单位能拦截空军。")}</small>` : ""}
    ${rows}${excess}<small>${tr("再次点按可取消。回到战场后，点「完成阻挡」确认所有部署。")}</small>
    ${btn("close", "回到战场", "primary")}</section>`;
}
function cover(index: number, attacker: number) {
  const move = g.moves[index];
  if (!move || move.k !== "guard" || g.actor !== 0) return;
  const top = dialog.scrollTop;
  advance(index);
  unitPanel(attacker);
  dialog.scrollTop = top;
  dialog
    .querySelector<HTMLElement>(`[data-guard="${move.a}"]`)
    ?.focus({ preventScroll: true });
}
function combatDetails(u: Unit, enemy: Player) {
  if (u.guard) {
    const target = enemy.units.find((v) => v.id === u.guard);
    return target
      ? `<p>${tr("正阻挡")} ${tr(target.name)} #${target.id}　${target.atk}/${target.hp}</p>`
      : `<p>${tr("进攻者已离场。")}</p>`;
  }
  if (!u.aim) return "";
  const guards = guardsOf(u, enemy);
  if (!guards.length)
    return u.blocked ? `<p>${tr("阻挡者均已离场。")}</p>` : "";
  return `<p>${tr("阻挡者")}　${guards.map((v) => tr(v.name) + " #" + v.id).join(listSeparator())}<br>${counterText(u, guards)}</p>`;
}

function damageRow(s: Split, id: number, n: number) {
  const unit = g.p[1].units.find((v) => v.id === id);
  const u = g.p[0].units.find((v) => v.id === s.attacker)!;
  const label = unit
    ? tr(unit.name) + " #" + id
    : u.aim === 1
      ? tr("对方政权")
      : tr(decks[g.p[1].f].org);
  const button = (kind: string, symbol: string) => {
    const m = available(kind, u.id).find((v) => v.b === id);
    const op = kind === "take" ? "{0}，收回 1 点伤害" : "{0}，分配 1 点伤害";
    return `<button type="button" data-slot="${kind}-${u.id}-${id}" aria-label="${fmt(op, label)}" ${m ? 'data-do="do:' + g.moves.indexOf(m) + '"' : "disabled"}>${symbol}</button>`;
  };
  const safe = unit?.keywords.includes("保护");
  const down = unit && !safe && n >= unit.hp;
  const result = unit
    ? unit.atk +
      "/" +
      unit.hp +
      "　" +
      (safe
        ? tr("受保护，伤害为 0")
        : down
          ? tr("将阵亡")
          : fmt("余 {0} 防御", unit.hp - n))
    : tr(u.aim === 1 ? "统治力" : "影响力") + " −" + n;
  return `<div class="damage-row${unit ? "" : " direct"}${down ? " lethal" : ""}">
    ${unit ? art(unit.name) : badge("铁蹄")}
    <span><b>${label}</b><small>${result}</small></span>
    <div class="points">${button("take", "−")}<output>${n}</output>${button("assign", "+")}</div>
  </div>`;
}
function damageGroup(s: Split) {
  const u = g.p[0].units.find((v) => v.id === s.attacker)!;
  const preview =
    g.damageStep === "First" && !s.remaining ? u.strikePreview : undefined;
  const total = s.counter + (preview?.[1] ?? 0);
  const survival =
    total >= u.hp ? tr("将阵亡") : fmt("余 {0} 防御", u.hp - total);
  const result = u.keywords.includes("保护")
    ? fmt("防止 {0} 点反击伤害", total)
    : preview
      ? counterForecast(preview) + " · " + survival
      : fmt("受到 {0} 点反击，{1}", s.counter, survival);
  const through = s.trample ? damageRow(s, 0, s.direct) : "";
  return `<section class="split">
    <div class="split-head">${art(u.name)}
      <span><b>${tr(u.name)} #${u.id}　${u.atk}/${u.hp}</b><small>${result}</small></span>
      <strong class="${s.remaining ? "waiting" : ""}" aria-live="polite">${s.remaining ? fmt("待分 {0} 点", s.remaining) : fmt("已分 {0} 点", u.atk)}</strong>
    </div>
    ${s.guards.map(([id, n]) => damageRow(s, id, n)).join("")}
    ${through}
  </section>`;
}

function damagePanel() {
  if (g.phase !== "Assign" || g.actor !== 0) return;
  const submit = available("damage")[0];
  const suggested = available("suggest")[0];
  const trample = g.splits.some((s) => s.trample);
  const top = dialog.open ? dialog.scrollTop : 0;
  const focus = (document.activeElement as HTMLElement)?.dataset.slot;
  modal(
    g.damageStep === "First"
      ? "分配先攻伤害"
      : g.damageStep === "Normal"
        ? "分配普通伤害"
        : "分配战斗伤害",
    `<p class="split-intro">${tr("用 − 收回点数，再用 + 分配。")}${g.damageStep === "First" ? tr("先攻和连击单位先出手，阵亡的阻挡者无法再反击。") : ""}${trample ? tr("铁蹄须先按每个阻挡者的剩余防御分配伤害，受保护的阻挡者也要计算。") : ""}</p>
    ${g.splits.map(damageGroup).join("")}
    <div class="split-footer">
      ${command(suggested)}
      ${submit ? command(submit, undefined, "primary") : btn("", "请分完伤害", "primary", true)}
    </div>`,
  );
  dialog.classList.add("damage-panel");
  dialog.scrollTop = top;
  if (focus)
    dialog
      .querySelector<HTMLButtonElement>(`[data-slot="${focus}"]`)
      ?.focus({ preventScroll: true });
}
