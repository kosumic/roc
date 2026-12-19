// Original 24-unit silhouettes. Names remain plain text in the engine, search
// index and announcements. Only the visible rule text is typeset with seals.
const keywords = {
  警戒: {
    path: "M.5 12Q12-4 23.5 12Q12 28 .5 12ZM6.5 12a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
    tip: "进攻时无须横置。若仍未横置，对方回合可以阻挡。",
  },
  迅捷: {
    path: "M13 1H21L14 10H21L6 23L10 14H4ZM2 4H10L8.5 6H1ZM1 9H6.5L5 11H0Z",
    tip: "登场当回合就能进攻，也能立即发动需要横置自身的技能。迅捷不会解除守军。",
  },
  空军: {
    path: "M12 1Q14 1 14 7V8L23 13V16L14 13V18L17 20V22L12 21L7 22V20L10 18V13L1 16V13L10 8V7Q10 1 12 1Z",
    tip: "进攻时只有空军或防空单位能阻挡。防守时既能拦截空军，也能阻挡地面单位。",
  },
  防空: {
    path: "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 5a7 7 0 1 0 0 14a7 7 0 1 0 0-14M11 0H13V3H11ZM11 5H13V8H11ZM11 16H13V19H11ZM11 21H13V24H11ZM0 11H3V13H0ZM5 11H8V13H5ZM16 11H19V13H16ZM21 11H24V13H21ZM12 10a2 2 0 1 0 0 4a2 2 0 1 0 0-4",
    tip: "可以阻挡空军和地面单位。自己进攻时仍是地面单位。",
  },
  守军: {
    path: "M2 3H6V7H10V3H14V7H18V3H22V10L20 12V19H22V22H15V16a3 3 0 0 0-6 0V22H2V19H4V12L2 10Z",
    tip: "不能进攻，可以正常阻挡和反击。守军本身不能拦截空军。",
  },
  掠夺: {
    path: "M12 22L3 13C-4 5 6-2 12 5C18-2 28 5 21 13ZM10.5 7V11H7V14H10.5V17.5H13.5V14H17V11H13.5V7Z",
    tip: "每造成 1 点战斗伤害，己方同时恢复 1 点统治力。反击也算，被防止的伤害不算。",
  },
  先攻: {
    path: "M7 2H14L23 12L14 22H7L16 12ZM1 6H8L10 8H1ZM1 11H12L13 12L12 13H1ZM1 16H10L8 18H1Z",
    tip: "在普通伤害前先打一次。此时阵亡的单位不能再造成普通伤害。",
  },
  连击: {
    path: "M1 2H7L15 12L7 22H1L9 12ZM10 2H16L24 12L16 22H10L18 12Z",
    tip: "先攻时打一次，存活到普通伤害时再打一次。被挡后即使阻挡者全灭，仍须有铁蹄才能打到原目标。",
  },
  铁蹄: {
    path: "M2 2H8L7 12Q7 17 12 17Q17 17 17 12L16 2H22L23 12C23 26 1 26 1 12ZM3.5 6h2v2h-2ZM18.5 6h2v2h-2ZM3 12h2v2h-2ZM19 12h2v2h-2ZM6 17h2v2H6ZM16 17h2v2h-2ZM11 19h2v2h-2Z",
    tip: "给每个阻挡者分够致命伤害后，余下的可打到原目标。若阻挡者全部离场，全部伤害打到原目标。",
  },
  合攻: {
    path: "M12 1l7 7h-5v4l8 6v5l-10-7.5L2 23v-5l8-6V8H5Z",
    tip: "至少两支己方军队进攻同一目标。确认进攻时生效，分攻政权与组织要分别计数。",
  },
  保护: {
    path: "M12 1L21 4V11Q21 18 12 23Q3 18 3 11V4ZM12 5L10.3 9L6 9.5L9.3 12.4L8.5 17L12 14.6L15.5 17L14.7 12.4L18 9.5L13.7 9Z",
    tip: "本回合免受所有伤害，且不能成为对方即时牌的目标。仍能正常攻击和反击。",
  },
  不能阻挡: {
    path: "M12 1L19 3.4L4.5 17Q2.7 14 3 4ZM21 7V11Q21 18 12 23L8 20ZM1 21L21 1L23 3L3 23Z",
    tip: "可以进攻，不能被指派为阻挡者。",
  },
  临时: {
    path: "M4 2H20V5H18V8L14 12L18 16V19H20V22H4V19H6V16L10 12L6 8V5H4ZM8 5V7L12 11L16 7V5ZM8 19H16L12 15Z",
    tip: "本回合结束时离场，不能留到下回合。",
  },
  遗志: {
    path: "M8 15Q1 11 8 4Q7 8 10 8Q14 6 12 0Q22 8 16 15ZM5 16H19L17 19H14L13 24H11L10 19H7Z",
    tip: "阵亡时触发后面的效果。被撤回或牺牲时不会触发。",
  },
  动员: {
    path: "M2 22V2H5V22ZM7 3Q11 0 15 3T23 3L20 8L23 13Q19 16 15 13T7 13ZM7 21V18H17V21Z",
    tip: "按牌面条件减少通用费用。手牌直接显示当前费用。",
  },
  筹备: {
    path: "M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0M4.5 12a7.5 7.5 0 1 0 15 0a7.5 7.5 0 1 0-15 0M11 6H13.5V11.5L17 14L15.5 16L11 13Z",
    tip: "先支付较低的费用，在第二个己方回合开始时免费结算。同时只能筹备一张牌。",
  },
  增援: {
    path: "M9.5 2H14.5V8H22V13H14.5V18H9.5V13H2V8H9.5ZM2 16L7 18V21L2 19ZM22 16L17 18V21L22 19Z",
    tip: "改付图标旁的总费用，同时获得基础效果和额外效果。",
  },
};
type Keyword = keyof typeof keywords;
const keywordNames = Object.keys(keywords) as Keyword[];
const keywordLabels = languages.map(
  (_, index) => new Map(keywordNames.map((k) => [aliases(k)[index], k])),
);
const keywordPatterns = keywordLabels.map((labels, index) => {
  const terms = [...labels.keys()].map(regexLiteral).join("|");
  return new RegExp(
    index === 1 ? "\\b(?:" + terms + ")\\b" : "《[^》]+》|「[^」]+」|" + terms,
    "g",
  );
});

function emblem(name: Keyword) {
  return `<svg aria-hidden="true" viewBox="0 0 24 24" fill="currentColor"><path fill-rule="evenodd" d="${keywords[name].path}"/></svg>`;
}

// In hand, lineup and deck editor the outer card is already a button. Keep
// one tab stop there and give keyboard users the whole set on card focus.
function badge(name: Keyword, embedded = false, source = "") {
  const attrs = `class="keyword" data-keyword="${name}" title="" aria-label="${tr(name)}" aria-description="${tr(keywords[name].tip)}"${source ? ` data-source="${source}"` : ""}`;
  return embedded
    ? `<span role="img" ${attrs}>${emblem(name)}</span>`
    : `<button type="button" ${attrs}>${emblem(name)}</button>`;
}
function keywordRow(names: Keyword[], embedded = false, unit?: Unit) {
  if (!names.length) return "";
  const marks = names.map((name) => {
    const fromWu =
      unit && name === "警戒" && !cards.get(unit.name)?.keywords.includes(name);
    return badge(name, embedded, fromWu ? "吴佩孚 · 本次进攻" : "");
  });
  return `<span class="keyword-row">${marks.join("")}</span>`;
}
function ruleIcons(text: string, embedded = false) {
  return tr(text)
    .replaceAll("遗志 · 阵亡时", "遗志 · ")
    .replace(keywordPatterns[language], (word) => {
      const key = keywordLabels[language].get(word);
      return key ? badge(key, embedded) : word;
    })
    .replaceAll("</button>。", "</button>\u2060。");
}
function searchableRules(name: string) {
  const rules = description(name);
  return [
    rules,
    rules.includes(tr("铁蹄")) ? "践踏 突破" : "",
    rules.includes(tr("迅捷")) ? "敏捷 登场即可攻击" : "",
    rules.includes(tr("掠夺")) ? "系命" : "",
    rules.includes(tr("空军")) ? "飞行" : "",
    rules.includes(tr("防空")) ? "延势" : "",
    rules.includes(tr("守军")) ? "不能进攻 不能攻击" : "",
    rules.includes(tr("警戒")) ? "进攻无须横置 攻击无须横置" : "",
  ].join(" ");
}
function keywordGuide() {
  return `<h3>${tr("技能图标")}</h3><p>${tr("悬停、点按图标或用 Tab 键聚焦，查看技能说明。")}</p>
    <div class="keyword-guide">${keywordNames.map((name) => `<span>${badge(name)}${tr(name)}</span>`).join("")}</div>`;
}

function bindKeywords() {
  const tip = document.createElement("div");
  tip.className = "keyword-tip";
  tip.setAttribute("role", "tooltip");
  // Enter the top layer above either dialog and escape scrolling card rows.
  if ("showPopover" in tip) tip.popover = "manual";
  let anchor: HTMLElement | undefined;
  let leaving = 0;
  const dismiss = () => {
    clearTimeout(leaving);
    observer.disconnect();
    tip.remove();
    anchor = undefined;
  };
  const observer = new MutationObserver(() => {
    if (!anchor?.isConnected || anchor.closest("dialog:not([open])")) dismiss();
  });
  function show(item: HTMLElement, marks = [item]) {
    clearTimeout(leaving);
    if (anchor === item || document.body.classList.contains("dragging")) return;
    dismiss();
    anchor = item;
    const seen = new Set<Keyword>();
    tip.innerHTML = marks
      .map((mark) => {
        const name = mark.dataset.keyword as Keyword;
        if (seen.has(name)) return "";
        seen.add(name);
        const source = mark.dataset.source;
        return `<div><span class="keyword">${emblem(name)}</span><div><b>${tr(name)}</b>${source ? `<small>${tr(source)}</small>` : ""}<p>${tr(keywords[name].tip)}</p></div></div>`;
      })
      .join("");
    (item.closest("dialog") ?? document.body).append(tip);
    tip.showPopover?.();
    const r = item.getBoundingClientRect();
    const width = tip.offsetWidth,
      height = tip.offsetHeight;
    const mid = r.left + r.width / 2;
    const clamp = (v: number, max: number) => Math.max(8, Math.min(v, max - 8));
    const left = clamp(mid - width / 2, innerWidth - width);
    const above = r.top >= height + 18 || r.top > innerHeight - r.bottom;
    tip.classList.toggle("below", !above);
    tip.style.setProperty("--tip-point", clamp(mid - left, width) + "px");
    tip.style.left = left + "px";
    tip.style.top =
      clamp(above ? r.top - height - 9 : r.bottom + 9, innerHeight - height) +
      "px";
    if (motionOn())
      tip.animate(
        [
          { opacity: 0, transform: `translateY(${above ? 3 : -3}px)` },
          { opacity: 1, transform: "none" },
        ],
        { duration: 115 },
      );
    observer.observe(document.body, {
      subtree: true,
      childList: true,
      attributes: true,
      attributeFilter: ["open"],
    });
  }
  const markOf = (e: Event) =>
    (e.target as Element).closest<HTMLElement>("[data-keyword]");
  document.addEventListener("pointerover", (e) => {
    if (e.pointerType === "touch" || e.buttons) return;
    if (tip.contains(e.target as Node)) return clearTimeout(leaving);
    const mark = markOf(e);
    if (mark) show(mark);
  });
  document.addEventListener("pointerout", (e) => {
    if (!anchor || e.pointerType === "touch") return;
    if (anchor.contains(e.target as Node) || tip.contains(e.target as Node)) {
      clearTimeout(leaving);
      leaving = window.setTimeout(dismiss, 110);
    }
  });
  document.addEventListener("focusin", (e) => {
    const item = e.target as HTMLElement;
    if (!item.matches(":focus-visible")) return;
    const mark = markOf(e);
    if (mark) return show(mark);
    const marks = Array.from(
      item.querySelectorAll<HTMLElement>("[data-keyword]"),
    ).filter((el) => el.getClientRects().length);
    if (marks.length) show(item, marks);
  });
  document.addEventListener("focusout", (e) => {
    if ((e.target as Element).contains(anchor ?? null)) dismiss();
  });
  document.addEventListener("pointerdown", (e) => {
    if (anchor && !markOf(e) && !tip.contains(e.target as Node)) dismiss();
  });
  document.addEventListener(
    "click",
    (e) => {
      const mark = markOf(e);
      if (!mark) return;
      e.preventDefault();
      e.stopPropagation();
      if (
        e instanceof PointerEvent &&
        e.pointerType === "touch" &&
        mark === anchor
      )
        dismiss();
      else show(mark);
    },
    true,
  );
  document.addEventListener(
    "keydown",
    (e) => {
      if (!anchor || e.key !== "Escape") return;
      e.preventDefault();
      dismiss();
    },
    true,
  );
  document.addEventListener(
    "scroll",
    (e) => {
      if (e.target !== tip) dismiss();
    },
    true,
  );
  window.addEventListener("blur", dismiss);
  window.addEventListener("resize", dismiss);
}
