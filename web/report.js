// @ts-check
// Both games supply public, built-in text. Link to printed cards even
// after they leave play, without looking at either player's current hand.
/**
 * @param {Iterable<string>} names
 * @param {Map<string, string | null>} actions Action label to card, or null for a route.
 * @param {boolean} [structured] Duel actions start a field. Puzzles use prose.
 */
function reportLinks(names, actions, structured = false) {
  /** @type {Map<string,string | null>} */
  const targets = new Map();
  for (const [key, id] of actions) targets.set(tr(key), id);
  for (const name of names) targets.set(tr(name), name);
  // Match 上海总商会 before 上海. Anchoring actions prevents 出桂 from
  // swallowing part of 打出桂林.
  const terms = [...targets.keys()]
    .sort((a, b) => b.length - a.length)
    .map((s) => {
      const key = targets.get(s);
      const term = regexLiteral(s);
      const literal =
        language === 1 ? "(?<![a-zA-Z])" + term + "(?![a-zA-Z])" : term;
      return structured && (!key || tr(key) !== s) ? "^" + literal : literal;
    });
  const pattern = new RegExp(terms.join("|"), "g");
  /** @param {string} text */
  return (text) => {
    const fields = eventText(text).split(" · ");
    /** @param {string} label */
    function link(label) {
      const name = targets.get(label);
      // Skip a redundant skill link in 孙文 · 号召革命, but keep both
      // destinations in 预算审议抽到《重开国会》 (国会 and 重开国会).
      if (!name || (tr(name) !== label && fields.includes(tr(name))))
        return label;
      return `<button type="button" class="log-link" data-do="album:${name}" aria-haspopup="dialog" title="${fmt("查看《{0}》的效果", tr(name))}">${label}</button>`;
    }
    return fields.map((field) => field.replace(pattern, link)).join(" · ");
  };
}
