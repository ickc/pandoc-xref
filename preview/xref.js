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
 * @typedef {object} Entry
 * @property {string} name
 * @property {string | null} number Null: it has none.
 * @property {boolean} equation
 * @property {boolean} cited Whether a citation gives the title.
 * @property {HTMLElement | undefined} title */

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

/** Whether a node is an element (of any document: no `instanceof`).
 *
 * @param {Node} n
 * @returns {n is Element} */
const isElement = (n) => n.nodeType === 1;

/** What a reference shows of a title: no notes, no links, no ids, and of a
 * reference in it only what is shown (`Bare` in refs.rs).
 *
 * @param {Element} from
 * @param {boolean} within Whether it is for a title: a reference in it that
 *   gives a title is then as it was written, or they would grow.
 * @returns {Node[]} */
function copied(from, within) {
  return Array.from(from.childNodes).flatMap((n) => {
    if (!isElement(n)) return [n.cloneNode()];
    if (n.matches(".footnote-ref")) return [];
    if (n.matches(".xref-cite")) {
      const as = !n.classList.contains("xref-found") || (within && n.classList.contains("xref-titled"));
      const shown = n.querySelector(as ? ".xref-as" : ".xref-is");
      return shown === null ? [] : copied(shown, within);
    }
    if (n.matches(".xref-to, a, details, summary")) return copied(n, within);
    // (a formula is whole, as it was typeset)
    const copy = /** @type {Element} */ (n.cloneNode(n.matches(".math")));
    if (copy.childNodes.length === 0) copy.append(...copied(n, within));
    copy.removeAttribute("id");
    return [copy];
  });
}

/** Writes a title in a link, if it is not there.
 *
 * @param {Element} link
 * @param {Element} title
 * @param {boolean} within */
function setTitle(link, title, within) {
  const box = title.ownerDocument.createElement("span");
  box.append(...copied(title, within));
  // (as \nameref does)
  const last = box.lastChild;
  if (last?.nodeType === 3) last.textContent = (last.textContent ?? "").replace(/\.$/, "");
  if (link.innerHTML !== box.innerHTML) link.replaceChildren(...box.childNodes);
}

export class CrossReferences {
  /** The equations' numbers by label, as last typeset.
   * @type {ReadonlyMap<string, string>} */
  #tags = new Map();
  /** Whether a reference shows a title with a formula in it. */
  #formulas = false;

  /** The formulas typeset: whether the references are to be written again
   * (`update`), as a number is not what it was, or a title has a formula.
   *
   * @param {ReadonlyMap<string, string>} tags the numbers by label
   * @returns {boolean} */
  typeset(tags) {
    const was = this.#tags;
    this.#tags = tags;
    return this.#formulas || tags.size !== was.size || [...tags].some(([label, tag]) => was.get(label) !== tag);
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
    const all = root.querySelectorAll("[data-xref], [data-xref-title], .xref-n, .xref-title, .xref-cite");
    if (all.length === 0) return false;
    const counter = new Counter();
    /** @type {Map<Element, string>} */
    const numbers = new Map();
    /** @type {Map<string, Entry>} */
    const entries = new Map();
    /** The first title of each.
     * @type {Map<Element, HTMLElement>} */
    const titles = new Map();
    /** @type {HTMLElement[]} */
    const cites = [];
    /** Those in a title, which are written before it is copied.
     * @type {HTMLElement[]} */
    const inTitles = [];
    /** @type {[HTMLElement, Entry][]} */
    const found = [];
    for (const e of all) {
      const kind = e.dataset.xref;
      if (kind === undefined) {
        const cited = e.dataset.xrefTitle;
        if (cited !== undefined) found.push([e, { name: "", number: null, equation: false, cited: cited === "cited", title: undefined }]);
        else if (e.classList.contains("xref-title")) {
          const of = e.closest("[data-xref], [data-xref-title]");
          if (of !== null && !titles.has(of)) titles.set(of, e);
        } else if (e.classList.contains("xref-cite")) (e.closest(".xref-title") === null ? cites : inTitles).push(e);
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
      if (name === undefined) continue;
      const label = e.dataset.xrefLabel ?? e.id;
      // (an equation not typeset yet, or that TeX refuses)
      found.push([e, { name, number: equation ? (this.#tags.get(label) ?? "?") : number, equation, cited: false, title: undefined }]);
    }
    for (const [e, entry] of found) {
      // (the first of an id that is there twice, but a number before a title)
      if (e.id === "" || (entries.get(e.id)?.number ?? null) !== null || (entry.number === null && entries.has(e.id))) continue;
      entry.title = titles.get(e);
      entries.set(e.id, entry);
    }
    this.#formulas = false;
    // (twice, for one in a title that is further down)
    for (const cite of [...inTitles, ...inTitles]) this.#write(cite, entries, true);
    for (const cite of cites) this.#write(cite, entries, false);
    return true;
  }

  /** A citation: as a reference when each id in it is in the document, as
   * it was written otherwise (xref.css).
   *
   * @param {HTMLElement} cite
   * @param {ReadonlyMap<string, Entry>} entries
   * @param {boolean} within Whether it is in a title. */
  #write(cite, entries, within) {
    /** @type {HTMLElement[]} */
    const places = Array.from(cite.querySelectorAll(".xref-to"));
    const found = places.map((p) => {
      const entry = entries.get(p.dataset.xrefTo ?? "");
      return entry ?? entries.get(p.dataset.xrefOr ?? "");
    });
    const known = found.every((e, i) => {
      const bare = places[i]?.dataset.xrefBare;
      if (e === undefined) return false;
      if (bare === "nameref") return e.title !== undefined;
      return e.number !== null || (e.cited && e.title !== undefined && bare !== "ref" && bare !== "eqref");
    });
    if (cite.classList.contains("xref-found") !== known) cite.classList.toggle("xref-found", known);
    if (!known) return;
    const titled = found.some((e, i) => places[i]?.dataset.xrefBare === "nameref" || e?.number === null);
    if (cite.classList.contains("xref-titled") !== titled) cite.classList.toggle("xref-titled", titled);
    places.forEach((place, i) => {
      const entry = found[i];
      if (entry === undefined) return;
      const { number, equation } = entry;
      const bare = place.dataset.xrefBare;
      const { xrefTo: to = "", xrefOr: or } = place.dataset;
      const capital = or !== undefined && !entries.has(to);
      const name = capital ? entry.name.charAt(0).toUpperCase() + entry.name.slice(1) : entry.name;
      const titled = bare === "nameref" || number === null;
      const parentheses = !titled && (bare === "eqref" || (equation && bare !== "ref"));
      const before = `${bare === undefined && name !== "" ? name + NBSP : ""}${parentheses ? "(" : ""}`;
      // the link (a span in another link), with a text before and after it
      const link = place.firstElementChild;
      if (link === null) return;
      if (capital) {
        place.dataset.xrefIs = or;
        if (link.hasAttribute("href")) link.setAttribute("href", `#${or}`);
      } else if (place.dataset.xrefIs !== undefined) {
        delete place.dataset.xrefIs;
        if (link.hasAttribute("href")) link.setAttribute("href", `#${to}`);
      }
      if (place.childNodes.length === 1) {
        link.before("");
        link.after("");
      }
      setText(place.firstChild, before);
      const text = link.querySelector("summary") ?? link;
      if (titled && entry.title !== undefined) {
        setTitle(text, entry.title, within);
        this.#formulas ||= text.querySelector(".math") !== null;
      } else setText(text, number ?? "");
      setText(place.lastChild, parentheses ? ")" : "");
    });
  }
}
