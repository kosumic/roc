/// <reference path="./report.js" />
type Inscription = {
  kind: "文学" | "史事" | "原文";
  text: string;
  credit: string;
  url: string;
};
type Archive = {
  lessons: string[];
  battles: string[];
  councils: string[];
  notes: Record<string, Inscription>;
  tokens: Record<string, { atk: number; hp: number }>;
};

// A place name can locate a city in the album. It is never a second
// card, a legal deck name or a separate resource.
const landmarks: Record<string, string> = {
  北京: "京师 北平 正阳门 琉璃厂 东交民巷 大栅栏 长辛店站 北大红楼 清华园",
  奉天: "沈阳 奉天兵工厂",
  天津: "大沽炮台 老龙头站 天津鼓楼",
  上海: "上海外滩 十六铺 吴淞口 苏州河 江南制造局 外白渡桥",
  广州: "广州长堤 广州东较场 广州沙面 黄埔古港 广州十三行",
  武汉: "武昌 武昌阅马场 武昌汉阳门 汉口 汉口江滩 汉阳 汉阳铁厂",
  南京: "南京下关 南京明城墙 金陵",
  昆明: "昆明讲武堂 滇池海埂",
  保定: "保定钟楼",
  桂林: "桂林象鼻山 靖江王府 阳朔西街",
  曲阜: "曲阜孔庙",
  杭州: "杭州孤山 龙井村",
  秦皇岛: "山海关",
  唐山: "唐山机厂",
  东莞: "虎门炮台",
  宁波: "宁波江北岸",
  青岛: "青岛栈桥",
  厦门: "鼓浪屿",
  湖州: "南浔百间楼",
  苏州: "苏州虎丘",
  无锡: "无锡惠山",
  嘉兴: "嘉兴南湖 海宁盐官",
  绍兴: "绍兴东湖",
  梧州: "梧州白云山",
  大理: "大理三塔",
  芜湖: "芜湖米市",
  安庆: "安庆迎江寺",
  合肥: "合肥逍遥津",
  蚌埠: "蚌埠站",
  抚顺: "抚顺煤矿",
  鞍山: "鞍山铁厂",
  济南: "济南泺口桥",
  大连: "大连港",
  满洲里: "满洲里站",
  蒙自: "碧色寨 滇越铁路",
  南宁: "南宁邕江",
};
// Lookups accept names and epithets in any language, including old links.
function localAlbumTarget(term: string) {
  if (term === "践踏" || term === "突破") return "铁蹄";
  if (term === "敏捷") return "迅捷";
  if (term === "系命") return "掠夺";
  if (term === "飞行") return "空军";
  if (term === "延势") return "防空";
  return (
    [
      ...Object.keys(archive.notes),
      ...keywordNames,
      "城市",
      "地牌",
      ...decks.flatMap((d) => d.powers.map((s) => s.name)),
    ].find((id) => sameLabel(term, id)) ?? term
  );
}
function matchesCard(name: string, term: string, history = false) {
  if (!term) return true;
  const c = cards.get(name),
    note = archive.notes[name];
  const faction = decks.findIndex((d) => d.name === name);
  const keys = [
    name,
    portraits[name]?.title,
    c?.cost,
    category(name),
    ...(c?.affiliation.split(" · ") ?? []),
    ...(landmarks[name]?.split(" ") ?? []),
    c?.ability?.name,
    c?.ability?.text,
    c?.rule,
    effects[name],
    c?.alternative?.text,
    ...(c?.keywords ?? []),
    ...(organization(name)?.powers.flatMap((p) => [p.name, p.text]) ?? []),
    ...(faction >= 0 ? [skills[faction], skillText[faction]] : []),
    searchableRules(name),
    ...(history
      ? [
          note.text,
          note.credit,
          note.kind,
          ...aliases("note:" + name).slice(1),
          ...aliases("credit:" + name).slice(1),
        ]
      : []),
  ];
  const key = searchKey(term);
  return keys.some(
    (s) =>
      !!s &&
      aliases(s).some((value) =>
        key ? searchKey(value).includes(key) : value.includes(term),
      ),
  );
}
function albumTarget(name?: string) {
  if (!name) return name;
  const label = localAlbumTarget(name);
  if (cards.has(label)) return label;
  return (
    Object.keys(portraits).find((n) => sameLabel(label, portraits[n].title)) ??
    Object.keys(landmarks).find((n) =>
      landmarks[n].split(" ").some((place) => sameLabel(label, place)),
    ) ??
    label
  );
}

// Quotations are translated excerpts. Historical summaries stay unquoted.
// Opening a source link is the only network action in the reader.
function inscription(
  name: string,
  mode: "detail" | "print" | "preview" = "detail",
) {
  const note = archive.notes[name];
  const { kind, url } = note;
  const text = language ? tr("note:" + name) : note.text;
  const credit = language ? tr("credit:" + name) : note.credit;
  const line =
    kind === "史事"
      ? text
      : language === 2
        ? "「" + text + "」"
        : "“" + text + "”";
  const source =
    mode === "preview"
      ? ""
      : `<small><a href="${url}" target="_blank" rel="noopener noreferrer" title="${fmt("{0}（在新标签页打开）", credit)}" aria-label="${fmt("查阅出处，{0}", credit)}">${mode === "print" ? tr("出处") : credit} ↗</a></small>`;
  const tip = { 文学: "诗文节选", 史事: "史料简述", 原文: "文献节选" }[kind];
  return `<figure class="inscription"><span class="seal" title="${tr(tip)}">${tr(kind)}</span>
    <div>${line}${source}</div></figure>`;
}

function cardArt(name: string) {
  const f = decks.findIndex((d) => d.name === name);
  return f < 0 ? art(name) : portrait(f, "faction-art");
}

function printCard(name: string, links = true, unit?: Unit) {
  const c = cards.get(name);
  const legend = portraits[name];
  const army = Boolean(legend && c?.rule.startsWith("军队"));
  const heading = [
    tr(c?.land ? "地牌 · 城市" : category(name)),
    army ? tr("军队") : "",
    eventText(c?.affiliation ?? ""),
  ]
    .filter(Boolean)
    .join(" · ");
  const stats = shown(name);
  const view = links
    ? `<button class="view-art" type="button" aria-label="${fmt(legend ? "欣赏{0}插画与原照" : "欣赏{0}插画", tr(name))}" title="${tr(legend ? "放大插画，对照原照" : "放大插画")}"></button>`
    : "";
  return `<article class="print-card${legend ? " legendary" : ""}" data-ink="${c?.cost.at(-1) ?? ""}">
    <div class="print-art">
      ${cardArt(name)}${legendTitle(name)}
      <div class="print-name">
        <h3 style="--letters:${tr(name).length}">${tr(name)}</h3>
        <b>${heading}</b>
        ${stats ? `<strong aria-label="${fmt("力量和防御 {0}", stats)}">${stats}</strong>` : ""}
        ${cardPrice(name)}
      </div>
      ${view}
    </div>
    <div class="print-copy">
      <div class="print-effect">${cardRules(name, unit, army)}</div>
      ${inscription(name, links ? "print" : "preview")}
    </div>
  </article>`;
}

// The image viewer sits above the book, leaving its page, search results,
// and the match or deck editor underneath untouched.
function bindArtwork() {
  const viewer = document.createElement("dialog");
  viewer.id = "artwork";
  viewer.setAttribute("aria-labelledby", "artName");
  viewer.innerHTML = `<div class="top"><h2 id="artName"></h2>
    <button type="button" id="artClose" class="ghost" autofocus>关闭</button></div>
    <div class="artwork-body"></div><div id="artNote"></div>`;
  document.body.append(viewer);
  $("artClose").onclick = () => viewer.close();
  const body = viewer.querySelector<HTMLElement>(".artwork-body")!;
  const note = $("artNote");
  viewer.onclose = () => {
    if (viewer.open) return;
    body.replaceChildren();
    note.replaceChildren();
  };
  return (name: string) => {
    const portrait = portraits[name];
    $("artClose").textContent = tr("关闭");
    $("artName").textContent = portrait
      ? tr(portrait.title) + " · " + tr(name)
      : tr(name);
    body.innerHTML =
      `<figure>${cardArt(name)}<figcaption>${tr("游戏插画 · AI 绘制")}</figcaption></figure>` +
      (portrait
        ? `<figure><img src="web/art/${portrait.file}" alt="${fmt("{0}历史照片", tr(name))}">
        <figcaption><a href="${portrait.url}" target="_blank" rel="noopener noreferrer">${tr("历史原照 · 出处")} ↗</a></figcaption></figure>`
        : "");
    note.innerHTML = inscription(name);
    viewer.showModal();
    viewer.scrollTop = 0;
  };
}

function createLogRenderer() {
  const targets = new Map<string, string | null>();
  decks.forEach((deck, i) => {
    // Route names such as 国会运作 must not link to the card 国会.
    for (const route of deck.routes) {
      targets.set(route.name, null);
      targets.set(route.order, null);
    }
    targets.set(skills[i], deck.name);
    for (const power of deck.powers) targets.set(power.name, deck.org);
  });
  for (const card of cards.values())
    if (card.ability) targets.set(card.ability.name, card.name);
  return reportLinks(
    [...cards.keys(), ...Object.keys(archive.tokens)],
    targets,
    true,
  );
}

// A separate dialog preserves the editor's scroll position, selections and
// unsaved changes when opened over another dialog.
function bindAlbum() {
  const book = $("album") as HTMLDialogElement;
  const entries = Object.keys(archive.notes).filter(
    (name) =>
      cards.has(name) ||
      name in archive.tokens ||
      decks.some((d) => d.name === name),
  );
  const kinds = [...new Set(entries.map(category))];
  book.innerHTML = `
    <div class="top"><h2 id="albumTitle">卡牌图鉴</h2>
      <button type="button" class="ghost" id="albumClose">关闭</button>
    </div>
    <div class="reading-room">
      <div class="catalogue">
        <div class="find-card">
          <input type="search" id="albumSearch" aria-label="搜索牌名、称号、地标、技能、背景或出处" placeholder="搜牌名、称号、技能、出处" autocomplete="off">
          <select id="albumKind" aria-label="按牌类或背景筛选"><option value="">全部</option>
            <optgroup label="牌类">${kinds.map((k) => `<option value="${k}">${k === "地牌" ? "城市地牌" : k}</option>`).join("")}</optgroup>
            <optgroup label="卡牌背景"><option value="文学">文学</option><option value="史事">史事</option><option value="原文">原文</option></optgroup>
          </select>
        </div>
        <div id="albumList" role="group" aria-label="卡牌目录"></div>
      </div>
      <div class="leaf">
        <div id="plate" aria-live="polite" aria-atomic="true"></div>
        <div class="pages">
          <button id="prevPage" aria-label="上一张">${icon("arrow")}</button>
          <span id="pageNumber"></span>
          <select id="jumpPage" aria-label="跳到指定卡牌"></select>
          <button id="nextPage" aria-label="下一张">${icon("arrow")}</button>
        </div>
      </div>
    </div>`;
  const refreshLabels = staticLabels(book);
  const query = $("albumSearch") as HTMLInputElement;
  const kind = $("albumKind") as HTMLSelectElement;
  const list = $("albumList");
  const page = $("plate");
  const showArtwork = bindArtwork();
  page.onclick = (event) => {
    if ((event.target as Element).closest(".view-art"))
      showArtwork(matches[index]);
  };
  const jump = $("jumpPage") as HTMLSelectElement;
  const back = $("prevPage") as HTMLButtonElement;
  const next = $("nextPage") as HTMLButtonElement;
  let matches: string[] = [];
  let index = 0;

  function turn(i: number, animate = true) {
    if (!matches.length) return;
    index = (i + matches.length) % matches.length;
    const name = matches[index];
    page.innerHTML = printCard(name);
    page.scrollTop = 0;
    $("pageNumber").textContent = `${index + 1} / ${matches.length}`;
    jump.selectedIndex = index;
    const previous = list.querySelector<HTMLElement>("[aria-current]");
    previous?.removeAttribute("aria-current");
    if (previous) previous.tabIndex = -1;
    const item = list.children[index] as HTMLElement;
    item.setAttribute("aria-current", "true");
    item.tabIndex = 0;
    if (
      item.offsetTop < list.scrollTop ||
      item.offsetTop + item.offsetHeight > list.scrollTop + list.clientHeight
    )
      list.scrollTop =
        item.offsetTop - (list.clientHeight - item.offsetHeight) / 2;
    if (animate && motionOn())
      page.firstElementChild!.animate(
        [
          { opacity: 0.5, transform: "scale(.992)" },
          { opacity: 1, transform: "none" },
        ],
        { duration: 150 },
      );
  }

  function search(start?: string) {
    const term = query.value.trim();
    matches = entries.filter((name) => {
      const note = archive.notes[name];
      return (
        (!kind.value ||
          category(name) === kind.value ||
          note.kind === kind.value) &&
        matchesCard(name, term, true)
      );
    });
    // A name may also occur in another card's rules or historical background.
    const exact = matches.indexOf(albumTarget(term) ?? term);
    if (exact > 0) matches.unshift(...matches.splice(exact, 1));
    list.innerHTML = matches
      .map(
        (name, i) =>
          `<button type="button" tabindex="-1" data-page="${i}">${cardArt(name)}<b>${tr(name)}</b><small>${tr(portraits[name]?.title ?? category(name))}</small></button>`,
      )
      .join("");
    jump.innerHTML = matches
      .map(
        (name, i) =>
          `<option>${i + 1} / ${matches.length}　${tr(name)}</option>`,
      )
      .join("");
    back.disabled = next.disabled = matches.length < 2;
    jump.disabled = !matches.length;
    list.scrollTop = 0;
    if (!matches.length) {
      page.innerHTML = `<p>${tr("没有匹配的牌。试试其他牌名或类别。")}</p>`;
      $("pageNumber").textContent = "0 / 0";
      return;
    }
    turn(start ? Math.max(matches.indexOf(start), 0) : 0, false);
  }
  list.onclick = (e) => {
    const item = (e.target as Element).closest<HTMLButtonElement>(
      "button[data-page]",
    );
    if (item) turn(Number(item.dataset.page));
  };
  query.oninput = kind.onchange = () => search();
  jump.onchange = () => turn(jump.selectedIndex);
  next.onclick = () => turn(index + 1);
  back.onclick = () => turn(index - 1);
  $("albumClose").onclick = () => book.close();
  book.addEventListener("keydown", (e) => {
    if (
      e.target instanceof HTMLInputElement ||
      e.target instanceof HTMLSelectElement ||
      e.altKey ||
      e.ctrlKey ||
      e.metaKey ||
      !matches.length
    )
      return;
    const inList = list.contains(e.target as Node);
    const shift =
      e.key === "ArrowLeft" || (inList && e.key === "ArrowUp")
        ? -1
        : e.key === "ArrowRight" || (inList && e.key === "ArrowDown")
          ? 1
          : 0;
    if (!shift) return;
    e.preventDefault();
    turn(index + shift);
    if (inList)
      (list.children[index] as HTMLElement).focus({ preventScroll: true });
  });
  let touch: Point | undefined;
  page.onpointerdown = (e) => {
    if (
      e.isPrimary &&
      e.pointerType === "touch" &&
      !(e.target as Element).closest("a, [data-keyword]")
    )
      touch = { x: e.clientX, y: e.clientY };
  };
  page.onpointercancel = () => {
    touch = undefined;
  };
  page.onpointerup = (e) => {
    if (!e.isPrimary || !touch) return;
    const dx = e.clientX - touch.x,
      dy = e.clientY - touch.y;
    touch = undefined;
    if (Math.abs(dx) > 50 && Math.abs(dx) > 2 * Math.abs(dy)) {
      // Detaching the pressed button prevents a swipe from also opening the image.
      turn(index + (dx < 0 ? 1 : -1));
    }
  };
  book.addEventListener("close", () => {
    if (!menu && !dialog.open && g.actor === 1 && g.winner === 2) scheduleAI();
  });
  return (name?: string) => {
    refreshLabels();
    cancelDrag();
    query.value =
      name &&
      (keywordNames.includes(name as Keyword) ||
        decks.some((d) => d.powers.some((s) => s.name === name)))
        ? tr(name)
        : "";
    kind.value = name === "城市" || name === "地牌" ? "地牌" : "";
    book.showModal();
    book.scrollTop = 0;
    search(albumTarget(name));
  };
}

// Only the public face of a rendered card is available for inspection.
// The preview occupies the sidebar, leaving every drop target unobstructed.
function bindCardPreview() {
  let wait = 0;
  let current: HTMLElement | null = null;
  const clear = () => {
    clearTimeout(wait);
    current = null;
    app.querySelector(".hover-preview")?.replaceChildren();
  };
  const subject = (e: Event) =>
    (e.target as Element).closest<HTMLElement>("[data-print]");
  const look = (e: Event) => {
    if (e instanceof PointerEvent && (e.buttons || e.pointerType === "touch"))
      return;
    const item = subject(e);
    if (!item || current === item || !matchMedia("(min-width:1051px)").matches)
      return;
    clear();
    current = item;
    wait = window.setTimeout(() => {
      const place = app.querySelector<HTMLElement>(".hover-preview");
      if (
        !place ||
        !item.isConnected ||
        dialog.open ||
        album.open ||
        document.body.classList.contains("dragging")
      )
        return;
      const source = item.dataset.do!;
      const unit = source.startsWith("unit:")
        ? g.p
            .flatMap((p) => p.units)
            .find((u) => u.id === Number(source.slice(5)))
        : undefined;
      place.innerHTML = printCard(item.dataset.print!, false, unit);
      if (motionOn())
        place.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 110 });
    }, 200);
  };
  const leave = (e: PointerEvent | FocusEvent) => {
    if (e.relatedTarget instanceof Node && current?.contains(e.relatedTarget))
      return;
    clear();
  };
  app.addEventListener("pointerover", look);
  app.addEventListener("focusin", look);
  app.addEventListener("pointerout", leave);
  app.addEventListener("focusout", leave);
  app.addEventListener("pointerdown", clear);
  app.addEventListener("keydown", (e) => {
    if (e.key === "Escape") clear();
  });
  app.addEventListener("contextmenu", (e) => {
    const item = subject(e);
    if (!item) return;
    e.preventDefault();
    if (
      !album.open &&
      !dialog.open &&
      !document.body.classList.contains("dragging")
    ) {
      clear();
      openAlbum(item.dataset.print);
    }
  });
}
