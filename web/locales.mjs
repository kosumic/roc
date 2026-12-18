// Validate all three readers together. Malformed tables should fail the build
// before an offline player opens either page.
import { readFileSync } from "node:fs";

const shared = ["names", "game", "rules", "history", "events", "ui"];

function slots(text) {
  return [...text.matchAll(/\{(\d+)\}/g)].map((match) => match[1]);
}

export function loadTranslations() {
  const seen = new Map();
  const rows = [];
  for (const file of [...shared, "puzzles", "cli"]) {
    const path = `locales/${file}.tsv`;
    const lines = readFileSync(
      new URL("../" + path, import.meta.url),
      "utf8",
    ).split(/\r?\n/);
    for (const [index, line] of lines.entries()) {
      if (!line || line.startsWith("#")) continue;
      const where = path + ":" + (index + 1);
      const fields = line.split("\t");
      if (fields.length !== 3 || fields.some((s) => !s.trim()))
        throw Error(`${where} needs Chinese, English and Japanese text`);
      const [id, en, ja] = fields,
        key = id.replace(/^~/, "");
      if (seen.has(key)) throw Error(`${where} duplicates ${seen.get(key)}`);
      seen.set(key, where);
      // Text can appear inside double-quoted HTML attributes and scripts.
      if (file !== "cli" && /[<>"]/.test(line))
        throw Error(`${where} contains markup or a straight double quote`);
      if (/\p{Script=Han}/u.test(en))
        throw Error(`${where} has untranslated English text`);
      const args = slots(key);
      if (
        id.startsWith("~") &&
        (!args.length || args.some((s, i) => Number(s) !== i))
      )
        throw Error(`${where} needs numbered captures in source order`);
      for (const target of [en, ja]) {
        const translated = slots(target);
        if (
          args.some((s) => !translated.includes(s)) ||
          translated.some((s) => !args.includes(s))
        )
          throw Error(`${where} changes the arguments of ${id}`);
      }
      if (shared.includes(file)) rows.push(line);
    }
  }
  return rows.join("\n");
}
