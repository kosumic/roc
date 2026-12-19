// Effects follow committed state changes, including the AI's moves. Repainting
// a save, closing an inspector or hovering never repeats a gameplay effect.
type Point = { x: number; y: number };
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
function motionOn() {
  return !reducedMotion.matches && !load<boolean>("roc-still");
}
function center(el: Element): Point {
  const r = el.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
}

function fx(
  point: Point,
  cls: string,
  frames: Keyframe[],
  duration: number,
  delay: number,
  text = "",
) {
  const layer = $("fx");
  const el = document.createElement("span");
  el.className = cls;
  el.textContent = text;
  el.style.left = point.x + "px";
  el.style.top = point.y + "px";
  layer.append(el);
  const anim = el.animate(frames, {
    delay,
    duration,
    easing: "cubic-bezier(.16,.73,.22,1)",
    fill: "both",
  });
  anim.onfinish = () => el.remove();
  return el;
}
function burst(at: Point, delay: number, heavy = false) {
  fx(
    at,
    heavy ? "ring impact" : "ring",
    [
      { opacity: 0.95, transform: "scale(.25)" },
      { opacity: 0, transform: "scale(1.6)" },
    ],
    370,
    delay,
  );
  for (let i = 0; i < 7; i++) {
    const angle = (i * 360) / 7 + 18;
    fx(
      at,
      "spark",
      [
        {
          opacity: 1,
          transform: `rotate(${angle}deg) translateX(6px) scaleX(.5)`,
        },
        {
          opacity: 0,
          transform: `rotate(${angle}deg) translateX(${38 + (i % 3) * 10}px) scaleX(1.5)`,
        },
      ],
      280 + i * 17,
      delay,
    );
  }
}
function strike(from: Point, to: Point, delay: number) {
  const x = to.x - from.x,
    y = to.y - from.y;
  const distance = Math.hypot(x, y);
  const rotation = "rotate(" + Math.atan2(y, x) + "rad)";
  fx(
    from,
    "strike",
    [
      { opacity: 0, transform: rotation + " scaleX(.1)" },
      {
        opacity: 1,
        offset: 0.65,
        transform: rotation + " scaleX(" + distance / 100 + ")",
      },
      {
        opacity: 0,
        transform: rotation + " translateX(" + distance + "px) scaleX(.02)",
      },
    ],
    260,
    delay,
  );
  burst(to, delay + 110, true);
}
function amount(at: Point, delta: number, delay: number, influence = false) {
  fx(
    at,
    influence ? "amount influence" : delta < 0 ? "amount negative" : "amount",
    [
      { opacity: 0, transform: "translate(-50%,0) scale(.6)" },
      {
        opacity: 1,
        offset: 0.2,
        transform: "translate(-50%,-36%) scale(1.18)",
      },
      { opacity: 1, offset: 0.66, transform: "translate(-50%,-66%)" },
      { opacity: 0, transform: "translate(-50%,-110%)" },
    ],
    830,
    delay,
    (influence ? tr("影响力") + " " : "") +
      (delta > 0 ? "+" : "−") +
      Math.abs(delta),
  );
}

// Two automatically resolved steps can arrive in a single action.
const secondHitDelay = 220;
function hitDelay(after: State, index: number) {
  return after.firstStrikes && index >= after.firstStrikes ? secondHitDelay : 0;
}

// Snapshot attack lines before casualties leave the board.
function captureCombat(before: State, after: State) {
  const side = before.active;
  const lines: { from: Point; to: Point; delay: number }[] = [];
  const lastHit = new Map<number, number>();
  const defender = side ? ".mine" : ".rival";
  for (const [i, [id, guard, aim]] of after.strikes.entries()) {
    const delay = hitDelay(after, i);
    lastHit.set(id, delay);
    if (guard) lastHit.set(guard, delay);
    const origin = app.querySelector('[data-do="unit:' + id + '"]');
    const target = app.querySelector(
      guard
        ? '[data-do="unit:' + guard + '"]'
        : defender + (aim === 2 ? " .org" : " .life"),
    );
    if (origin && target)
      lines.push({ from: center(origin), to: center(target), delay });
  }
  // Keep the image at the hit location until the stroke reaches it. The
  // departing copy is decorative, so it cannot take clicks from the new row.
  if (motionOn()) {
    before.p.forEach((p, i) => {
      for (const u of p.units) {
        if (after.p[i].units.some((v) => v.id === u.id)) continue;
        const unit = app.querySelector('[data-do="unit:' + u.id + '"]');
        if (!unit) continue;
        const pos = center(unit);
        const row = unit.parentElement!.getBoundingClientRect();
        if (pos.x < row.left || pos.x > row.right) continue;
        const hit = lastHit.get(u.id);
        const copy = fx(
          pos,
          "depart",
          hit !== undefined
            ? [
                { opacity: 1, filter: "brightness(1.65)" },
                {
                  opacity: 0,
                  filter: "grayscale(1)",
                  transform: "scale(.72) rotate(-7deg)",
                },
              ]
            : [
                { opacity: 0.92 },
                {
                  opacity: 0,
                  transform: "translateY(" + (i ? -62 : 62) + "px) scale(.56)",
                },
              ],
          260,
          hit !== undefined ? 150 + hit : 0,
        );
        const box = unit.getBoundingClientRect();
        copy.style.width = box.width + "px";
        copy.style.height = box.height + "px";
        copy.append(unit.querySelector(".art")!.cloneNode(true));
      }
    });
  }
  return lines;
}

function feedback(
  before: State,
  after: State,
  move: Move,
  lines: ReturnType<typeof captureCombat>,
  organizations: (Point | undefined)[],
  origin?: Point,
) {
  const animate = motionOn();
  const actor = before.actor;
  const result = after.winner !== 2;
  const delay = lines.length ? 155 + lines[lines.length - 1].delay : 45;
  const stagger = Math.min(45, 130 / Math.max(1, lines.length));
  if (after.strikes.length) {
    const playStep = (hits: State["strikes"], start: number) => {
      if (!hits.length) return;
      const engaged = new Set(hits.map(([id]) => id));
      const troops = before.p
        .flatMap((p) => p.units)
        .filter((u) => u.army && engaged.has(u.id));
      const guns = troops.filter((u) =>
        ["野战炮队", "山地炮队", "装甲车队"].includes(u.name),
      ).length;
      if (troops.length)
        void sounds.fire(troops.length - guns, guns > 0, start);
      else sounds.play("strike", 0.05 + start);
    };
    playStep(after.strikes.slice(0, after.firstStrikes), 0);
    playStep(
      after.strikes.slice(after.firstStrikes),
      hitDelay(after, after.firstStrikes) / 1000,
    );
    if (animate)
      lines.forEach(({ from, to, delay }, i) =>
        strike(from, to, delay + stagger * i),
      );
  }
  if (result)
    sounds.play(after.winner === 0 ? "win" : "loss", lines.length ? 0.34 : 0);
  if (before.turn !== after.turn && !result && after.active === 0)
    sounds.play("turn");
  if (move.k === "route" || move.k === "influence") sounds.play("commit");
  else if (move.k === "suppress" && !result) void sounds.fire(0, true);
  else if (
    [
      "play",
      "money",
      "skill",
      "site",
      "govern",
      "command",
      "activate",
      "prepare",
      "reinforce",
    ].includes(move.k)
  ) {
    const p = after.p[actor],
      old = before.p[actor];
    const cue =
      p.lands.length > old.lands.length
        ? "land"
        : p.units.length > old.units.length
          ? "deploy"
          : p.gold > old.gold
            ? "coin"
            : "cast";
    sounds.play(cue, animate ? 0.105 : 0);
  } else if (move.k === "swap" || move.k === "aim" || move.k === "guard")
    sounds.play("order");
  else if (move.k === "discard") sounds.play("cancel");
  if (
    after.p.some(
      (p, i) =>
        p.gold < before.p[i].gold ||
        p.lands.some(
          ([, tap], j) => tap && before.p[i].lands[j]?.[1] === false,
        ),
    )
  ) {
    sounds.play("pay");
  }
  if (!animate) return;

  const player = (i: number) => (i ? ".rival" : ".mine");
  if (
    [
      "site",
      "route",
      "govern",
      "influence",
      "command",
      "activate",
      "suppress",
      "prepare",
      "reinforce",
    ].includes(move.k)
  ) {
    const commit = move.k === "route",
      p = after.p[actor],
      d = decks[p.f];
    const source = before.p[actor].units.find((u) => u.id === move.a);
    const text =
      move.k === "influence"
        ? d.org + " · " + d.powers[move.a].name
        : move.k === "activate" || move.k === "suppress"
          ? source!.name + " · " + cards.get(source!.name)!.ability!.name
          : move.k === "prepare"
            ? "筹备 · " + p.preparing!.name
            : move.k === "reinforce"
              ? "增援"
              : move.k === "site"
                ? cards.get(p.lands[move.a][0])!.ability!.name
                : move.k === "command"
                  ? "蒋介石 · 指挥"
                  : commit
                    ? d.routes[move.a].name
                    : d.routes[move.a].order;
    const where = app.querySelector(".middle")!;
    const at = center(where);
    fx(
      at,
      "strategy-fx",
      [
        { opacity: 0, transform: "translate(-50%,-50%) scale(1.6)" },
        {
          opacity: 1,
          transform: "translate(-50%,-50%) scale(.96)",
          offset: 0.16,
        },
        { opacity: 1, transform: "translate(-50%,-50%) scale(1)", offset: 0.7 },
        { opacity: 0, transform: "translate(-50%,-74%) scale(1.04)" },
      ],
      commit ? 930 : 650,
      20,
      tr(actor ? "对方" : "我方") +
        " · " +
        (commit ? tr("定策") + " · " : "") +
        eventText(text),
    );
    if (commit)
      burst(center(app.querySelector(player(actor) + " .route-chip")!), 85);
    if (move.city !== undefined) {
      const seal = app.querySelector(
        `[data-do="land:${actor}:${move.city}"] .county-seal`,
      );
      if (seal && motionOn())
        seal.animate(
          [
            { transform: "scale(1.8) rotate(-12deg)", opacity: 0 },
            { transform: "scale(.9)", opacity: 1, offset: 0.65 },
            { transform: "scale(1)" },
          ],
          { duration: 320, easing: "ease-out" },
        );
    }
  }
  for (let i = 0; i < 2; i++) {
    const old = before.p[i],
      p = after.p[i];
    const selector = player(i);
    const side = app.querySelector(".side" + selector)!;
    const life = side.querySelector(".life")!;
    if (p.life !== old.life) amount(center(life), p.life - old.life, delay);
    if (p.org !== old.org)
      amount(
        organizations[i] ?? center(side.querySelector(".org") ?? side),
        p.org - old.org,
        delay,
        true,
      );
    if (p.gold !== old.gold)
      amount(center(side.querySelector(".wealth")!), p.gold - old.gold, delay);
    const lands = side.querySelectorAll<HTMLElement>(".land");
    p.lands.forEach(([, tap], j) => {
      if (old.lands[j] && tap !== old.lands[j][1]) {
        lands[j].animate(
          [
            { filter: "brightness(1.8)", transform: "rotate(0deg)" },
            { transform: tap ? "rotate(7deg)" : "rotate(-4deg)", offset: 0.36 },
            { filter: "brightness(1)", transform: "rotate(0deg)" },
          ],
          { duration: 360 },
        );
      }
    });
    const added: Element[] = [];
    if (p.lands.length > old.lands.length) added.push(lands[lands.length - 1]);
    for (const u of p.units) {
      const prev = old.units.find((v) => v.id === u.id);
      const el = app.querySelector('[data-do="unit:' + u.id + '"]')!;
      if (!prev) added.push(el);
      else if (
        u.keywords.some((name) => !prev.keywords.includes(name)) ||
        u.atk > prev.atk ||
        (move.k === "suppress" && u.tap && !prev.tap)
      )
        burst(center(el), 30);
    }
    if (!old.org && p.org) added.push(side.querySelector(".org")!);
    if (p.assets.length > old.assets.length)
      added.push(
        side.querySelector('[data-do="asset:' + p.assets.at(-1) + '"]')!,
      );
    added.forEach((el, n) => {
      const area = el.parentElement!;
      const box = area.getBoundingClientRect();
      if (center(el).x > box.right) area.scrollLeft = area.scrollWidth;
      const to = center(el);
      const from =
        i === actor && origin ? origin : center(side.querySelector(".leader")!);
      // The floating copy is outside the scroll container. The actual card
      // remains at its legal hit location throughout the animation.
      const dx = from.x - to.x,
        dy = from.y - to.y;
      const flying = fx(
        to,
        "flight",
        [
          {
            transform: `translate(${dx}px,${dy}px) scale(.6) rotate(-6deg)`,
            opacity: 0.75,
          },
          { transform: "translate(0,0) scale(1)", opacity: 0 },
        ],
        240,
        n * 45,
      );
      const picture = el.querySelector(".art");
      if (picture) flying.append(picture.cloneNode(true));
      el.animate(
        [
          {
            opacity: 0,
            transform: "scale(.8) translateY(" + (i ? -22 : 22) + "px)",
          },
          { opacity: 1, transform: "scale(1.07)", offset: 0.67 },
          { transform: "scale(1)" },
        ],
        { duration: 290, delay: n * 45, fill: "backwards" },
      );
      burst(to, 125 + n * 45);
    });
  }
  if (before.turn !== after.turn) {
    app.querySelector(".middle b")?.animate(
      [
        { opacity: 0, transform: "translateY(-8px)" },
        { opacity: 1, transform: "none" },
      ],
      { duration: 260 },
    );
  }
  const received =
    after.p[0].hand.length -
    before.p[0].hand.length +
    Number(actor === 0 && isCast(move));
  if (received > 0) {
    const hand = Array.from(app.querySelectorAll(".gamecard")).slice(-received);
    hand.forEach((card, i) =>
      card.animate(
        [
          { opacity: 0.3, transform: "translateX(32px) rotate(4deg)" },
          { opacity: 1, transform: "none" },
        ],
        { duration: 260, delay: i * 40, fill: "backwards" },
      ),
    );
  }
}
