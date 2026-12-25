// Numbers and references in a live preview, counted by the page.
//
// `pandoc_xref::Page` (Rust) writes each block's HTML with no number in it,
// so that a figure added at the top changes one block and not every block
// after it. Its documentation lists the attributes read here: this file,
// xref.css and the HTML are of one version. After each change
//
//     const refs = new CrossReferences();
//     refs.update(document.body);
//
// counts, and writes only the numbers that are not what is there. An
// equation's number is MathJax's: `update` writes on it what comes before
// that number (`data-xref-prefix`), and `typeset`, given the numbers by
// label once they are made, says whether to `update` again.
// @ts-check

/** One numbered thing, or a heading that is counted.
 *
 * @typedef {object} Mark
 * @property {string} counter What it counts with: `figure`, `theorem Lemma`;
 *   a heading, `section` and its level.
 * @property {string | undefined} [within] The heading levels its number
 *   comes after: `1 2`, `R1`, `1?`.
 * @property {string | undefined} [theorems] How the theorems count a
 *   heading, if not as any other. */

/** What a reference to an id needs.
 *
 * @typedef {{ name: string, number: string, equation: boolean }} Entry */

/** @type {readonly (readonly [number, string])[]} */
const ROMAN = [
  [1000, "M"], [900, "CM"], [500, "D"], [400, "CD"], [100, "C"], [90, "XC"],
  [50, "L"], [40, "XL"], [10, "X"], [9, "IX"], [5, "V"], [4, "IV"], [1, "I"],
];

/** @param {number} n */
function roman(n) {
  let out = "";
  for (const [value, digits] of ROMAN) {
    while (n >= value) {
      out += digits;
      n -= value;
    }
  }
  return out;
}

/** A heading of this level counted: `n` is each level's number, from 0.
 *
 * @param {number[]} n
 * @param {number} level */
function step(n, level, restart = true) {
  while (n.length < level) n.push(0);
  n[level - 1] = (n[level - 1] ?? 0) + 1;
  if (restart) n.fill(0, level);
}

/** Counts a document's marks, given in its order: pandoc-xref's
 * `Sections`, `Kinds::next` and `Theorems::header`. */
export class Counter {
  /** The headings' numbers by level (from 0), as `--number-sections`.
   * @type {number[]} */
  #sections = [];
  /** The same as the theorems count them.
   * @type {number[]} */
  #levels = [];
  /** @type {Map<string, { prefix: string, n: number }>} */
  #kinds = new Map();
  /** @type {Map<string, { within: number[], n: number }>} */
  #theorems = new Map();

  /** The mark's number; of an equation, what comes before MathJax's.
   *
   * @param {Mark} m
   * @returns {string} */
  next(m) {
    if (m.counter.startsWith("section ")) return this.#heading(m, Number(m.counter.slice(8)));
    if (m.counter.startsWith("theorem ")) return this.#theorem(m);
    const prefix = this.#prefix(m.within ?? "");
    if (m.counter === "equation") return prefix;
    let kind = this.#kinds.get(m.counter);
    if (kind === undefined || kind.prefix !== prefix) {
      kind = { prefix, n: 0 };
      this.#kinds.set(m.counter, kind);
    }
    return `${prefix}${++kind.n}`;
  }

  /** @param {Mark} m
   * @param {number} level */
  #heading(m, level) {
    step(this.#sections, level);
    if (m.theorems !== "skip") {
      step(this.#levels, level, m.theorems !== "part");
      for (const t of this.#theorems.values()) if (t.within.includes(level)) t.n = 0;
    }
    return this.#sections.slice(0, level).join(".");
  }

  /** `2.1.`: what a number within these levels begins with.
   *
   * @param {string} within */
  #prefix(within) {
    if (within === "") return "";
    const levels = within.replace("?", "").split(" ").map(Number);
    const parts = levels.map((level) => this.#sections[level - 1] ?? 0);
    // (LaTeX's classes with chapters leave out the 0 before the first)
    return within.endsWith("?") && parts.at(-1) === 0 ? "" : `${parts.join(".")}.`;
  }

  /** @param {Mark} m */
  #theorem(m) {
    const levels = (m.within ?? "").split(" ").filter((x) => x !== "");
    let t = this.#theorems.get(m.counter);
    if (t === undefined) {
      t = { within: levels.map((x) => Number(x.replace("R", ""))), n: 0 };
      this.#theorems.set(m.counter, t);
    }
    const parts = levels.map((x, i) => {
      const n = this.#levels[(t?.within[i] ?? 0) - 1] ?? 0;
      return x.startsWith("R") ? roman(n) : String(n);
    });
    return [...parts, ++t.n].join(".");
  }
}

const NBSP = "\u00a0";

/** @param {ChildNode | null} node
 * @param {string} text */
function setText(node, text) {
  if (node !== null && node.textContent !== text) node.textContent = text;
}

export class CrossReferences {
  /** The equations' numbers by label, as last typeset.
   * @type {ReadonlyMap<string, string>} */
  #tags = new Map();

  /** The equations typeset: whether a number is not what it was (the
   * references are then to be written again: `update`).
   *
   * @param {ReadonlyMap<string, string>} tags the numbers by label
   * @returns {boolean} */
  typeset(tags) {
    const was = this.#tags;
    this.#tags = tags;
    return tags.size !== was.size || [...tags].some(([label, tag]) => was.get(label) !== tag);
  }

  /** Counts what is under `root` and writes its numbers and references;
   * to be called before the page is painted, and before its formulas are
   * typeset. False when there is nothing of the kind.
   *
   * @param {ParentNode} root
   * @returns {boolean} */
  update(root) {
    // (one list, in the document's order: a number's place is inside the
    // thing numbered, so after it)
    /** @type {NodeListOf<HTMLElement>} */
    const all = root.querySelectorAll("[data-xref], .xref-n, .xref-cite");
    if (all.length === 0) return false;
    const counter = new Counter();
    /** @type {Map<Element, string>} */
    const numbers = new Map();
    /** @type {Map<string, Entry>} */
    const entries = new Map();
    /** @type {HTMLElement[]} */
    const cites = [];
    for (const e of all) {
      const kind = e.dataset.xref;
      if (kind === undefined) {
        if (e.classList.contains("xref-cite")) cites.push(e);
        else setText(e, numbers.get(e.closest("[data-xref]") ?? e) ?? "");
        continue;
      }
      const letter = e.dataset.xrefSub;
      const number =
        letter !== undefined
          ? `${numbers.get(e.parentElement?.closest("[data-xref]") ?? e) ?? ""}${letter}`
          : counter.next({
              counter: kind,
              within: e.dataset.xrefIn,
              theorems: e.dataset.xrefTheorems,
            });
      numbers.set(e, number);
      const equation = kind === "equation";
      if (equation && e.dataset.xrefPrefix !== number) e.dataset.xrefPrefix = number;
      const name = e.dataset.xrefName;
      // (the first of an id that is there twice)
      if (name === undefined || e.id === "" || entries.has(e.id)) continue;
      const label = e.dataset.xrefLabel ?? e.id;
      // (an equation not typeset yet, or that TeX refuses)
      entries.set(e.id, { name, number: equation ? (this.#tags.get(label) ?? "?") : number, equation });
    }
    for (const cite of cites) this.#write(cite, entries);
    return true;
  }

  /** A citation: as a reference when each id in it is in the document, as
   * it was written otherwise (xref.css).
   *
   * @param {HTMLElement} cite
   * @param {ReadonlyMap<string, Entry>} entries */
  #write(cite, entries) {
    /** @type {HTMLElement[]} */
    const places = Array.from(cite.querySelectorAll(".xref-to"));
    const found = places.map((p) => entries.get(p.dataset.xrefTo ?? ""));
    const known = found.every((e) => e !== undefined);
    if (cite.classList.contains("xref-found") !== known) cite.classList.toggle("xref-found", known);
    if (!known) return;
    places.forEach((place, i) => {
      const entry = found[i];
      if (entry === undefined) return;
      const { name, number, equation } = entry;
      const bare = place.dataset.xrefBare;
      const parentheses = bare === "eqref" || (equation && bare !== "ref");
      const before = `${bare === undefined && name !== "" ? name + NBSP : ""}${parentheses ? "(" : ""}`;
      // the link (a span in another link), with a text before and after it
      const link = place.firstElementChild;
      if (link === null) return;
      if (place.childNodes.length === 1) {
        link.before("");
        link.after("");
      }
      setText(place.firstChild, before);
      setText(link.querySelector("summary") ?? link, number);
      setText(place.lastChild, parentheses ? ")" : "");
    });
  }
}
