// After node web/build.mjs, exercise the real game catalogue and play each
// tutorial to completion without installing a browser or test dependencies.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { loadTranslations } from "./locales.mjs";

const readFile = (name) => readFileSync(new URL(name, import.meta.url));
const { instance } = await WebAssembly.instantiate(
  readFile("../target/wasm32-unknown-unknown/release/roc.wasm"),
);
const game = instance.exports;
const read = (ptr) =>
  JSON.parse(Buffer.from(game.memory.buffer, ptr, game.length()));
const decks = read(game.list());
const book = read(game.archive());
const tutorials = [...book.lessons, ...book.battles, ...book.councils];
const catalogue = new Set(tutorials);
for (const name of Object.keys(book.notes)) {
  for (const label of [name, "note:" + name, "credit:" + name])
    catalogue.add(label);
}
for (const deck of decks) {
  catalogue.add(deck.name).add(deck.org);
  for (const power of deck.powers) catalogue.add(power.name).add(power.text);
  for (const path of deck.routes)
    catalogue.add(path.name).add(path.order).add(path.reward).add(path.text);
  for (const v of deck.variants) catalogue.add(v.name).add(v.summary);
  for (const card of deck.cards) {
    const { name, rule, kind, ability, affiliation, alternative, keywords } =
      card;
    for (const term of [
      name,
      rule,
      kind,
      ability?.name,
      ability?.text,
      ability?.limit,
      alternative?.text,
      ...affiliation.split(" · "),
      ...keywords,
    ])
      if (term) catalogue.add(term);
  }
}

const messages = new Set();
for (const id of tutorials.keys()) {
  let state = read(game.practice(id));
  for (let step = 0; ; step++) {
    assert(step < 2000, "Unfinished tutorial " + tutorials[id]);
    for (const line of [...state.log, ...state.stack, state.why])
      if (line) messages.add(line);
    for (const p of state.p) {
      for (const reason of [
        p.pending,
        p.routeReason,
        ...p.siteReasons,
        ...p.orgReasons,
        ...p.units.map((u) => u.reason),
      ])
        if (reason) messages.add(reason);
    }
    if (state.winner !== 2) break;
    for (const [i, move] of state.moves.entries()) {
      messages.add(move.label);
      if (["activate", "influence", "suppress"].includes(move.k)) {
        const ptr = game.preview(i);
        if (ptr) messages.add(read(ptr));
      }
    }
    state = read(game.step(state.best));
  }
}

const TRANSLATIONS = loadTranslations();
const reader =
  readFile("i18n.js") +
  "\n" +
  readFile("report.js") +
  "\n({tr,eventText,sameLabel,reportLinks})";

// Check the label visible to a player, including private/offline browser contexts.
function label({
  languages,
  language,
  search = "",
  saved,
  system,
  defaultLang,
}) {
  const { tr } = runInNewContext(reader, {
    TRANSLATIONS,
    URLSearchParams,
    location: { search },
    document: { documentElement: { dataset: { defaultLang } } },
    navigator: { languages, language },
    localStorage: saved === undefined ? undefined : { getItem: () => saved },
    Intl: {
      DateTimeFormat: () => ({ resolvedOptions: () => ({ locale: system }) }),
    },
  });
  return tr("语言");
}
assert.equal(label({ languages: ["fr-FR", "ja-JP", "en-US"] }), "言語");
assert.equal(label({ languages: ["zh-Hant-TW", "en-GB"] }), "语言");
assert.equal(label({ language: "en-GB" }), "Language");
assert.equal(label({ languages: [], system: "ja-JP" }), "言語");
assert.equal(label({ languages: ["es", "fr"] }), "语言");
assert.equal(label({ languages: ["en"], defaultLang: "ja" }), "言語");
assert.equal(
  label({ language: "en", saved: "ja", search: "?lang=fr" }),
  "言語",
);
assert.equal(
  label({ language: "en", saved: "ja", search: "?lang=zh" }),
  "语言",
);

for (const lang of ["en", "ja"]) {
  // The same reader is embedded in both offline HTML and the game.
  const { tr, eventText, sameLabel, reportLinks } = runInNewContext(reader, {
    TRANSLATIONS,
    location: { search: "?lang=" + lang },
    URLSearchParams,
  });
  for (const term of catalogue) {
    const label = tr(term);
    assert(label && !/^(note|credit):/.test(label), term);
    if (lang === "en") assert.doesNotMatch(label, /\p{Script=Han}/u, term);
  }
  for (const line of messages) {
    const label = eventText(line);
    assert.doesNotMatch(label, /undefined|\{\d+\}/, line);
    if (lang === "en") assert.doesNotMatch(label, /\p{Script=Han}/u, line);
  }
  assert(sameLabel("Hsu Shih-ch'ang", "徐世昌") && sameLabel("広州", "广州"));
  const report = reportLinks(Object.keys(book.notes), new Map(), true);
  const entry = report("我方 · 打出上海总商会");
  assert(
    entry.includes('data-do="album:上海总商会"') &&
      entry.includes(tr("上海总商会")),
  );
  assert(!entry.includes('data-do="album:上海"'));
  console.log(
    lang,
    catalogue.size,
    "printed terms,",
    tutorials.length,
    "tutorials,",
    messages.size,
    "distinct game messages",
  );
}
