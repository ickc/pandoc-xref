//! Rewrites a document written for pandoc-crossref in this filter's syntax.
//!
//! Written from pandoc-crossref's manual and what it does; none of its code
//! was read.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use panir::{
    Block, Citation, CitationMode, Cite, Conversion, Ctx, Div, Filter, FilterError, Inline,
    MathType, Meta, MetaFields, MetaValue, Order, Pandoc, Span, Text, items, stringify,
};

use crate::kinds::capitalised;
use crate::refs::uncapitalised;
use crate::{LONGEST, short};

/// pandoc-crossref's prefixes of ids, and the kinds they are.
const PREFIXES: [(&str, &str); 5] = [
    ("fig", "figure"),
    ("tbl", "table"),
    ("eq", "equation"),
    ("lst", "listing"),
    ("sec", "section"),
];

/// Its options that have one of ours in their place: the names, by kind.
const REFERENCES: [(&str, &str); 5] = [
    ("figPrefix", "figure"),
    ("tblPrefix", "table"),
    ("eqnPrefix", "equation"),
    ("lstPrefix", "listing"),
    ("secPrefix", "section"),
];
const TITLES: [(&str, &str); 3] = [
    ("figureTitle", "figure"),
    ("tableTitle", "table"),
    ("listingTitle", "listing"),
];

/// Those with nothing to do, as the filter does it anyway or in LaTeX only.
const DROPPED: [&str; 4] = ["cref", "linkReferences", "autoSectionLabels", "listings"];

/// Those that have nothing in their place.
const GONE: [&str; 49] = [
    "autoEqnLabels",
    "autoFigLabels",
    "autoLstLabels",
    "autoTblLabels",
    "ccsDelim",
    "ccsLabelSep",
    "ccsTemplate",
    "chapDelim",
    "chaptersDepth",
    "codeBlockCaptions",
    "crossrefYaml",
    "customCrossrefYaml",
    "eqLabels",
    "eqnBlockInlineMath",
    "eqnBlockTemplate",
    "eqnDisplayTemplate",
    "eqnIndexTemplate",
    "eqnInlineTableTemplate",
    "eqnInlineTemplate",
    "equationNumberTeX",
    "figLabels",
    "figureTemplate",
    "listingTemplate",
    "listItemTitleDelim",
    "lofItemTemplate",
    "lofTitle",
    "lolTitle",
    "lotTitle",
    "lstLabels",
    "nameInLink",
    "numberSections",
    "pairDelim",
    "rangeDelim",
    "refDelim",
    "refIndexTemplate",
    "secHeaderDelim",
    "secHeaderTemplate",
    "secLabels",
    "secLevelLabels",
    "sectionsDepth",
    "subfigGrid",
    "subfigLabels",
    "subfigureChildTemplate",
    "subfigureRefIndexTemplate",
    "subfigureTemplate",
    "tableEqns",
    "tableTemplate",
    "tblLabels",
    "titleDelim",
];

fn warn(message: impl std::fmt::Display) {
    eprintln!("[pandoc-xref-port] warning: {message}");
}

/// The kind of an id that pandoc-crossref would take: `Fig:a` is `fig:a` at
/// the start of a sentence, there as here.
fn crossref_id(id: &str) -> Option<&'static str> {
    let id = uncapitalised(id).unwrap_or_else(|| id.into());
    let (_, kind) = PREFIXES.iter().find(|(p, _)| has_prefix(&id, p))?;
    Some(kind)
}

fn has_prefix(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix).is_some_and(|r| r.starts_with(':'))
}

/// The document, its syntax changed; run it once.
pub fn port(doc: &mut Pandoc) -> Result<(), FilterError> {
    let conversion = Conversion::default();
    let (names, plurals) = port_meta(&mut doc.meta);
    let mut found = Found::default();
    panir::apply_with(&mut doc.blocks, &mut found, &conversion)?;
    let mut port = Port {
        names,
        plurals,
        others: found.0,
        ours: false,
        listed: BTreeSet::new(),
    };
    panir::apply_with(doc, &mut port, &conversion)?;
    if port.ours && doc.meta.contains_key("amsthm") && !doc.meta.contains_key("xref") {
        // (an amsthm: map alone asks for theorems alone)
        doc.meta.insert("xref".into(), MetaValue::MetaBool(true));
    }
    Ok(())
}

/// pandoc-crossref's options to the `xref:` map; and the names that
/// references are to have, where not the usual ones, one and several.
fn port_meta(meta: &mut Meta) -> (Names, Names) {
    let mut kinds: BTreeMap<&'static str, Meta> = BTreeMap::new();
    let (mut names, mut plurals) = (Names::new(), Names::new());
    for (options, setting) in [(&TITLES[..], "name"), (&REFERENCES[..], "reference")] {
        for (key, kind) in options {
            let Some(value) = meta.remove(*key) else {
                continue;
            };
            // (one name, or the singular and the plural)
            let name = |v| short(stringify(v), LONGEST, key);
            let Some(singular) = items(&value).first().and_then(name) else {
                continue;
            };
            if setting == "reference" {
                names.insert(*kind, singular.clone());
                if let Some(plural) = items(&value).get(1).and_then(name) {
                    plurals.insert(*kind, plural);
                }
            }
            kinds
                .entry(kind)
                .or_default()
                .insert(setting.into(), singular.into());
        }
    }
    let chapters = meta.remove("chapters").map(|v| stringify(&v));
    for key in DROPPED {
        meta.remove(key);
    }
    for key in GONE {
        if meta.remove(key).is_some() {
            warn(format!("{key} has nothing in its place, and is dropped"));
        }
    }
    let mut map = Meta::default();
    if chapters.as_deref() == Some("true") {
        let writer = crate::writer::Writer::default();
        map.insert("within".into(), writer.top_level_division(meta).into());
    }
    for (kind, settings) in kinds {
        map.insert(kind.into(), MetaValue::MetaMap(settings));
    }
    if !map.is_empty() {
        meta.insert("xref".into(), MetaValue::MetaMap(MetaFields(map.0)));
    }
    (names, plurals)
}

/// The ids that look like pandoc-crossref's and are not: an equation's or a
/// section's, on a div (a theorem's).
#[derive(Default)]
struct Found(BTreeSet<String>);

impl Filter for Found {
    fn block(&mut self, x: &mut Block, _: &mut Ctx) -> Option<Vec<Block>> {
        if let Block::Div(d) = x
            && ["eq", "sec"]
                .iter()
                .any(|p| has_prefix(&d.attr.identifier, p))
        {
            self.0.insert(d.attr.identifier.to_string());
        }
        None
    }
}

/// By kind.
type Names = HashMap<&'static str, String>;

struct Port {
    names: Names,
    /// The names for several, that the document has.
    plurals: Names,
    others: BTreeSet<String>,
    /// Whether the document has anything for the filter but theorems.
    ours: bool,
    listed: BTreeSet<String>,
}

impl Filter for Port {
    fn order(&self) -> Order {
        Order::Topdown
    }

    fn block(&mut self, x: &mut Block, _: &mut Ctx) -> Option<Vec<Block>> {
        match x {
            Block::Div(d) if has_prefix(&d.attr.identifier, "fig") => {
                self.ours = true;
                if !d.attr.has_class("figure") {
                    d.attr.classes.insert(0, "figure".into());
                }
                None
            }
            Block::Div(d) if has_prefix(&d.attr.identifier, "lst") => {
                self.ours = true;
                if !d.attr.has_class("listing") {
                    d.attr.classes.insert(0, "listing".into());
                }
                None
            }
            Block::Div(d) if has_prefix(&d.attr.identifier, "tbl") => {
                self.ours = true;
                // the id is the table's
                let mut tables = d.content.iter_mut().filter_map(|b| match b {
                    Block::Table(t) => Some(t),
                    _ => None,
                });
                match (tables.next(), tables.next()) {
                    (Some(t), None) if t.attr.identifier.is_empty() => {
                        t.attr.identifier = std::mem::replace(&mut d.attr.identifier, Text::new());
                    }
                    _ => warn(format!(
                        "{}: not one table, so left as it is",
                        d.attr.identifier
                    )),
                }
                (d.attr == Default::default()).then(|| std::mem::take(&mut d.content))
            }
            Block::CodeBlock(c) if has_prefix(&c.attr.identifier, "lst") => {
                self.ours = true;
                let Some(caption) = c.attr.remove("caption") else {
                    warn(format!(
                        "{}: a listing with no caption gets no number",
                        c.attr.identifier
                    ));
                    return None;
                };
                let mut div = Div::default();
                div.attr.identifier = std::mem::replace(&mut c.attr.identifier, Text::new());
                div.attr.classes = vec!["listing".into()];
                let code = std::mem::replace(x, Block::HorizontalRule);
                div.content = vec![code, Block::Para(panir::inlines(&caption))];
                Some(vec![div.into()])
            }
            Block::Table(t) => {
                // (a caption's attributes, in a reader that has not read them)
                let last = t.caption.content.last_mut().and_then(Block::inlines_mut)?;
                if let Some(Inline::Str(s)) = last.last()
                    && let Some(id) = s.strip_prefix("{#").and_then(|s| s.strip_suffix('}'))
                    && has_prefix(id, "tbl")
                {
                    t.attr.identifier = id.into();
                    last.pop();
                    if matches!(last.last(), Some(Inline::Space | Inline::SoftBreak)) {
                        last.pop();
                    }
                }
                self.ours |= has_prefix(&t.attr.identifier, "tbl");
                None
            }
            Block::Figure(f) => {
                self.ours |= has_prefix(&f.attr.identifier, "fig");
                None
            }
            Block::RawBlock(r) if r.text.trim() == "\\listoflistings" => {
                warn(
                    "\\listoflistings: LaTeX has the list if you write \\listoflistings after the header's definitions; other output has none",
                );
                None
            }
            _ => None,
        }
    }

    fn inlines(&mut self, xs: &mut Vec<Inline>, _: &mut Ctx) -> Option<()> {
        self.equations(xs);
        if xs.iter().any(|x| matches!(x, Inline::Cite(_))) {
            let mut out = vec![];
            let mut rest = std::mem::take(xs).into_iter().peekable();
            while let Some(x) = rest.next() {
                match x {
                    Inline::Cite(cite) => match self.cite(&cite) {
                        Some(mut new) => {
                            let runs_on = matches!(out.last(), Some(Inline::Str(s)) if s.ends_with(char::is_alphanumeric))
                                || matches!(rest.peek(), Some(Inline::Str(s)) if goes_on(s));
                            if runs_on {
                                new = self.bracketed(new);
                            }
                            self.list(&cite, &new);
                            out.extend(new);
                        }
                        None => out.push(Inline::Cite(cite)),
                    },
                    other => out.push(other),
                }
            }
            *xs = out;
        }
        Some(())
    }
}

impl Port {
    /// `$$...$$ {#eq:a}`, whose braces are text to pandoc, to a span; and a
    /// span's `tag` attribute to a `\tag`.
    fn equations(&mut self, xs: &mut Vec<Inline>) {
        let is_display =
            |x: &Inline| matches!(x, Inline::Math(m) if m.math_type == MathType::DisplayMath);
        let mut i = 0;
        while i < xs.len() {
            if let Inline::Span(span) = &mut xs[i]
                && has_prefix(&span.attr.identifier, "eq")
                && let [Inline::Math(m)] = span.content.as_mut_slice()
            {
                self.ours = true;
                if let Some(tag) = span.attr.remove("tag") {
                    m.text.push_str(&format!(" \\tag{{{tag}}}"));
                }
            }
            if is_display(&xs[i]) {
                let mut j = i + 1;
                if matches!(xs.get(j), Some(Inline::Space | Inline::SoftBreak)) {
                    j += 1;
                }
                if let Some(Inline::Str(s)) = xs.get(j)
                    && let Some((id, after)) = s.strip_prefix("{#").and_then(|s| s.split_once('}'))
                    && has_prefix(id, "eq")
                {
                    self.ours = true;
                    let (id, after) = (id.to_string(), after.to_string());
                    let math = xs[i].clone();
                    let mut span = Span {
                        content: vec![math],
                        ..Default::default()
                    };
                    span.attr.identifier = id.into();
                    let mut new: Vec<Inline> = vec![span.into()];
                    if !after.is_empty() {
                        new.push(after.into());
                    }
                    xs.splice(i..=j, new);
                } else if matches!(xs.get(j), Some(Inline::Str(s)) if s.starts_with("{#eq:")) {
                    warn(format!(
                        "an equation's attributes are more than an id, and are left as text: {}",
                        stringify(&xs[j])
                    ));
                }
            }
            i += 1;
        }
    }

    /// The name of a kind in a reference to an id, for where it is written
    /// out: the document's own, if it has one.
    fn name(&self, kind: &str, id: &str) -> String {
        match self.names.get(kind) {
            Some(name) if uncapitalised(id).is_none() => name.clone(),
            Some(name) => capitalised(name),
            None => capitalised(kind),
        }
    }

    /// `Figure [-@fig:a]` for `@fig:a`, which would run into the text next
    /// to it.
    fn bracketed(&self, xs: Vec<Inline>) -> Vec<Inline> {
        let mut out = vec![];
        for mut x in xs {
            if let Inline::Cite(cite) = &mut x
                && let [c] = cite.citations.as_mut_slice()
                && c.mode == CitationMode::AuthorInText
                && let Some(kind) = crossref_id(&c.id)
            {
                c.mode = CitationMode::SuppressAuthor;
                cite.content = vec![format!("[-@{}]", c.id).as_str().into()];
                out.extend(panir::inlines(&self.name(kind, &c.id)));
                out.push("\u{a0}".into());
            }
            out.push(x);
        }
        out
    }

    fn cite(&mut self, cite: &Cite) -> Option<Vec<Inline>> {
        let parts: Vec<_> = cite
            .citations
            .iter()
            .map(|c| {
                let id = uncapitalised(&c.id).unwrap_or_else(|| c.id.to_string());
                crossref_id(&id).filter(|_| !self.others.contains(&id))
            })
            .collect();
        if parts.iter().all(Option::is_none) {
            return None;
        }
        let parts: Option<Vec<_>> = parts.into_iter().collect();
        let Some(parts) = parts else {
            warn(format!(
                "{} mixes references and other keys, and is left as it is",
                stringify(&cite.content)
            ));
            return None;
        };
        self.ours = true;
        let one = |id: &str, mode: CitationMode| -> Inline {
            let at = match mode {
                CitationMode::AuthorInText => format!("@{id}"),
                CitationMode::NormalCitation => format!("[@{id}]"),
                CitationMode::SuppressAuthor => format!("[-@{id}]"),
            };
            Cite {
                citations: vec![citation(id, mode, &cite.citations[0])],
                content: vec![at.as_str().into()],
            }
            .into()
        };
        if let [c] = cite.citations.as_slice() {
            let id = &c.id;
            let mut out: Vec<Inline> = vec![];
            if c.mode == CitationMode::SuppressAuthor {
                out.extend(led_by(&c.prefix));
                out.push(one(id, CitationMode::SuppressAuthor));
            } else if !c.prefix.is_empty() {
                // (its prefix is there instead of the name)
                out.extend(led_by(&c.prefix));
                out.push(one(id, CitationMode::SuppressAuthor));
            } else {
                out.push(one(id, CitationMode::AuthorInText));
            }
            if !c.suffix.is_empty() {
                if c.mode == CitationMode::AuthorInText {
                    out.push(Inline::Space);
                }
                out.extend(c.suffix.iter().cloned());
            }
            return Some(out);
        }
        // several: of one kind, its name once
        let kind = parts[0];
        let plain = cite
            .citations
            .iter()
            .all(|c| c.prefix.is_empty() && c.suffix.is_empty());
        if plain && parts.iter().all(|k| *k == kind) {
            let numbers = Cite {
                citations: cite
                    .citations
                    .iter()
                    .map(|c| citation(&c.id, CitationMode::SuppressAuthor, &cite.citations[0]))
                    .collect(),
                content: vec![
                    format!(
                        "[{}]",
                        cite.citations
                            .iter()
                            .map(|c| format!("-@{}", c.id))
                            .collect::<Vec<_>>()
                            .join("; ")
                    )
                    .as_str()
                    .into(),
                ],
            };
            if cite.citations[0].mode == CitationMode::SuppressAuthor {
                return Some(vec![numbers.into()]);
            }
            let id = &cite.citations[0].id;
            let names = match self.plurals.get(kind) {
                Some(plural) if uncapitalised(id).is_none() => plural.clone(),
                Some(plural) => capitalised(plural),
                None => format!("{}s", self.name(kind, id)),
            };
            let mut out = panir::inlines(&names);
            out.extend([Inline::Space, numbers.into()]);
            return Some(out);
        }
        // of several kinds: each on its own
        let mut out = vec![];
        for c in &cite.citations {
            if !out.is_empty() {
                out.extend([",".into(), Inline::Space]);
            }
            let named = c.prefix.is_empty() && c.mode != CitationMode::SuppressAuthor;
            out.extend(led_by(&c.prefix));
            out.push(one(
                &c.id,
                if named {
                    CitationMode::AuthorInText
                } else {
                    CitationMode::SuppressAuthor
                },
            ));
            out.extend(c.suffix.iter().cloned());
        }
        Some(out)
    }

    /// Lists each way a reference is rewritten, once.
    fn list(&mut self, old: &Cite, new: &[Inline]) {
        let (old, new) = (stringify(&old.content), stringify(new));
        if old != new && self.listed.insert(old.clone()) {
            eprintln!("[pandoc-xref-port] ported {old}: {new}");
        }
    }
}

/// Whether text right after `@fig:a` would be read as more of the id.
fn goes_on(text: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if c.is_alphanumeric() || c == '_' => true,
        Some(c) if ":.#$%&-+?<>~/".contains(c) => chars.next().is_some_and(char::is_alphanumeric),
        _ => false,
    }
}

fn led_by(prefix: &[Inline]) -> Vec<Inline> {
    let mut out = prefix.to_vec();
    if !out.is_empty() {
        out.push(Inline::Space);
    }
    out
}

fn citation(id: &str, mode: CitationMode, like: &Citation) -> Citation {
    Citation {
        id: id.into(),
        prefix: vec![],
        suffix: vec![],
        mode,
        ..like.clone()
    }
}
