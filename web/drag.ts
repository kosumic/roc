// Use the same legal moves as the click menus. A pointer gesture never
// assigns a target until release, so cancelling cannot spend resources.
type Drop = { element: HTMLElement; move: Move };
type Gesture = {
  pointer: number;
  source: HTMLButtonElement;
  x: number;
  y: number;
  drops: Drop[];
  held?: HTMLElement;
  over?: Drop;
  hint: string;
  precise: boolean;
};

function destinations(source: HTMLButtonElement): Drop[] {
  const [kind, rawId] = source.dataset.do!.split(":");
  const id = Number(rawId);
  const moves = kind === "unit" ? unitOrders(id) : cardMoves(id);
  return moves.map((move) => {
    let selector = ".battlefield";
    if (move.k === "aim") {
      selector = move.b === 1 ? ".rival .leader" : ".rival .org";
    } else if (move.b) {
      selector = '[data-do="unit:' + move.b + '"]';
    }
    return { element: app.querySelector<HTMLElement>(selector)!, move };
  });
}

function needsChoice(m: Move) {
  return isCast(m) && !!cards.get(g.p[0].hand[m.a])?.alternative;
}
function dragHint(m: Move) {
  if (needsChoice(m)) return "松开选择出牌方式";
  switch (m.k) {
    case "aim":
      return "拖到对方政权或组织";
    case "guard":
      return "拖到进攻者，可与其他单位合挡";
    case "swap":
      return g.swaps.includes(m.a) ? "松开保留这张牌" : "松开标记换牌";
    case "discard":
      return "松开弃置这张手牌";
    default:
      return m.b ? "拖到高亮单位" : fmt("松开{0}", eventText(m.label));
  }
}

function bindBoardGestures() {
  let gesture: Gesture | undefined;
  let suppressClick = false;
  let holdTimer = 0;
  let frame = 0;
  let px = 0,
    py = 0;
  const field = (selector: string) => app.querySelector<HTMLElement>(selector);
  function preview(source?: HTMLElement) {
    app
      .querySelectorAll(".paying")
      .forEach((el) => el.classList.remove("paying"));
    if (
      !source?.matches(".gamecard.ready, .unit.armed-unit") ||
      g.phase === "Discard"
    )
      return;
    const index = Number(source.dataset.do!.split(":")[1]);
    const move = source.matches(".unit")
      ? paidMoves(index)[0]
      : cardMoves(index)[0];
    const plan = move && castPayment(move);
    if (!plan) return;
    for (const j of plan.lands)
      field('[data-do="land:0:' + j + '"]')?.classList.add("paying");
    if (plan.gold) field(".mine .wealth")?.classList.add("paying");
  }

  function cancel() {
    clearTimeout(holdTimer);
    const d = gesture;
    if (!d) return;
    gesture = undefined;
    cancelAnimationFrame(frame);
    if (d.source.hasPointerCapture(d.pointer))
      d.source.releasePointerCapture(d.pointer);
    d.held?.remove();
    d.source.classList.remove("origin");
    d.drops.forEach(({ element }) =>
      element.classList.remove("legal-drop", "over-drop"),
    );
    document.body.classList.remove("dragging");
    preview();
  }

  function hover(d: Gesture) {
    const hit = document.elementFromPoint(px, py);
    const drop = d.drops.find(({ element }) => element.contains(hit));
    if (drop !== d.over) {
      d.over?.element.classList.remove("over-drop");
      d.over = drop;
      drop?.element.classList.add("over-drop");
    }
    const ghost = d.held!;
    ghost.classList.toggle("valid", !!drop);
    const label = ghost.querySelector("strong")!;
    const hint =
      drop && d.precise
        ? fmt(
            "松开{0}",
            eventText(drop.move.label) +
              (drop.move.k === "guard" ? " #" + drop.move.b : ""),
          )
        : drop
          ? d.hint
          : d.precise
            ? d.hint
            : "拖至战场 · 移回取消";
    const gold =
      drop &&
      isCast(drop.move) &&
      !needsChoice(drop.move) &&
      castPayment(drop.move)?.gold;
    const message = gold
      ? fmt("{0} · 消耗 {1} 枚财富", tr(hint), gold)
      : tr(hint);
    if (label.textContent !== message) label.textContent = message;
    const left = Math.max(
      4,
      Math.min(innerWidth - ghost.offsetWidth - 4, px - ghost.offsetWidth / 2),
    );
    const top = py - ghost.offsetHeight - 20;
    ghost.style.left = left + "px";
    ghost.style.top = (top < 0 ? py + 22 : top) + "px";
    if (d.precise) {
      const r = d.source.getBoundingClientRect();
      const x = r.left + r.width / 2,
        y = r.top + r.height / 2;
      ghost
        .querySelector("path")!
        .setAttribute("d", `M${x},${y} Q${x},${py} ${px},${py}`);
      ghost.querySelector("circle")!.setAttribute("cx", String(px));
      ghost.querySelector("circle")!.setAttribute("cy", String(py));
    }
  }

  // Targets may be outside the viewport or at the end of a crowded row.
  function scrollEdges() {
    const d = gesture;
    if (!d?.held) return;
    const edge = (pos: number, limit: number) =>
      pos < 26 ? -8 : pos > limit - 26 ? 8 : 0;
    const dy = edge(py, innerHeight);
    if (dy) window.scrollBy(0, dy);
    const row = document
      .elementFromPoint(px, py)
      ?.closest<HTMLElement>(".lineup");
    if (row && d.precise) {
      const r = row.getBoundingClientRect();
      row.scrollLeft += edge(px - r.left, r.width);
    }
    if (dy || row) hover(d);
    frame = requestAnimationFrame(scrollEdges);
  }

  function lift(d: Gesture) {
    clearTimeout(holdTimer);
    sounds.play("lift");
    suppressClick = true;
    const ghost = document.createElement("div");
    ghost.className = "drag-ghost";
    ghost.setAttribute("aria-hidden", "true");
    if (d.precise) {
      ghost.innerHTML = '<svg class="tether"><path/><circle r="9"/></svg>';
    } else {
      const card = d.source.cloneNode(true) as HTMLElement;
      card.removeAttribute("data-do");
      card.tabIndex = -1;
      ghost.append(card);
    }
    ghost.append(document.createElement("strong"));
    document.body.append(ghost);
    d.held = ghost;
    d.source.classList.add("origin");
    d.drops.forEach(({ element }) => element.classList.add("legal-drop"));
    document.body.classList.add("dragging");
    frame = requestAnimationFrame(scrollEdges);
  }

  for (const event of ["pointerover", "focusin"])
    app.addEventListener(event, (e) => {
      if (!gesture)
        preview(
          (e.target as Element).closest<HTMLElement>(".gamecard, .unit") ??
            undefined,
        );
    });
  for (const event of ["pointerout", "focusout"])
    app.addEventListener(event, () => {
      if (!gesture) preview();
    });

  document.addEventListener("pointerdown", (e) => {
    if (!e.isPrimary) return;
    suppressClick = false;
    if (
      menu ||
      dialog.open ||
      album.open ||
      e.button !== 0 ||
      gesture ||
      (e.target as Element).closest("[data-keyword]")
    )
      return;
    const source = (e.target as Element).closest<HTMLButtonElement>(
      "button.draggable",
    );
    if (!source) return;
    const drops = destinations(source);
    if (!drops.length) return;
    const m = drops[0].move;
    gesture = {
      pointer: e.pointerId,
      source,
      x: e.clientX,
      y: e.clientY,
      drops,
      hint: dragHint(m),
      precise: !!m.b,
    };
    preview(source);
    // Opening hands swap on a short tap. A stationary hold reads the card
    // without writing a swap to the replay or affecting horizontal scrolling.
    if (m.k === "swap" && e.pointerType !== "mouse") {
      holdTimer = window.setTimeout(() => {
        if (gesture?.source !== source || gesture.held) return;
        suppressClick = true;
        openAlbum(source.dataset.print);
      }, 470);
    }
    if (e.isTrusted) source.setPointerCapture(e.pointerId);
  });
  document.addEventListener("pointermove", (e) => {
    const d = gesture;
    if (!d || e.pointerId !== d.pointer) return;
    px = e.clientX;
    py = e.clientY;
    if (!d.held) {
      const dx = Math.abs(px - d.x),
        dy = Math.abs(py - d.y);
      if (Math.hypot(dx, dy) < 8) return;
      // Leave horizontal touch movement to the hand's native swipe.
      if (e.pointerType === "touch" && dx > dy) {
        cancel();
        return;
      }
      lift(d);
    }
    hover(d);
  });
  document.addEventListener("pointerup", (e) => {
    const d = gesture;
    if (!d || e.pointerId !== d.pointer) return;
    if (!d.held) {
      cancel();
      return;
    }
    px = e.clientX;
    py = e.clientY;
    hover(d);
    const move = d.over?.move;
    cancel();
    if (move && needsChoice(move)) chooseCard(move.a);
    else if (move) advance(g.moves.indexOf(move), { x: px, y: py });
    else {
      sounds.play("cancel");
      toast("已取消");
    }
  });
  // Captured drags can produce a synthetic click on the source after release.
  document.addEventListener(
    "click",
    (e) => {
      if (suppressClick && e.detail !== 0) {
        e.stopImmediatePropagation();
        e.preventDefault();
        suppressClick = false;
      }
    },
    true,
  );
  document.addEventListener("pointercancel", (e) => {
    if (e.pointerId === gesture?.pointer) cancel();
  });
  document.addEventListener("lostpointercapture", (e) => {
    if (e.target === gesture?.source && e.pointerId === gesture?.pointer)
      cancel();
  });
  document.addEventListener("keydown", (e) => {
    if (gesture && e.key === "Escape") {
      e.preventDefault();
      cancel();
    }
  });
  window.addEventListener("blur", cancel);
  window.addEventListener("resize", cancel);
  return cancel;
}
