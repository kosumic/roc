// Signed costs, legal targets and actual projected effects come from Rust.
// Only the final confirmation submits a move to the duel or save.
type OrgPower = { name: string; change: number; text: string };

function organization(name: string) {
  return decks.find((d) => d.org === name);
}
function changeMark(n: number) {
  return `<span class="influence-mark ${n > 0 ? "raise" : n === -7 ? "ultimate" : "spend"}" aria-label="${fmt(n > 0 ? "影响力增加{0}点" : "影响力减少{0}点", Math.abs(n))}">${n > 0 ? "+" : "−"}${Math.abs(n)}</span>`;
}
function printedPowers(d: Faction, compact = false) {
  return `<span class="printed-powers${compact ? " compact" : ""}">${d.powers.map((s) => `<span>${changeMark(s.change)}<span><b>${tr(s.name)}</b>${compact ? "" : ruleIcons(s.text)}</span></span>`).join("")}</span>`;
}
function orgChip(i: number) {
  const p = g.p[i],
    d = decks[p.f];
  if (!p.org) return "";
  const ready = !i && available("influence").length > 0;
  return btn(
    "org:" + i,
    (ready ? icon("shine") : "") +
      tr(d.org) +
      ` <b>${p.org}/8</b>` +
      (p.orgUsed ? icon("check") : ""),
    "org" + (ready ? " ready" : "") + (p.org >= 7 ? " danger" : ""),
    false,
    d.org,
  );
}
function influenceMeter(value: number, amount: number) {
  const next = value + amount;
  const bars = Array.from({ length: 8 }, (_, k) => {
    const now = k < value,
      then = k < next;
    return `<i class="${now ? (then ? "filled" : "spent-point") : then ? "new-point" : ""}"></i>`;
  });
  return `<div class="influence-meter"><div class="row"><span>${tr("影响力")}</span><strong>${value}${amount ? " → " + next : ""} / 8</strong></div><div class="influence-track" aria-hidden="true">${bars.join("")}</div></div>`;
}
function organizationPanel(side: number) {
  const p = g.p[side],
    d = decks[p.f],
    name = d.org;
  const availablePowers = side ? [] : available("influence");
  const ready = availablePowers.length > 0;
  const status = p.orgUsed
    ? "本回合已发动"
    : side
      ? "对方组织"
      : ready
        ? "己方主阶段 · 每回合限一次"
        : "仅限己方主阶段";
  const actions = d.powers
    .map((s, k) => {
      const why = p.orgReasons[k];
      const selectable = !side && ready && !why;
      const reason =
        why && why !== "仅限己方主阶段" && why !== "本回合已发动组织技能"
          ? `<small>${eventText(why)}</small>`
          : "";
      const content =
        changeMark(s.change) +
        `<span class="power-copy"><span><b>${tr(s.name)}</b>${reason}</span><span>${ruleIcons(s.text, selectable)}</span></span>`;
      return selectable
        ? `<button data-power="${k}" type="button" aria-pressed="false" class="power-row">${content}</button>`
        : `<div class="power-row${why && ready ? " unavailable" : ""}">${content}</div>`;
    })
    .join("");
  modal(
    name,
    `<div class="org-sheet">
     <div class="org-summary">${art(name)}<div><span>${tr(status)}</span><div id="orgMeter">${influenceMeter(p.org, 0)}</div></div></div>
     <p class="org-passive">${ruleIcons(effects[name])}</p>
     <div class="power-rows">${actions}</div>
     ${ready ? '<div id="orgOrder"></div>' : ""}
     <p class="org-note">${tr("影响力上限 8 点。降到 0 时组织解散，已发动的技能仍会结算。")}</p>
     </div>${inscription(name)}`,
  );
  dialog.classList.add("org-panel");
  if (!ready) return;
  const options = Array.from(
    dialog.querySelectorAll<HTMLButtonElement>("button[data-power]"),
  );
  const order = $("orgOrder");
  function choose(k: number) {
    for (const el of options)
      el.setAttribute("aria-pressed", String(Number(el.dataset.power) === k));
    const skill = d.powers[k],
      moves = available("influence", k);
    const value = p.org + skill.change;
    $("orgMeter").innerHTML = influenceMeter(p.org, skill.change);
    const targeted = !!moves[0].b;
    const select = targeted
      ? `<label class="power-target">${tr("技能目标")}<select id="orgTarget"><option value="">${tr("选一个单位")}</option>${moves
          .map((m, j) => {
            const unit = g.p
              .flatMap((side) => side.units)
              .find((u) => u.id === m.b)!;
            return `<option value="${j}">${tr(unit.name)} #${unit.id}　${unit.atk}/${unit.hp}</option>`;
          })
          .join("")}</select></label>`
      : "";
    order.innerHTML =
      select + '<div class="org-result" aria-live="polite"></div>';
    const result = order.querySelector<HTMLElement>(".org-result")!;
    const show = (m?: Move) => {
      const note = m
        ? ruleIcons(forecast(m))
        : tr("选好目标后可查看本次效果。");
      const label = fmt(
        skill.change > 0 ? "积蓄至 {0} 点" : "支付后 {0} 点",
        value,
      );
      result.innerHTML =
        `<div><small class="${value === 0 ? "warning" : ""}">${label}</small><div>${note}</div></div>` +
        (m
          ? command(m, tr("发动") + " · " + tr(skill.name), "primary")
          : btn("", "请先选目标", "primary", true));
    };
    if (!targeted) return show(moves[0]);
    const field = $("orgTarget") as HTMLSelectElement;
    field.onchange = () =>
      show(field.value ? moves[Number(field.value)] : undefined);
    show();
  }
  for (const el of options) el.onclick = () => choose(Number(el.dataset.power));
  const demo =
    lesson !== null &&
    archive.councils.includes(name) &&
    lesson >= archive.lessons.length + archive.battles.length;
  choose(
    demo && availablePowers.some((m) => m.a === 2) ? 2 : availablePowers[0].a,
  );
}
function lessonNames() {
  return [...archive.lessons, ...archive.battles, ...archive.councils];
}
