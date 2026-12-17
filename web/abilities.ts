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
      ? `<span class="edit-action">${icon("shine")}${a.name} ${cost(a.fee || "")} · ${ruleIcons(a.text, true)}</span>`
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
    return `<span class="reduced">筹备 ${cost(c.alternative.fee)}</span>`;
  }
  return fee === c.cost
    ? cost(fee)
    : `<span class="reduced" title="原价 ${c.cost}">↓${cost(fee)}</span>`;
}
function compactRule(c: Card, k: number) {
  const org = organization(c.name);
  if (org) return printedPowers(org, true);
  const a = c.ability,
    alt = c.alternative;
  if (a)
    return `<span class="hand-action">${icon("shine")}${a.name} ${cost(a.fee || "")}</span>${ruleIcons(a.text, true)}`;
  if (alt) {
    const canOnlyPrepare =
      !g.p[0].payments[k] && available("prepare", k).length;
    const label = canOnlyPrepare ? "即出" : badge(modeName(alt.kind), true);
    return `<span class="hand-action">${label} ${cost(canOnlyPrepare ? c.cost : alt.fee)}</span>${ruleIcons(c.rule, true)}`;
  }
  if (c.keywords.length) return keywordRow(c.keywords, true);
  return ruleIcons(description(c.name), true);
}
function discount(n: string, k: number) {
  const c = cards.get(n);
  if (!c || c.land || c.cost === g.p[0].fees[k]) return "";
  return `<p class="discount">原价 ${cost(c.cost)}　当前 ${cost(g.p[0].fees[k])}</p>`;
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
      const label = modeName(kind) + " " + cost(fee);
      const why =
        kind === "prepare" && p.preparing
          ? "正筹备《" + p.preparing.name + "》"
          : "可用资源不足或颜色不符";
      return `<div class="cast-option">${m ? command(m, label, "primary") : btn("", label, "", true)}
      <small>${m ? paymentList(castPayment(m)!) : why}</small></div>`;
    })
    .join("");
  const blocked =
    !moves.length &&
    (!["Main", "Second"].includes(g.phase) || g.actor !== 0 || g.winner !== 2);
  modal(
    n,
    inspect(
      n,
      `<b>${category(n)}　${shown(n)}</b>${cardRules(n)}${resources(0, true)}`,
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
    "筹备 · " + q.name + "　" + q.turns,
    "project",
    false,
    q.name,
  );
}
function projectPanel(side: number) {
  const q = g.p[side].preparing!;
  const when = q.turns === 1 ? "下个" : "接下来第二个";
  modal(
    q.name,
    inspect(
      q.name,
      `<b>筹备中 · 还需 ${q.turns} 回合</b>
    <p>在${side ? "对方" : "我方"}${when}回合开始时自动完成，无须再付费用。</p>${cardRules(q.name)}`,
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
  return `<span class="skill-id">#${u.id}</span><span class="skill-badge">${icon("shine")}${a.name}</span>`;
}
function paymentSummary(p: Payment) {
  return [
    p.lands.length ? p.lands.length + " 地" : "",
    p.gold ? p.gold + " 财富" : "",
  ]
    .filter(Boolean)
    .join(" + ");
}
function forecast(m: Move) {
  return read<string>(engine.preview(g.moves.indexOf(m)));
}
function activationPanel(u: Unit) {
  const a = cards.get(u.name)?.ability;
  if (!a) return "";
  if (u.reason)
    return `<p class="ability-why">${icon("lock")}${a.name} · ${u.reason}</p>`;
  const moves = paidMoves(u.id);
  if (!moves.length) return "";
  const first = moves[0];
  const targeting = first.targets?.length;
  let options = "";
  if (targeting) {
    const ids = new Set(moves.flatMap((m) => m.targets!));
    options =
      `<fieldset><legend>选择 ${targeting} 个压制目标</legend><div class="target-picks">` +
      g.p[1].units
        .filter((v) => ids.has(v.id))
        .map(
          (v) =>
            `<label><input type="checkbox" name="guard" value="${v.id}"><span>${art(v.name)}#${v.id} ${v.name}　${v.atk}/${v.hp}</span></label>`,
        )
        .join("") +
      "</div></fieldset>";
  } else if (moves.length > 1) {
    options =
      `<fieldset><legend>选择支付方式</legend><div class="pay-picks">` +
      moves
        .map(
          (m, i) =>
            `<label><input type="radio" name="payment" value="${i}" ${i === 0 ? "checked" : ""}><span>${paymentSummary(m.payment!)}</span></label>`,
        )
        .join("") +
      "</div></fieldset>";
  }
  const pay = first.payment!;
  const cta = targeting
    ? btn("", "还需选 " + targeting + " 个目标", "primary", true)
    : command(first, "发动 · " + a.name, "primary");
  const tip =
    lesson !== null && archive.lessons[lesson] === u.name
      ? '<div class="lesson-note">领袖演练 · 可继续对战，不影响普通存档。</div>'
      : "";
  return `<section class="activation" data-unit="${u.id}">${tip}${options}
    ${targeting ? "" : `<div class="forecast"><small>本次效果</small><span aria-live="polite">${ruleIcons(forecast(first))}</span></div>`}
    <div class="confirm-order"><div><small>${targeting || moves.length === 1 ? paymentSummary(pay) : "将使用"}</small>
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
      button.textContent = "还需选 " + (limit - ids.length) + " 个目标";
  } else {
    const choice = panel.querySelector<HTMLInputElement>(
      'input[name="payment"]:checked',
    )!;
    chosen = moves[Number(choice.value)];
  }
  button.disabled = !chosen;
  button.dataset.do = chosen ? "do:" + g.moves.indexOf(chosen) : "";
  if (chosen) {
    const effect = panel.querySelector(".forecast span");
    if (effect) effect.innerHTML = ruleIcons(forecast(chosen));
    panel.querySelector("strong")!.textContent = paymentList(chosen.payment!);
    button.textContent = "发动 · " + cards.get(u.name)!.ability!.name;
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
  useAlternate = index === decks.length;
  menu = false;
  album.close();
  dialog.close();
  header();
  board();
  if (index < archive.lessons.length)
    unitPanel(g.p[0].units.find((u) => u.name === name)!.id);
  else if (archive.councils.includes(name)) organizationPanel(0);
}
