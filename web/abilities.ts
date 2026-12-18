// A payment option names an engine move. The client never edits resources,
// generates troops or infers legal combinations of colours and wealth.
function modeName(kind: "prepare" | "reinforce"): "筹备" | "增援";
function modeName(kind: string): string;
function modeName(kind: string) {
  return kind === "prepare"
    ? "筹备"
    : kind === "reinforce"
      ? "增援"
      : "立即打出";
}
function isCast(m: Move) {
  return ["play", "prepare", "reinforce"].includes(m.k);
}
function castPayment(m: Move) {
  return m.k === "play" ? g.p[0].payments[m.a] : m.payment;
}
function editRules(c: Card) {
  const org = organization(c.name);
  if (org) return ruleIcons(effects[c.name], true) + printedPowers(org, true);
  const passive = c.rule || effects[c.name],
    a = c.ability,
    alt = c.alternative;
  return (
    keywordRow(c.keywords, true) +
    (passive ? " · " + ruleIcons(passive, true) : "") +
    (a
      ? `<span class="edit-action">${icon("shine")}${tr(a.name)} ${cost(a.fee || "")} · ${ruleIcons(a.text, true)}</span>`
      : "") +
    (alt
      ? `<span class="edit-action">${badge(modeName(alt.kind), true)} ${cost(alt.fee)}${alt.kind === "prepare" ? "" : " · " + ruleIcons(alt.text, true)}</span>`
      : "")
  );
}
function handPrice(c: Card, k: number) {
  if (c.land) return cityColors(c);
  const fee = g.p[0].fees[k];
  if (c.alternative && !g.p[0].payments[k] && available("prepare", k).length) {
    return `<span class="reduced">${tr("筹备")} ${cost(c.alternative.fee)}</span>`;
  }
  return fee === c.cost
    ? cost(fee)
    : `<span class="reduced" title="${tr("原价")} ${feeText(c.cost)}">↓${cost(fee)}</span>`;
}
function compactRule(c: Card, k: number) {
  const org = organization(c.name);
  if (org) return printedPowers(org, true);
  const a = c.ability,
    alt = c.alternative;
  if (a)
    return `<span class="hand-action">${icon("shine")}${tr(a.name)} ${cost(a.fee || "")}</span>${ruleIcons(a.text, true)}`;
  if (alt) {
    const canOnlyPrepare =
      !g.p[0].payments[k] && available("prepare", k).length;
    const label = canOnlyPrepare ? tr("即出") : badge(modeName(alt.kind), true);
    return `<span class="hand-action">${label} ${cost(canOnlyPrepare ? c.cost : alt.fee)}</span>${ruleIcons(c.rule, true)}`;
  }
  if (c.keywords.length) return keywordRow(c.keywords, true);
  return ruleIcons(description(c.name), true);
}
function discount(n: string, k: number) {
  const c = cards.get(n);
  if (!c || c.land || c.cost === g.p[0].fees[k]) return "";
  return `<p class="discount">${tr("原价")} ${cost(c.cost)}　${tr("当前")} ${cost(g.p[0].fees[k])}</p>`;
}
function castPanel(k: number, moves: Move[]) {
  const p = g.p[0],
    n = p.hand[k],
    c = cards.get(n)!,
    alt = c.alternative!;
  const options = ["play", alt.kind]
    .map((kind) => {
      const m = moves.find((row) => row.k === kind);
      const fee = kind === "play" ? p.fees[k] : alt.fee;
      const label = tr(modeName(kind)) + " " + cost(fee);
      const why =
        kind === "prepare" && p.preparing
          ? fmt("正筹备《{0}》", tr(p.preparing.name))
          : "可用资源不足或颜色不符";
      return `<div class="cast-option">${m ? command(m, label, "primary") : btn("", label, "", true)}
      <small>${m ? paymentList(castPayment(m)!) : tr(why)}</small></div>`;
    })
    .join("");
  const blocked =
    !moves.length &&
    (!["Main", "Second"].includes(g.phase) || g.actor !== 0 || g.winner !== 2);
  modal(
    n,
    inspect(
      n,
      `<b>${tr(category(n))}　${shown(n)}</b>${cardRules(n)}${resources(0, true)}`,
      blocked
        ? `<p class="ability-why">${unavailableReason(k)}</p>`
        : `<div class="cast-options">${options}</div>`,
    ),
  );
}
function projectChip(side: number) {
  const q = g.p[side].preparing;
  if (!q) return "";
  return btn(
    "project:" + side,
    tr("筹备") + " · " + tr(q.name) + "　" + q.turns,
    "project",
    false,
    q.name,
  );
}
function projectPanel(side: number) {
  const q = g.p[side].preparing!;
  const when =
    q.turns === 1
      ? side
        ? "对方下个"
        : "我方下个"
      : side
        ? "对方接下来第二个"
        : "我方接下来第二个";
  modal(
    q.name,
    inspect(
      q.name,
      `<b>${fmt("筹备中 · 还需 {0} 回合", q.turns)}</b>
    <p>${fmt("在{0}回合开始时自动完成，无须再付费用。", tr(when))}</p>${cardRules(q.name)}`,
    ),
  );
}

function paidMoves(id: number) {
  return [...available("activate", id), ...available("suppress", id)];
}
function skillReady(u: Unit) {
  if (!cards.get(u.name)?.ability) return false;
  return (
    paidMoves(u.id).length > 0 ||
    available("money", u.id).length > 0 ||
    (u.name === "蒋介石" && available("command").length > 0)
  );
}
function skillBadge(u: Unit) {
  const a = cards.get(u.name)!.ability!;
  return `<span class="skill-id">#${u.id}</span><span class="skill-badge">${icon("shine")}${tr(a.name)}</span>`;
}
function paymentSummary(p: Payment) {
  return [
    p.lands.length
      ? p.lands.length === 1
        ? tr("1 地")
        : fmt("{0} 地", p.lands.length)
      : "",
    p.gold ? fmt("{0} 财富", p.gold) : "",
  ]
    .filter(Boolean)
    .join(" + ");
}
function forecast(m: Move) {
  return eventText(read<string>(engine.preview(g.moves.indexOf(m))));
}
function countyRule(index: number) {
  const city = cards.get(g.p[0].lands[index][0])!;
  const a = city.ability!;
  return `<b>${tr(city.name)} · ${tr(a.name)}</b>　${ruleIcons(cityRuleText(a))}`;
}
function countyOptions(moves: Move[]) {
  const first = moves[0];
  if (first.city === undefined) return "";
  const labels = moves
    .filter((m) => m.b === first.b)
    .map((m) => {
      const [city] = g.p[0].lands[m.city!];
      return `<label><input type="radio" name="county" value="${m.city}" ${m === first ? "checked" : ""}>
      <span>${art(city)}<b>${tr(city)}</b></span></label>`;
    });
  return `<fieldset><legend>${tr("选择自治城市")}</legend>
    <div class="county-picks">${labels.join("")}</div>
    <div class="county-rule" aria-live="polite">${countyRule(first.city)}</div></fieldset>`;
}
function activationPanel(u: Unit) {
  const a = cards.get(u.name)?.ability;
  if (!a) return "";
  if (u.reason)
    return `<p class="ability-why">${icon("lock")}${tr(a.name)} · ${eventText(u.reason)}</p>`;
  const moves = paidMoves(u.id);
  if (!moves.length) return "";
  const first = moves[0];
  const targeting = first.targets?.length;
  const prices = moves.filter((m) => m.city === first.city);
  let options = countyOptions(moves);
  if (targeting) {
    const ids = new Set(moves.flatMap((m) => m.targets!));
    options =
      `<fieldset><legend>${fmt("选择 {0} 个压制目标", targeting)}</legend><div class="target-picks">` +
      g.p[1].units
        .filter((v) => ids.has(v.id))
        .map(
          (v) =>
            `<label><input type="checkbox" name="guard" value="${v.id}"><span>${art(v.name)}#${v.id} ${tr(v.name)}　${v.atk}/${v.hp}</span></label>`,
        )
        .join("") +
      "</div></fieldset>";
  } else if (prices.length > 1) {
    options +=
      `<fieldset><legend>${tr("选择支付方式")}</legend><div class="pay-picks">` +
      prices
        .map(
          (m, i) =>
            `<label><input type="radio" name="payment" value="${m.b}" ${i === 0 ? "checked" : ""}><span>${paymentSummary(m.payment!)}</span></label>`,
        )
        .join("") +
      "</div></fieldset>";
  }
  const pay = first.payment!;
  const cta = targeting
    ? btn("", fmt("还需选 {0} 个目标", targeting), "primary", true)
    : command(first, tr("发动") + " · " + tr(a.name), "primary");
  const guidance =
    first.city !== undefined &&
    g.p[0].sitesUsed === 1 &&
    !g.p[0].autonomous.some(Boolean)
      ? "已发动一城。试选福州或南宁，再点带印的城市发动。"
      : "可继续对战，不影响普通存档。";
  const tip =
    lesson !== null && archive.lessons[lesson] === u.name
      ? `<div class="lesson-note">${tr("领袖演练")} · ${tr(guidance)}</div>`
      : "";
  return `<section class="activation" data-unit="${u.id}">${tip}${options}
    ${targeting ? "" : `<div class="forecast"><small>${tr("本次效果")}</small><span aria-live="polite">${ruleIcons(forecast(first))}</span></div>`}
    <div class="confirm-order"><div><small>${targeting || prices.length === 1 ? paymentSummary(pay) : tr("将使用")}</small>
      <strong aria-live="polite">${paymentList(pay)}</strong></div>${cta}</div>
    </section>`;
}
// Changing the payment or targets only changes the preview. Confirmation is
// the same single indexed command used by the AI, replay and keyboard.
function updateActivation(event: Event) {
  const panel = (event.target as Element).closest<HTMLElement>(".activation");
  if (!panel) return;
  const id = Number(panel.dataset.unit);
  const moves = paidMoves(id);
  const u = g.p[0].units.find((v) => v.id === id)!;
  const button = panel.querySelector<HTMLButtonElement>("button[data-do]")!;
  let chosen: Move | undefined;
  if (moves[0].targets) {
    const limit = moves[0].targets.length;
    const choices = [
      ...panel.querySelectorAll<HTMLInputElement>('input[name="guard"]'),
    ];
    const ids = choices
      .filter((el) => el.checked)
      .map((el) => Number(el.value));
    for (const el of choices) el.disabled = !el.checked && ids.length === limit;
    chosen = moves.find((m) => m.targets!.every((v) => ids.includes(v)));
    if (!chosen)
      button.textContent = fmt("还需选 {0} 个目标", limit - ids.length);
  } else {
    const payment = panel.querySelector<HTMLInputElement>(
      'input[name="payment"]:checked',
    );
    const county = panel.querySelector<HTMLInputElement>(
      'input[name="county"]:checked',
    );
    const coins = payment ? Number(payment.value) : moves[0].b;
    const city = county ? Number(county.value) : undefined;
    chosen = moves.find((m) => m.b === coins && m.city === city);
    if (city !== undefined)
      panel.querySelector(".county-rule")!.innerHTML = countyRule(city);
  }
  button.disabled = !chosen;
  button.dataset.do = chosen ? "do:" + g.moves.indexOf(chosen) : "";
  if (chosen) {
    const effect = panel.querySelector(".forecast span");
    if (effect) effect.innerHTML = ruleIcons(forecast(chosen));
    panel.querySelector(".confirm-order strong")!.textContent = paymentList(
      chosen.payment!,
    );
    button.textContent =
      tr("发动") + " · " + tr(cards.get(u.name)!.ability!.name);
  }
}

function startLesson(index: number) {
  const name = lessonNames()[index];
  if (!name) return;
  const state = engine.practice(index);
  if (!state) return toast("演练暂时无法载入");
  g = read<State>(state);
  save = null;
  lesson = index;
  selected = g.p[0].f;
  if (index < archive.lessons.length) rosters[selected] = index;
  menu = false;
  album.close();
  dialog.close();
  header();
  board();
  if (index < archive.lessons.length)
    unitPanel(g.p[0].units.find((u) => u.name === name)!.id);
  else if (archive.councils.includes(name)) organizationPanel(0);
}
