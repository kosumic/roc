// @ts-check
// The engine, saves and data-* attributes always use the canonical Chinese
// identifiers. Only strings destined for a player go through this module.
// The build embeds the catalogue so the game also works from file://.
const languages = ["zh", "en", "ja"];
const languageKey = "roc-language";
/** @type {Map<string, string[]>} */
const translations = new Map();
/** @type {{ key: string, pattern: RegExp }[]} */
const engineMessages = [];
for (const row of TRANSLATIONS.split(/\r?\n/)) {
  if (!row || row.startsWith("#")) continue;
  const [id, en, ja] = row.split("\t");
  const key = id.startsWith("~") ? id.slice(1) : id;
  if (!en || !ja || translations.has(key))
    throw Error("Invalid locale row " + id);
  translations.set(key, [key, en, ja]);
  // The Rust engine also emits sentences such as “打出{0}”. Keep the
  // matching at this boundary, separate from UI templates and user input.
  if (id.startsWith("~")) {
    const parts = key.split(/\{\d+\}/).map(regexLiteral);
    const source = parts
      .slice(1)
      .reduce(
        (pattern, part, index) =>
          pattern +
          (parts[index].endsWith("#") ? "(\\d+)" : "([^，。]+?)") +
          part,
        parts[0],
      );
    engineMessages.push({ key, pattern: new RegExp("^" + source + "$") });
  }
}

/** @param {string} s */
function regexLiteral(s) {
  return s.replace(/[.*+?^$%{}()|[\]\\]/g, "\\$&");
}

/** @param {string | null | undefined} code */
function languageIndex(code) {
  return languages.indexOf((code ?? "").trim().toLowerCase().split(/[-_]/)[0]);
}

function languageOverride() {
  const query = languageIndex(new URLSearchParams(location.search).get("lang"));
  if (query >= 0) return query;
  try {
    return languageIndex(localStorage.getItem(languageKey));
  } catch {
    return -1;
  }
}

function preferredLanguage() {
  // Only a puzzle explicitly generated with --lang has a preset.
  const preset = languageIndex(document.documentElement.dataset.defaultLang);
  if (preset >= 0) return preset;
  const browser = globalThis.navigator;
  const preferences = [...(browser?.languages ?? []), browser?.language];
  if (!preferences.some(Boolean))
    preferences.push(
      globalThis.Intl?.DateTimeFormat().resolvedOptions().locale,
    );
  for (const tag of preferences) {
    const index = languageIndex(tag);
    if (index >= 0) return index;
  }
  return languageIndex("zh");
}

let languageChoice = languageOverride();
let language = languageChoice >= 0 ? languageChoice : preferredLanguage();

/** @param {string} original */
function tr(original) {
  return translations.get(original)?.[language] ?? original;
}

/** @param {string} key @param {...(string | number)} args */
function fmt(key, ...args) {
  return tr(key).replace(/\{(\d+)\}/g, (_, index) =>
    String(args[Number(index)]),
  );
}

/** @param {string} text @returns {string} */
function eventText(text) {
  if (!language || !/[\u3400-\u9fff]/.test(text)) return text;
  if (translations.has(text)) return tr(text);
  if (text.includes(" · ")) return text.split(" · ").map(eventText).join(" · ");
  if (text.includes(" → ")) return text.split(" → ").map(eventText).join(" → ");
  for (const { key, pattern } of engineMessages) {
    const fields = pattern.exec(text);
    if (fields) return fmt(key, ...fields.slice(1).map(eventText));
  }
  // The engine groups simultaneous blocks and damage with a Chinese
  // comma, and enumerates cards with a list separator. Localize each
  // independent clause before joining it in the reader’s language.
  if (text.includes("，"))
    return text
      .split("，")
      .map(eventText)
      .join(language === 1 ? " · " : "、");
  if (text.includes("。"))
    return text
      .split("。")
      .map(eventText)
      .join(language === 1 ? ". " : "。");
  if (text.includes("、"))
    return text.split("、").map(eventText).join(listSeparator());
  // Unit serials, stats and keyword lists are separate fields in previews.
  const unit = /^([^# ]+)#(\d+)$/.exec(text);
  if (unit) return tr(unit[1]) + " #" + unit[2];
  if (text.includes(" ")) return text.split(" ").map(eventText).join(" ");
  return text;
}

/** @param {string} id */
function aliases(id) {
  return translations.get(id) ?? [id];
}

/** @param {string} label */
function searchKey(label) {
  return label
    .normalize("NFKD")
    .toLowerCase()
    .replace(/[\p{M}\p{P}\s]/gu, "");
}

/** @param {string} term @param {string} id */
function sameLabel(term, id) {
  const key = searchKey(term);
  return (
    !!key &&
    (translations.get(id) ?? [id]).some((value) => searchKey(value) === key)
  );
}

function listSeparator() {
  return language === 1 ? ", " : "、";
}

/** @param {string} url */
function inLanguage(url) {
  return languageChoice >= 0 ? url + "?lang=" + languages[language] : url;
}

/** @param {() => void} refresh */
function bindLanguage(refresh) {
  const select = /** @type {HTMLSelectElement} */ (
    document.getElementById("language")
  );
  const auto = new Option("", "auto");
  select.add(auto);
  const apply = () => {
    const code = languages[language];
    document.documentElement.lang = language === 0 ? "zh-CN" : code;
    document.title = tr("民国风云 · 逐鹿");
    auto.text = tr("自动");
    auto.hidden = languageChoice < 0;
    select.value = code;
    select.setAttribute("aria-label", tr("语言"));
    select.title = tr("语言");
  };
  apply();

  function followBrowser() {
    if (languageChoice >= 0) return;
    const next = preferredLanguage();
    if (next === language) return;
    // An open editor or card dialog can have unconfirmed input.
    const dialog = document.querySelector("dialog[open]");
    if (dialog) {
      dialog.addEventListener("close", followBrowser, { once: true });
      return;
    }
    language = next;
    apply();
    refresh();
  }
  window.addEventListener("languagechange", followBrowser);

  select.onchange = () => {
    languageChoice = languageIndex(select.value);
    language = languageChoice >= 0 ? languageChoice : preferredLanguage();
    try {
      if (languageChoice >= 0)
        localStorage.setItem(languageKey, languages[language]);
      else localStorage.removeItem(languageKey);
    } catch {
      /* A private file:// tab can still change languages. */
    }
    try {
      const url = new URL(location.href);
      if (languageChoice >= 0)
        url.searchParams.set("lang", languages[language]);
      else url.searchParams.delete("lang");
      history.replaceState(history.state, "", url);
    } catch {
      /* Some file:// browsers disallow replaceState. */
    }
    apply();
    refresh();
  };
}

// Static markup (the collection frame and the standalone puzzle sheet)
// lives across switches. Keep its original labels, never its input values.
/** @param {Element} root */
function staticLabels(root) {
  /** @type {Array<() => void>} */
  const update = [];
  for (const el of root.querySelectorAll("*")) {
    if (el.matches("script, style, svg, #language option")) continue;
    for (const attr of ["aria-label", "title", "placeholder", "label"]) {
      const source = el.getAttribute(attr);
      if (source) update.push(() => el.setAttribute(attr, tr(source)));
    }
    for (const node of el.childNodes) {
      if (node.nodeType !== Node.TEXT_NODE) continue;
      const source = node.nodeValue || "";
      const key = source.trim();
      if (key && translations.has(key))
        update.push(() => {
          node.nodeValue = source.replace(key, tr(key));
        });
    }
  }
  return () => update.forEach((apply) => apply());
}
