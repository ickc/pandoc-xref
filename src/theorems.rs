//! Theorems and proofs, as LaTeX's amsthm makes them: pandoc-amsthm 4's
//! `amsthm:` map, unchanged (its README is the manual).
//!
//! The metadata declares the environments (`amsthm: {plain: [Theorem:
//! [Lemma]], definition: [Definition], ...}`, with options); a div of one's
//! class is one. In LaTeX (and beamer) they are amsthm's own: `\newtheorem`s
//! in `header-includes`, `\begin{...}...\end{...}` around each div. In any
//! other format they are numbered as amsthm would (counters shared, within
//! sections), with their headings and bodies in their style's fonts, and
//! proofs end with a symbol. References to them are [`crate::refs`]'s.
//!
//! A port of ickc/pandoc-amsthm's amsthm.lua (the same author and licence).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::BuildHasher;

use panir::{
    Attr, Block, Ctx, Div, Filter, Inline, Math, MathType, Meta, MetaValue, Order, Span,
    inlines_of, items, lua_number, stringify, to_roman_numeral,
};

use crate::writer::{Writer, depth_of};
use crate::{HTML_LIKE, add_header_include, warn};

/// Keys of the metadata that are options, not styles.
const OPTION_KEYS: [&str; 8] = [
    "styles",
    "name_to_text",
    "parent_counter",
    "counter_depth",
    "counter_ignore_headings",
    "css",
    "swapnumbers",
    "qed_symbol",
];
const CSS: &str = "<style>\n:where(.amsthm-qed) { float: right; }\n</style>";

pub(crate) const PORTING_GUIDE: &str = "https://ickc.github.io/pandoc-amsthm/porting.html";

/// Whether an `info` attribute reads as it did as markdown in v3: ASCII
/// letters and digits, Lua's spaces, anything not ASCII and `,.;:!?()/-`;
/// not an apostrophe, which markdown made a typographic one.
fn is_plain_text(text: &str) -> bool {
    text.chars().all(|c| {
        c.is_ascii_alphanumeric() || !c.is_ascii() || " \t\n\x0b\x0c\r,.;:!?()/-".contains(c)
    })
}

/// Whether a note holds math, a citation, an image or raw TeX, where a `]`
/// would end LaTeX's optional argument: the original braces it then.
fn needs_brace(note: &mut [Inline], ctx: &mut Ctx) -> Option<bool> {
    struct Scan(bool);
    impl Filter for Scan {
        fn inline(&mut self, x: &mut Inline, _: &mut Ctx) -> Option<Vec<Inline>> {
            self.0 |= matches!(
                x,
                Inline::Math(_) | Inline::Cite(_) | Inline::Image(_) | Inline::RawInline(_)
            );
            None
        }
    }
    let mut scan = Scan(false);
    for x in note {
        // (a walk of x is of what is in it, as Lua's `e:walk`)
        scan.inline(x, ctx);
        ctx.apply(x, &mut scan)?;
    }
    Some(scan.0)
}

// ---------------------------------------------------------------------------
// Fonts: an element of one around each Str, and what that does to nesting

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Font {
    Bold,
    Italic,
    SmallCaps,
}

impl Font {
    fn named(name: &str) -> Option<Font> {
        match name {
            "bold" => Some(Font::Bold),
            "italic" => Some(Font::Italic),
            "smallcaps" => Some(Font::SmallCaps),
            _ => None,
        }
    }

    fn latex(self) -> &'static str {
        match self {
            Font::Bold => "\\bfseries",
            Font::Italic => "\\itshape",
            Font::SmallCaps => "\\scshape",
        }
    }

    fn wrap(self, content: Vec<Inline>) -> Inline {
        match self {
            Font::Bold => Inline::Strong(content),
            Font::Italic => Inline::Emph(content),
            Font::SmallCaps => Inline::SmallCaps(content),
        }
    }

    fn is(self, x: &Inline) -> bool {
        matches!(
            (self, x),
            (Font::Bold, Inline::Strong(_))
                | (Font::Italic, Inline::Emph(_))
                | (Font::SmallCaps, Inline::SmallCaps(_))
        )
    }

    /// The content of an inline that is this font's element.
    fn content_mut(self, x: &mut Inline) -> Option<&mut Vec<Inline>> {
        match (self, x) {
            (Font::Bold, Inline::Strong(xs))
            | (Font::Italic, Inline::Emph(xs))
            | (Font::SmallCaps, Inline::SmallCaps(xs)) => Some(xs),
            _ => None,
        }
    }

    /// In LaTeX, the font of the text around a reference applies to what
    /// a citation and `\ref` print; `\eqref` is upright, which undoes a
    /// shape (italic, small caps) but not bold.
    fn applies_to(self, x: &Inline) -> bool {
        match x {
            Inline::Cite(_) => true,
            Inline::RawInline(raw) if raw.format.as_str() == "tex" => {
                match crate::refs::raw_ref(&raw.text) {
                    Some(("ref" | "nameref", _)) => true,
                    Some(("eqref", _)) => self == Font::Bold,
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

/// Joins elements of the font next to each other, or with one Space between.
fn merge_consecutive(font: Font, content: &mut Vec<Inline>) {
    let mut out: Vec<Inline> = vec![];
    let mut run: Option<Vec<Inline>> = None;
    let mut taken = std::mem::take(content).into_iter().peekable();
    while let Some(mut x) = taken.next() {
        if let Some(xs) = font.content_mut(&mut x) {
            run.get_or_insert_with(Vec::new).append(xs);
        } else if let (Some(r), Inline::Space) = (&mut run, &x)
            && taken.peek().is_some_and(|next| font.is(next))
        {
            r.push(Inline::Space);
        } else {
            if let Some(r) = run.take() {
                out.push(font.wrap(r));
            }
            out.push(x);
        }
    }
    if let Some(r) = run {
        out.push(font.wrap(r));
    }
    *content = out;
}

/// Each Str in the font; an element of the font in it undone for emphasis
/// (`\emph` toggles), flattened for the others (bold in bold is bold); the
/// references the font applies to in it, whole; then neighbouring elements of
/// the font in a block joined.
struct Wrap(Font);

impl Filter for Wrap {
    fn inline(&mut self, x: &mut Inline, ctx: &mut Ctx) -> Option<Vec<Inline>> {
        let font = self.0;
        if let Inline::Cite(cite) = x {
            // (the walk has been inside it, at its prefixes and suffixes, which
            // are set with the rest of it: taken back)
            for c in &mut cite.citations {
                ctx.apply(&mut c.prefix, &mut Unwrap(font))?;
                ctx.apply(&mut c.suffix, &mut Unwrap(font))?;
            }
            ctx.apply(&mut cite.content, &mut Unwrap(font))?;
        }
        if matches!(x, Inline::Str(_)) || font.applies_to(x) {
            return Some(vec![font.wrap(vec![std::mem::replace(x, Inline::Space)])]);
        }
        let content = font.content_mut(x)?;
        if font == Font::Italic {
            let undone = std::mem::take(content).into_iter().flat_map(|mut child| {
                if let Some(xs) = font.content_mut(&mut child) {
                    std::mem::take(xs)
                } else if matches!(child, Inline::Space | Inline::SoftBreak | Inline::LineBreak) {
                    vec![child]
                } else {
                    vec![font.wrap(vec![child])]
                }
            });
            return Some(undone.collect());
        }
        let flat = std::mem::take(content).into_iter().flat_map(|mut child| {
            match font.content_mut(&mut child) {
                Some(xs) => std::mem::take(xs),
                None => vec![child],
            }
        });
        *content = flat.collect();
        None
    }

    fn block(&mut self, x: &mut Block, _: &mut Ctx) -> Option<Vec<Block>> {
        if let Some(content) = x.inlines_mut() {
            merge_consecutive(self.0, content);
        }
        None
    }
}

/// Undoes `Wrap` in what it has walked: for italics the same again, as they
/// toggle; else the font's elements opened.
struct Unwrap(Font);

impl Filter for Unwrap {
    fn inline(&mut self, x: &mut Inline, _: &mut Ctx) -> Option<Vec<Inline>> {
        if self.0 == Font::Italic {
            if matches!(x, Inline::Str(_)) {
                return Some(vec![Inline::Emph(vec![std::mem::replace(
                    x,
                    Inline::Space,
                )])]);
            }
            let Inline::Emph(content) = x else {
                return None;
            };
            let undone = std::mem::take(content)
                .into_iter()
                .flat_map(|child| match child {
                    Inline::Emph(xs) => xs,
                    Inline::Space | Inline::SoftBreak | Inline::LineBreak => vec![child],
                    other => vec![Inline::Emph(vec![other])],
                });
            return Some(undone.collect());
        }
        self.0.content_mut(x).map(std::mem::take)
    }
}

// ---------------------------------------------------------------------------
// The environments

#[derive(Clone)]
struct Style {
    headfont: Vec<Font>,
    bodyfont: Vec<Font>,
    headpunct: String,
    /// " ", "newline", or a length (LaTeX).
    headspace: String,
    /// LaTeX only, as below and indent.
    above: String,
    below: String,
    indent: String,
}

impl Style {
    fn builtin(headfont: &[Font], bodyfont: &[Font]) -> Self {
        Style {
            headfont: headfont.to_vec(),
            bodyfont: bodyfont.to_vec(),
            headpunct: ".".into(),
            headspace: " ".into(),
            above: String::new(),
            below: String::new(),
            indent: String::new(),
        }
    }
}

fn builtin_styles() -> BTreeMap<String, Style> {
    BTreeMap::from([
        (
            "plain".into(),
            Style::builtin(&[Font::Bold], &[Font::Italic]),
        ),
        ("definition".into(), Style::builtin(&[Font::Bold], &[])),
        ("remark".into(), Style::builtin(&[Font::Italic], &[])),
    ])
}

struct Theorem {
    style: String,
    env_name: String,
    text: String,
    parent_counter: Option<String>,
    shared_counter: Option<String>,
    numbered: bool,
    proof: bool,
}

impl Theorem {
    fn new(
        style: &str,
        name: &str,
        text: &str,
        parent_counter: Option<String>,
        shared_counter: Option<String>,
    ) -> Self {
        let (env_name, numbered) = match name.strip_suffix('*') {
            Some(stripped) => (stripped, false),
            None => (name, true),
        };
        let parent_counter = parent_counter.filter(|p| {
            let known = depth_of(p).is_some();
            if !known {
                warn(format!("unsupported parent_counter {p}, ignoring"));
            }
            known
        });
        let shared_counter = shared_counter.filter(|_| !(numbered && parent_counter.is_some()));
        Theorem {
            style: style.into(),
            env_name: env_name.into(),
            text: if text.is_empty() {
                env_name.into()
            } else {
                text.into()
            },
            parent_counter,
            shared_counter,
            numbered,
            proof: false,
        }
    }

    fn proof(text: Option<&str>) -> Self {
        Theorem {
            proof: true,
            ..Theorem::new("proof", "proof*", text.unwrap_or("Proof"), None, None)
        }
    }

    fn latex(&self) -> String {
        let (env, text) = (&self.env_name, &self.text);
        match (&self.shared_counter, &self.parent_counter) {
            _ if !self.numbered => format!("\\newtheorem*{{{env}}}{{{text}}}"),
            (Some(shared), _) => format!("\\newtheorem{{{env}}}[{shared}]{{{text}}}"),
            (None, Some(parent)) => format!("\\newtheorem{{{env}}}{{{text}}}[{parent}]"),
            (None, None) => format!("\\newtheorem{{{env}}}{{{text}}}"),
        }
    }

    fn class_name(&self) -> String {
        self.env_name.replace(' ', "_")
    }

    fn counter_name(&self) -> &str {
        self.shared_counter.as_deref().unwrap_or(&self.env_name)
    }
}

/// The heading levels in a counter's number, `first` to `depth`; a heading
/// at one of them restarts it.
#[derive(Clone, Copy)]
struct Counter {
    first: i64,
    depth: f64,
}

impl Default for Counter {
    fn default() -> Self {
        Counter {
            first: 1,
            depth: 0.0,
        }
    }
}

/// An environment as references know it: its id, its name, its number, if it
/// has one, and its note, which is its title (a proof's is not, in LaTeX).
pub(crate) type Named = (String, String, Option<String>, Vec<Inline>);

/// What the metadata declares, and the counters.
pub(crate) struct Theorems {
    css: bool,
    styles: BTreeMap<String, Style>,
    user_styles: Vec<String>,
    swapnumbers: bool,
    qed_symbol: String,
    counters: BTreeMap<String, Counter>,
    numbered_depth: f64,
    part_level: Option<i64>,
    proof_name: Option<String>,
    /// In order.
    theorems: Vec<Theorem>,
    /// Each class's theorem, an index into `theorems`.
    by_class: HashMap<String, usize>,
    counter_depth: f64,
    ignored_headings: BTreeSet<String>,
    header_counters: BTreeMap<i64, i64>,
    theorem_counters: HashMap<String, i64>,
    /// An info attribute with markup, once a document.
    warned_info: bool,
    /// For a page that counts: places, not numbers.
    page: bool,
}

/// The name a metadata key stands for: a value is markdown, so
/// `Conjecture\*` in a list is `Conjecture*`, a key is as written; a
/// backslash before punctuation is dropped, as markdown drops it.
fn meta_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut chars = key.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.next_if(|&next| c == '\\' && next.is_ascii_punctuation()) {
            Some(escaped) => out.push(escaped),
            None => out.push(c),
        }
    }
    out
}

fn read_font(value: Option<&MetaValue>, place: &str) -> Vec<Font> {
    let mut font = vec![];
    for v in items(value) {
        let name = stringify(v);
        match Font::named(&name) {
            Some(f) => font.push(f),
            None if name == "normal" => {}
            None => warn(format!(
                "unknown font {name} in {place}; use bold, italic, smallcaps or normal"
            )),
        }
    }
    font
}

/// amsthm's styles, and those under `styles` (`\newtheoremstyle`'s
/// arguments; what is left out as for a theorem), with the names of the
/// user's, sorted.
fn read_styles(value: Option<&MetaValue>) -> (BTreeMap<String, Style>, Vec<String>) {
    let mut styles = builtin_styles();
    let Some(MetaValue::MetaMap(map)) = value else {
        return (styles, vec![]);
    };
    let mut kept = vec![];
    // by name, as the original sorts them (a map keeps its document's order)
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    for (name, spec) in entries {
        let name = name.as_str();
        if OPTION_KEYS.contains(&name) {
            warn(format!(
                "a style cannot be called {name}, which is an option of its own; ignoring it"
            ));
        } else if name == "proof" {
            warn("a style cannot be called proof, which lists the proof environments; ignoring it");
        } else if let MetaValue::MetaMap(settings) = spec {
            let get = |key: &str, default: &str| {
                settings.get(key).map_or_else(|| default.into(), stringify)
            };
            let place = format!("style {name}");
            let style = Style {
                headfont: settings
                    .get("headfont")
                    .map_or_else(|| vec![Font::Bold], |v| read_font(Some(v), &place)),
                bodyfont: read_font(settings.get("bodyfont"), &place),
                headpunct: get("headpunct", "."),
                headspace: get("headspace", " "),
                above: get("above", ""),
                below: get("below", ""),
                indent: get("indent", ""),
            };
            styles.insert(name.into(), style);
            kept.push(name.into());
        } else {
            warn(format!(
                "style {name} is not a map of its settings; ignoring it"
            ));
        }
    }
    (styles, kept)
}

/// How many heading levels step their LaTeX counters: none without -N, else
/// as deep as secnumdepth.
fn numbered_depth(meta: &Meta, writer: &Writer, top: &str) -> f64 {
    if writer.number_sections == Some(false) {
        return 0.0;
    }
    let text = match meta.get("secnumdepth") {
        // (false: as if unset, but not the variable)
        Some(v) => panir::given(v).map(stringify),
        None => writer.secnumdepth.clone(),
    };
    let secnumdepth = text.and_then(|t| lua_number(&t)).unwrap_or(5.0);
    secnumdepth - depth_of(top).unwrap_or(0) as f64 + 2.0
}

/// The text of the math, raw TeX and words in a value.
#[derive(Default)]
struct Texts(Vec<String>);

impl Filter for Texts {
    fn inline(&mut self, x: &mut Inline, _: &mut Ctx) -> Option<Vec<Inline>> {
        match x {
            Inline::Math(m) => self.0.push(m.text.to_string()),
            Inline::RawInline(r) => self.0.push(r.text.to_string()),
            Inline::Str(s) => self.0.push(s.to_string()),
            _ => {}
        }
        None
    }
}

fn read_options(meta: &Meta, writer: &Writer) -> Result<Theorems, String> {
    let empty = Meta::new();
    // (an empty `amsthm:` is text, not a map: it defines nothing)
    let opt = match meta.get("amsthm") {
        Some(MetaValue::MetaMap(map)) => map,
        _ => &empty,
    };

    let name_to_text: HashMap<String, String> = match opt.get("name_to_text") {
        Some(MetaValue::MetaMap(map)) => map
            .iter()
            .map(|(k, v)| (meta_key(k), stringify(v)))
            .collect(),
        // (`name_to_text:` or `""` names nothing)
        None => HashMap::new(),
        Some(v) if stringify(v).is_empty() => HashMap::new(),
        Some(_) => {
            warn("name_to_text is not a map from names to their text; ignoring it");
            HashMap::new()
        }
    };
    // one unit for every environment, or a map of them by name
    let (parent_counters, parent_counter): (HashMap<String, String>, Option<String>) =
        match opt.get("parent_counter") {
            Some(MetaValue::MetaMap(map)) => (
                map.iter()
                    .map(|(k, v)| (meta_key(k), stringify(v)))
                    .collect(),
                None,
            ),
            Some(other) => (HashMap::new(), Some(stringify(other))),
            None => (HashMap::new(), None),
        };
    let parent_of = |name: &str| {
        parent_counters
            .get(name)
            .cloned()
            .or_else(|| parent_counter.clone())
    };
    let text_of = |name: &str| name_to_text.get(name).cloned().unwrap_or_default();

    let mut theorems = vec![];
    let (styles, user_styles) = read_styles(opt.get("styles"));
    let order = ["plain", "definition", "remark"].into_iter().chain(
        user_styles
            .iter()
            .map(String::as_str)
            .filter(|s| !["plain", "definition", "remark"].contains(s)),
    );
    for style in order {
        for entry in items(opt.get(style)) {
            if let MetaValue::MetaMap(map) = entry {
                // a name, and the names sharing its counter, by name, as the
                // original sorts them (a map keeps its document's order)
                let mut entries: Vec<_> = map.iter().collect();
                entries.sort_by(|a, b| a.0.cmp(b.0));
                for (key, value) in entries {
                    let key = meta_key(key);
                    let owner = Theorem::new(style, &key, &text_of(&key), parent_of(&key), None);
                    // a name under it shares its counter; an unnumbered one
                    // has none, so each is numbered on its own then
                    let numbered = owner.numbered;
                    let owner_name = owner.env_name.clone();
                    theorems.push(owner);
                    let shared = match value {
                        MetaValue::MetaList(xs) => xs.iter().map(stringify).collect(),
                        other => vec![stringify(other)],
                    };
                    for name in shared {
                        let (parent, counter) = if numbered {
                            (None, Some(key.clone()))
                        } else {
                            (parent_of(&name), None)
                        };
                        let t = Theorem::new(style, &name, &text_of(&name), parent, counter);
                        if t.numbered && !numbered {
                            let env = &t.env_name;
                            warn(format!(
                                "{owner_name} is unnumbered, so it has no counter for {env} to share; numbering {env} on its own"
                            ));
                        }
                        theorems.push(t);
                    }
                }
            } else {
                let name = stringify(entry);
                theorems.push(Theorem::new(
                    style,
                    &name,
                    &text_of(&name),
                    parent_of(&name),
                    None,
                ));
            }
        }
    }
    // (an empty name is none, as for any environment: "Proof", and in LaTeX
    // babel's)
    let proof_name = name_to_text.get("proof").filter(|n| !n.is_empty()).cloned();
    theorems.push(Theorem::proof(proof_name.as_deref()));
    let by_class: HashMap<String, usize> = theorems
        .iter()
        .enumerate()
        .map(|(i, t)| (t.class_name(), i))
        .collect();

    let top = writer.top_level_division(meta);
    // with parts at level 1: a part steps no other counter, and is in a
    // theorem's number only when theorems are numbered within parts
    let part_level = (top == "part").then_some(1);
    let explicit = panir::given(opt.get("counter_depth")).and_then(|v| lua_number(&stringify(v)));
    let mut counters = BTreeMap::new();
    let mut counter_depth = explicit.unwrap_or(0.0);
    for t in theorems
        .iter()
        .filter(|t| t.numbered && t.shared_counter.is_none())
    {
        let mut c = Counter {
            first: 1,
            depth: explicit.unwrap_or(0.0),
        };
        if let (None, Some(parent)) = (explicit, &t.parent_counter) {
            // within the heading level that LaTeX would number within
            c.depth =
                (depth_of(parent).unwrap_or(0) - depth_of(&top).unwrap_or(0) + 1).max(0) as f64;
            if part_level.is_some() && parent != "part" {
                c.first = 2;
            }
        }
        counters.insert(t.counter_name().to_string(), c);
        counter_depth = counter_depth.max(c.depth);
    }
    for name in parent_counters.keys() {
        if let Some(shared) = by_class
            .get(&name.replace(' ', "_"))
            .and_then(|&i| theorems[i].shared_counter.as_ref())
        {
            warn(format!(
                "{name} shares the counter of {shared}, so its parent_counter is {shared}'s; ignoring the one given"
            ));
        }
    }

    let ignored_headings = panir::given(opt.get("counter_ignore_headings"))
        .map_or_else(BTreeSet::new, |v| items(v).iter().map(stringify).collect());
    // where pandoc starts numbering sections (--number-offset)
    let header_counters = (1..=counter_depth.floor() as i64)
        .map(|i| {
            (
                i,
                writer
                    .number_offset
                    .get(i as usize - 1)
                    .copied()
                    .unwrap_or(0),
            )
        })
        .collect();

    // the end-of-proof symbol as TeX math: the text of its math, raw TeX and words
    let mut qed_symbol = "\\Box".to_string();
    match opt.get("qed_symbol") {
        Some(v @ (MetaValue::MetaInlines(_) | MetaValue::MetaString(_))) => {
            let mut texts = Texts::default();
            panir::apply(&mut inlines_of(v)?, &mut texts, None).map_err(|e| e.to_string())?;
            if !texts.0.is_empty() {
                qed_symbol = texts.0.join(" ");
            }
        }
        Some(_) => warn("qed_symbol is not math or text; ignoring it"),
        None => {}
    }

    Ok(Theorems {
        css: opt.get("css").is_none_or(|v| stringify(v) != "false"),
        styles,
        user_styles,
        swapnumbers: opt
            .get("swapnumbers")
            .is_some_and(|v| stringify(v) == "true"),
        qed_symbol,
        counters,
        numbered_depth: numbered_depth(meta, writer, &top),
        part_level,
        proof_name,
        theorems,
        by_class,
        counter_depth,
        ignored_headings,
        header_counters,
        page: false,
        theorem_counters: HashMap::new(),
        warned_info: false,
    })
}

impl Theorems {
    /// The definitions, for the header.
    fn latex(&self) -> String {
        let mut lines = vec![];
        if self.qed_symbol != "\\Box" {
            lines.push(format!(
                "\\renewcommand{{\\qedsymbol}}{{\\ensuremath{{{}}}}}",
                self.qed_symbol
            ));
        }
        // \newtheoremstyle{name}{above}{below}{body font}{indent}{heading font}
        //   {punctuation}{space after the heading}{heading layout}
        // (\normalfont for none: an empty argument is the font around it)
        let fonts = |font: &[Font]| match font.iter().map(|f| f.latex()).collect::<String>() {
            s if s.is_empty() => "\\normalfont".to_string(),
            s => s,
        };
        for name in &self.user_styles {
            let s = &self.styles[name];
            let space = if s.headspace == "newline" {
                "\\newline"
            } else {
                &s.headspace
            };
            lines.push(format!(
                "\\newtheoremstyle{{{name}}}{{{}}}{{{}}}{{{}}}{{{}}}{{{}}}{{{}}}{{{space}}}{{}}",
                s.above,
                s.below,
                fonts(&s.bodyfont),
                s.indent,
                fonts(&s.headfont),
                s.headpunct,
            ));
        }
        if self.swapnumbers {
            lines.push("\\swapnumbers".into()); // before \newtheorem, which takes the order from it
        }
        if let Some(name) = &self.proof_name {
            // at the start of the document, after babel names the proof
            lines.push(format!(
                "\\AtBeginDocument{{\\renewcommand{{\\proofname}}{{{name}}}}}"
            ));
        }
        let mut style = "";
        for t in self.theorems.iter().filter(|t| !t.proof) {
            if t.style != style {
                style = &t.style;
                lines.push(format!("\\theoremstyle{{{style}}}"));
            }
            lines.push(t.latex());
        }
        lines.join("\n")
    }

    /// The environment a div is, by its classes; none for one naming two.
    fn find(&self, classes: &[panir::Text], warn_two: bool) -> Option<usize> {
        let mut found = None;
        let mut others: Vec<&str> = vec![];
        for c in classes {
            match (self.by_class.get(c.as_str()), found) {
                (Some(&t), None) => found = Some(t),
                (Some(&t), Some(f)) if t != f && !others.contains(&c.as_str()) => others.push(c),
                _ => {}
            }
        }
        if !others.is_empty() {
            if let (true, Some(f)) = (warn_two, found) {
                warn(format!(
                    "multiple environments found: {}, {}; skipping",
                    self.theorems[f].class_name(),
                    others.join(", ")
                ));
            }
            return None;
        }
        found
    }

    /// The heading, as amsthm's `\thmhead` writes it: the name and the
    /// number in the style's heading font, the number upright, the note in
    /// parentheses in the note font, and the punctuation; then the space
    /// after the heading.
    fn header(
        &mut self,
        t: usize,
        note: Option<Vec<Inline>>,
        ctx: &mut Ctx,
    ) -> Option<(Vec<Inline>, Option<String>)> {
        let theorem = &self.theorems[t];
        if theorem.proof {
            // "Proof.", in italics; or the note, in italics but its
            // references, for the whole heading
            let Some(mut note) = note else {
                let title = Inline::Emph(panir::inlines(&format!("{}.", theorem.text)));
                return Some((vec![title, Inline::Space], None));
            };
            // each Str in italics, emphasis in it upright, references as the
            // font applies to them; then neighbouring italics joined
            ctx.apply(&mut note, &mut Wrap(Font::Italic))?;
            merge_consecutive(Font::Italic, &mut note);
            note.extend([Inline::Emph(vec![".".into()]), Inline::Space]);
            return Some((note, None));
        }
        let style = &self.styles[&theorem.style];
        let head = style.headfont.clone();
        let mut number = None;
        if theorem.numbered {
            let name = theorem.counter_name().to_string();
            let count = self.theorem_counters.entry(name.clone()).or_insert(0);
            *count += 1;
            let count = *count;
            let counter = self.counters.get(&name).copied().unwrap_or_default();
            let mut parts: Vec<String> = (counter.first..=counter.depth.floor() as i64)
                .map(|level| {
                    let n = self.header_counters.get(&level).copied().unwrap_or(0);
                    // \thepart is a Roman numeral, and empty before the first part
                    match (Some(level) == self.part_level, n > 0) {
                        (true, true) => to_roman_numeral(n),
                        (true, false) => String::new(),
                        (false, _) => n.to_string(),
                    }
                })
                .collect();
            parts.push(count.to_string());
            number = Some(parts.join("."));
        }

        let mut runs: Vec<(Vec<Inline>, Vec<Font>)> =
            vec![(panir::inlines(&theorem.text), head.clone())];
        match number.clone() {
            // \swappedhead: the number first, in the heading font, then a tie
            Some(n) if self.swapnumbers => {
                runs.insert(0, (vec![self.shown(n), "\u{a0}".into()], head.clone()))
            }
            Some(n) => runs.push((
                vec![Inline::Space, self.shown(n)],
                head.iter().copied().filter(|&f| f == Font::Bold).collect(),
            )),
            None => {}
        }
        if let Some(note) = note {
            let mut run = vec![Inline::Space, "(".into()];
            match self.page {
                true => run.push(crate::page::title(note)),
                false => run.extend(note),
            }
            run.push(")".into());
            runs.push((run, vec![]));
        }
        runs.push((vec![style.headpunct.as_str().into()], head));
        let mut out = join_runs(runs);
        out.push(if style.headspace == "newline" {
            Inline::LineBreak
        } else {
            Inline::Space
        });
        Some((out, number))
    }
}

/// The inlines in the elements of a font.
fn in_font(content: Vec<Inline>, font: &[Font]) -> Vec<Inline> {
    font.iter()
        .rev()
        .fold(content, |inner, f| vec![f.wrap(inner)])
}

/// Runs of inlines, each with its font, each stretch of one font in its
/// elements once ("Theorem 1." one Strong, not three).
fn join_runs(runs: Vec<(Vec<Inline>, Vec<Font>)>) -> Vec<Inline> {
    let mut out = vec![];
    let mut current: Option<(Vec<Inline>, Vec<Font>)> = None;
    for (run, font) in runs {
        match &mut current {
            Some((content, f)) if *f == font => content.extend(run),
            _ => {
                if let Some((content, f)) = current.take() {
                    out.extend(in_font(content, &f));
                }
                current = Some((run, font));
            }
        }
    }
    if let Some((content, f)) = current {
        out.extend(in_font(content, &f));
    }
    out
}

// ---------------------------------------------------------------------------
// The body of an environment

/// Environments in a body, held out of it (`Hold`) while the body is set
/// in its font, then put back (`Restore`). Each placeholder's attribute
/// starts with a mark no document can know (the original's is the address
/// of its list), so a div of the user's with the attribute is not taken for
/// one.
struct Hold<'a> {
    options: &'a Theorems,
    mark: String,
    held: Vec<Option<Block>>,
}

impl Filter for Hold<'_> {
    fn order(&self) -> Order {
        Order::Topdown
    }

    fn block(&mut self, x: &mut Block, ctx: &mut Ctx) -> Option<Vec<Block>> {
        let Block::Div(d) = x else { return None };
        self.options.find(&d.attr.classes, false)?;
        let placeholder = Div {
            attr: Attr::new(
                "",
                &[],
                &[(
                    "amsthm-held",
                    &format!("{}{}", self.mark, self.held.len() + 1),
                )],
            ),
            content: vec![],
        };
        self.held
            .push(Some(std::mem::replace(x, placeholder.into())));
        ctx.skip_children();
        None
    }
}

struct Restore<'a>(&'a str, Vec<Option<Block>>);

impl Filter for Restore<'_> {
    fn block(&mut self, x: &mut Block, _: &mut Ctx) -> Option<Vec<Block>> {
        let Block::Div(d) = x else { return None };
        let i: usize = d
            .attr
            .get("amsthm-held")?
            .strip_prefix(self.0)?
            .parse()
            .ok()?;
        Some(vec![self.1.get_mut(i.checked_sub(1)?)?.take()?])
    }
}

/// amsthm's \mathqed, \quad\qedsymbol (a space between where the symbol
/// starts with a letter).
fn qed_math(options: &Theorems) -> String {
    let space = if options
        .qed_symbol
        .starts_with(|c: char| c.is_ascii_alphabetic())
    {
        " "
    } else {
        ""
    };
    format!("\\quad{space}{}", options.qed_symbol)
}

fn qed_span(options: &Theorems) -> Inline {
    Span {
        attr: Attr::new("", &["amsthm-qed"], &[]),
        content: vec![
            Math {
                math_type: MathType::InlineMath,
                text: qed_math(options).into(),
            }
            .into(),
        ],
    }
    .into()
}

/// amsthm's \qedhere: the symbol where it is, \mathqed in math, \qed (after
/// the spaces before it) in text; environments in this one keep theirs.
struct Qedhere<'a> {
    options: &'a Theorems,
    placed: bool,
}

impl Filter for Qedhere<'_> {
    fn order(&self) -> Order {
        Order::Topdown
    }

    fn block(&mut self, x: &mut Block, ctx: &mut Ctx) -> Option<Vec<Block>> {
        if let Block::Div(d) = x
            && self.options.find(&d.attr.classes, false).is_some()
        {
            ctx.skip_children();
        }
        None
    }

    fn inline(&mut self, x: &mut Inline, _: &mut Ctx) -> Option<Vec<Inline>> {
        let Inline::Math(m) = x else { return None };
        // `\qedhere` not followed by a letter
        let mut out = String::new();
        let mut rest: &str = &m.text;
        while let Some(i) = rest.find("\\qedhere") {
            let after = &rest[i + "\\qedhere".len()..];
            out += &rest[..i];
            if after.starts_with(|c: char| c.is_ascii_alphabetic()) {
                out += "\\qedhere";
            } else {
                out += &qed_math(self.options);
                self.placed = true;
            }
            rest = after;
        }
        out += rest;
        m.text = out.into();
        None
    }

    fn inlines(&mut self, xs: &mut Vec<Inline>, _: &mut Ctx) -> Option<()> {
        let is_qedhere = |x: &Inline| {
            matches!(x, Inline::RawInline(r) if matches!(r.format.as_str(), "tex" | "latex")
                && r.text.trim_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']) == "\\qedhere")
        };
        if !xs.iter().any(is_qedhere) {
            return Some(());
        }
        let mut out: Vec<Inline> = vec![];
        for x in std::mem::take(xs) {
            if is_qedhere(&x) {
                // (\qed starts with \unskip)
                while matches!(
                    out.last(),
                    Some(Inline::Space | Inline::SoftBreak | Inline::LineBreak)
                ) {
                    out.pop();
                }
                out.push(qed_span(self.options));
                self.placed = true;
            } else {
                out.push(x);
            }
        }
        *xs = out;
        Some(())
    }
}

/// The inlines of a paragraph or plain text.
fn para_inlines(block: &mut Block) -> Option<&mut Vec<Inline>> {
    match block {
        Block::Para(xs) | Block::Plain(xs) => Some(xs),
        _ => None,
    }
}

/// Takes a div's note out of it: a span with class `info` that starts its
/// first paragraph, as pandoc has read it, with the space after it, and the
/// paragraph if nothing is left in it (the span's other attributes
/// ignored); without one, or with a blank one, its `info` attribute, as
/// plain text, the spaces at its ends dropped.
fn take_note(div: &mut Div, options: &mut Theorems) -> Option<Vec<Inline>> {
    let mut note = None;
    if let Some(first) = div.content.first_mut().and_then(para_inlines)
        && let Some(Inline::Span(span)) = first.first()
        && span.attr.has_class("info")
    {
        let Inline::Span(span) = first.remove(0) else {
            unreachable!()
        };
        let blank = |x: &Inline| matches!(x, Inline::Space | Inline::SoftBreak | Inline::LineBreak);
        note = Some(span.content).filter(|n| !n.iter().all(blank));
        if matches!(first.first(), Some(Inline::Space | Inline::SoftBreak)) {
            first.remove(0);
        }
        if first.is_empty() {
            div.content.remove(0);
        }
    }
    let lua_space = [' ', '\t', '\n', '\x0b', '\x0c', '\r'];
    if let Some(info) = div
        .attr
        .get("info")
        .map(|i| i.trim_matches(lua_space))
        .filter(|i| !i.is_empty())
    {
        if note.is_some() {
            warn(format!(
                "a note in both a leading [...]{{.info}} span and info=\"{info}\"; using the span"
            ));
        } else {
            if !is_plain_text(info) && !options.warned_info {
                options.warned_info = true;
                warn(format!(
                    "the info attribute is plain text since amsthm v4, so info=\"{info}\" is shown as typed; write the note as a leading [...]{{.info}} span to keep its markup (once per document; see {PORTING_GUIDE})"
                ));
            }
            note = Some(panir::inlines(info));
        }
    }
    note
}

/// Not LaTeX: the heading, the body's font, the end of a proof; and the
/// number, and the note.
fn environment(
    div: &mut Div,
    t: usize,
    options: &mut Theorems,
    ctx: &mut Ctx,
) -> Option<(Option<String>, Vec<Inline>)> {
    // (before the body is in its font, which the note is not)
    let note = take_note(div, options);
    let name = note.clone().unwrap_or_default();
    let (mut title, number) = options.header(t, note, ctx)?;
    let space = title.pop()?;
    let header = vec![
        Span {
            attr: Attr::new("", &["amsthm-title"], &[]),
            content: title,
        }
        .into(),
        space,
    ];

    let style = options.theorems[t].style.clone();
    let bodyfont = options
        .styles
        .get(&style)
        .map(|s| s.bodyfont.clone())
        .unwrap_or_default();
    if !bodyfont.is_empty() {
        let mut hold = Hold {
            options,
            mark: format!("{:x} ", std::hash::RandomState::new().hash_one(())),
            held: vec![],
        };
        ctx.apply(&mut div.content, &mut hold)?;
        let Hold { mark, held, .. } = hold;
        for font in bodyfont {
            ctx.apply(&mut div.content, &mut Wrap(font))?;
        }
        if !held.is_empty() {
            ctx.apply(&mut div.content, &mut Restore(&mark, held))?;
        }
    }
    match div.content.first_mut().and_then(para_inlines) {
        Some(first) => {
            first.splice(0..0, header);
        }
        None => div.content.insert(0, Block::Para(header)),
    }

    if options.theorems[t].proof {
        let mut qedhere = Qedhere {
            options,
            placed: false,
        };
        ctx.apply(&mut div.content, &mut qedhere)?;
        if !qedhere.placed {
            // amsthm's \qed, \nobreak\hfill\quad\openbox: as math, \quad\Box
            // (the \hfill is the CSS's)
            match div.content.last_mut().and_then(para_inlines) {
                Some(last) => last.push(qed_span(options)),
                None => div.content.push(Block::Para(vec![qed_span(options)])),
            }
        }
    }
    div.attr.classes.push("amsthm".into());
    let class = format!("amsthm-{style}");
    if !div.attr.classes.iter().any(|c| c.as_str() == class) {
        div.attr.classes.push(class.into());
    }
    Some((number, name))
}

/// LaTeX: the div's own blocks between `\begin{...}` and `\end{...}`, sharing
/// a line with the first and last paragraphs, in a bare div; and the note.
fn latex_environment(
    div: &mut Div,
    t: usize,
    options: &mut Theorems,
    ctx: &mut Ctx,
) -> Option<(Block, Vec<Inline>)> {
    let note = take_note(div, options);
    let name = note.clone().unwrap_or_default();
    let env = &options.theorems[t].env_name;
    let mut opening = vec![Inline::raw("latex", format!("\\begin{{{env}}}"))];
    if let Some(mut note) = note {
        let brace = needs_brace(&mut note, ctx)?;
        opening.push(Inline::raw("latex", if brace { "[{" } else { "[" }));
        opening.extend(note);
        opening.push(Inline::raw("latex", if brace { "}]" } else { "]" }));
    }
    if !div.attr.identifier.is_empty() {
        opening.push(Inline::raw(
            "latex",
            format!("\\label{{{}}}", div.attr.identifier),
        ));
    }
    let closing = Inline::raw("latex", format!("\\end{{{env}}}"));
    let mut content = std::mem::take(&mut div.content);
    match content.first_mut() {
        Some(Block::Para(first) | Block::Plain(first)) => {
            opening.push(Inline::raw("latex", "\n"));
            first.splice(0..0, opening);
        }
        _ => content.insert(0, Block::Plain(opening)),
    }
    match content.last_mut() {
        Some(Block::Para(last) | Block::Plain(last)) => {
            last.extend([Inline::raw("latex", "\n"), closing])
        }
        _ => content.push(Block::Plain(vec![closing])),
    }
    let block = Div {
        attr: Attr::default(),
        content,
    };
    Some((block.into(), name))
}

// ---------------------------------------------------------------------------
// What the walk calls

impl Theorems {
    /// The metadata's `amsthm:` map, its definitions added to the header.
    pub(crate) fn new(
        meta: &mut Meta,
        writer: &Writer,
        format: &str,
        latex: bool,
    ) -> Result<Theorems, String> {
        let options = read_options(meta, writer)?;
        if options
            .counters
            .values()
            .any(|c| c.depth >= c.first as f64 && options.numbered_depth < c.first as f64)
        {
            warn(
                "theorems are numbered within sections that are not numbered, so their numbers start with 0 as in LaTeX; pass -N (--number-sections)",
            );
        }
        if latex {
            // amsthm first, for the user's own \newtheoremstyle; the
            // environments last, to use those styles
            add_header_include(meta, Block::raw("latex", "\\usepackage{amsthm}"), true);
            add_header_include(meta, Block::raw("latex", options.latex()), false);
        } else if HTML_LIKE.contains(&format) && options.css {
            add_header_include(meta, Block::raw("html", CSS), false);
        }
        Ok(options)
    }

    /// For a page that counts (page.rs).
    pub(crate) fn for_page(mut self) -> Self {
        self.page = true;
        self
    }

    /// A number in a heading, or the place for it.
    fn shown(&self, number: String) -> Inline {
        match self.page {
            true => crate::page::number(),
            false => number.into(),
        }
    }

    /// What a page counts an environment with, and within which levels;
    /// none if it has no number.
    pub(crate) fn counter(&self, div: &Div) -> Option<(String, String)> {
        let theorem = &self.theorems[self.find(&div.attr.classes, false)?];
        if theorem.proof || !theorem.numbered {
            return None;
        }
        let name = theorem.counter_name();
        let counter = self.counters.get(name).copied().unwrap_or_default();
        let levels: Vec<String> = (counter.first..=counter.depth.floor() as i64)
            .map(|level| match Some(level) == self.part_level {
                true => format!("R{level}"),
                false => level.to_string(),
            })
            .collect();
        Some((format!("theorem {name}"), levels.join(" ")))
    }

    /// How a page is to count a heading for the environments, where not as
    /// any other.
    pub(crate) fn heading_as(&self, h: &panir::Header) -> Option<&'static str> {
        if h.level as f64 > self.numbered_depth
            || self.ignored_headings.contains(&stringify(&h.content))
        {
            return Some("skip");
        }
        (Some(h.level) == self.part_level).then_some("part")
    }

    /// Whether a div is an environment.
    pub(crate) fn has(&self, div: &Div) -> bool {
        self.find(&div.attr.classes, false).is_some()
    }

    /// A div that is an environment, written as one: what references need to
    /// know, and in LaTeX the block it becomes.
    pub(crate) fn block(
        &mut self,
        div: &mut Div,
        latex: bool,
        ctx: &mut Ctx,
    ) -> Option<(Named, Option<Block>)> {
        let t = self.find(&div.attr.classes, true)?;
        let id = div.attr.identifier.to_string();
        let name = self.theorems[t].text.clone();
        let titled = !self.theorems[t].proof;
        let title = |note: Vec<Inline>| if titled { note } else { vec![] };
        if latex {
            // (LaTeX has the number)
            let number = self.theorems[t].numbered.then(String::new);
            let (block, note) = latex_environment(div, t, self, ctx)?;
            return Some(((id, name, number, title(note)), Some(block)));
        }
        let (number, note) = environment(div, t, self, ctx)?;
        Some(((id, name, number, title(note)), None))
    }

    /// A heading: it steps the sections' counters.
    pub(crate) fn heading(&mut self, h: &panir::Header) {
        count(h, self);
    }
}

/// \section* and the like step no counter, nor do headings LaTeX doesn't
/// number.
fn count(h: &panir::Header, o: &mut Theorems) {
    let level = h.level;
    if level as f64 > o.counter_depth
        || level as f64 > o.numbered_depth
        || h.attr.has_class("unnumbered")
    {
        return;
    }
    if o.ignored_headings.contains(&stringify(&h.content)) {
        return;
    }
    *o.header_counters.entry(level).or_insert(0) += 1;
    if Some(level) != o.part_level {
        for deeper in level + 1..=o.counter_depth.floor() as i64 {
            o.header_counters.insert(deeper, 0);
        }
    }
    // restart each counter numbered within this level or above it
    for (name, c) in &o.counters {
        if c.first <= level && level as f64 <= c.depth {
            o.theorem_counters.remove(name);
        }
    }
}
