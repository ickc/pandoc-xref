//! References: a citation of a numbered thing's id, each part of it meaning
//! what it means for a paper.

use std::collections::{BTreeSet, HashMap};

use panir::{
    Attr, Citation, CitationMode, Cite, Ctx, Filter, Inline, Link, Order, Target, stringify,
};

use crate::theorems::PORTING_GUIDE;
use crate::warn;

/// A numbered thing, as a reference prints it.
pub(crate) struct Entry {
    /// What a reference calls it: `Figure`.
    pub name: String,
    /// Its number (in LaTeX, which knows it, nothing).
    pub number: Vec<Inline>,
    /// Whether the number is in parentheses, as an equation's is.
    pub parentheses: bool,
}

/// Every numbered thing, by its id; and the things with an id and no number.
#[derive(Default)]
pub(crate) struct Index {
    pub entries: HashMap<String, Entry>,
    /// By id, their names.
    pub unnumbered: HashMap<String, String>,
    /// By id, the id of what it is part of, where only that is in the output.
    pub part_of: HashMap<String, String>,
    /// The ids of more than one thing.
    repeated: BTreeSet<String>,
}

impl Index {
    pub fn insert(&mut self, id: &str, entry: Entry) {
        if id.is_empty() {
            return;
        }
        if self.entries.contains_key(id) {
            self.repeated.insert(id.into());
            return;
        }
        self.entries.insert(id.into(), entry);
    }

    pub fn insert_unnumbered(&mut self, id: &str, name: &str) {
        if !id.is_empty() {
            self.unnumbered.insert(id.into(), name.into());
        }
    }
}

/// `\ref{id}`: the command and its argument (any command, its argument up to
/// the last brace).
pub(crate) fn raw_ref(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix('\\')?;
    let name_end = rest.find(|c: char| !c.is_ascii_alphabetic())?;
    let (name, arg) = rest.split_at(name_end);
    let id = arg.strip_prefix('{')?.strip_suffix('}')?;
    (!name.is_empty()).then_some((name, id))
}

/// Replaces the references of a document.
pub(crate) struct Refs {
    pub index: Index,
    pub latex: bool,
    /// Whether figures and the like are ours, not only theorems.
    pub all_kinds: bool,
    /// For a page that counts: places, and any id may be there.
    pub page: bool,
    /// The ids warned about.
    warned: BTreeSet<String>,
    /// What comes before the colon of the known ids (`fig`).
    prefixes: BTreeSet<String>,
}

impl Refs {
    pub fn new(index: Index, latex: bool, all_kinds: bool) -> Self {
        let mut prefixes: BTreeSet<String> = BTreeSet::new();
        if all_kinds {
            prefixes.extend(["fig", "tbl", "eq", "sec", "lst"].map(String::from));
            prefixes.extend(
                index
                    .entries
                    .keys()
                    .chain(index.unnumbered.keys())
                    .filter_map(|id| id.split_once(':'))
                    .map(|(prefix, _)| prefix.to_string()),
            );
        }
        Refs {
            index,
            latex,
            all_kinds,
            page: false,
            warned: BTreeSet::new(),
            prefixes,
        }
    }

    fn known(&self, id: &str) -> bool {
        self.page
            || self.index.entries.contains_key(id)
            || (self.latex && self.index.unnumbered.contains_key(id))
    }

    /// The number, a link to the thing; in LaTeX `\ref`, or `\eqref`.
    fn number(&self, id: &str, parentheses: bool) -> Vec<Inline> {
        let target = self.index.part_of.get(id).map_or(id, String::as_str);
        if self.latex {
            let command = if parentheses { "eqref" } else { "ref" };
            return vec![Inline::raw("latex", format!("\\{command}{{{target}}}"))];
        }
        let link = Link {
            attr: Attr::default(),
            content: self.index.entries[id].number.clone(),
            target: Target::new(&format!("#{target}"), ""),
        };
        if parentheses {
            vec!["(".into(), link.into(), ")".into()]
        } else {
            vec![link.into()]
        }
    }

    /// One thing: its number, after its name unless the citation has a `-`.
    fn one(&self, c: &Citation) -> Vec<Inline> {
        if self.page {
            let bare = c.mode == CitationMode::SuppressAuthor;
            return vec![crate::page::place(&c.id, bare.then_some("number"))];
        }
        let (name, parentheses) = match self.index.entries.get(c.id.as_str()) {
            Some(e) => (e.name.as_str(), e.parentheses),
            None => (self.index.unnumbered[c.id.as_str()].as_str(), false),
        };
        let number = self.number(&c.id, parentheses);
        if c.mode == CitationMode::SuppressAuthor || name.is_empty() {
            return number;
        }
        let mut out = panir::inlines(name);
        out.push("\u{a0}".into());
        out.extend(number);
        out
    }

    /// A citation of numbered things only: `@a` in the sentence, `[@a; @b]`
    /// in parentheses, without them if every name is left out.
    pub fn cite(&self, cite: &Cite) -> Option<Vec<Inline>> {
        if cite.citations.is_empty() || !cite.citations.iter().all(|c| self.known(&c.id)) {
            return None;
        }
        let mut out: Vec<Inline> = vec![];
        let mut rest: Vec<Vec<Inline>> = vec![];
        for (i, c) in cite.citations.iter().enumerate() {
            if i == 0 && c.mode == CitationMode::AuthorInText {
                // in the sentence; what follows in brackets is in parentheses
                out = self.one(c);
                if !c.suffix.is_empty() {
                    rest.push(c.suffix.clone());
                }
                continue;
            }
            let mut part = c.prefix.clone();
            if !part.is_empty() {
                part.push(Inline::Space);
            }
            part.extend(self.one(c));
            part.extend(c.suffix.iter().cloned());
            rest.push(part);
        }
        if rest.is_empty() {
            return Some(out);
        }
        if !out.is_empty() {
            out.push(Inline::Space);
        }
        let named = cite
            .citations
            .iter()
            .any(|c| c.mode != CitationMode::SuppressAuthor);
        if named {
            out.push("(".into());
        }
        for (i, part) in rest.into_iter().enumerate() {
            if i > 0 {
                out.extend([if named { ";" } else { "," }.into(), Inline::Space]);
            }
            out.extend(part);
        }
        if named {
            out.push(")".into());
        }
        Some(out)
    }

    fn warn_once(&mut self, id: &str, message: String) {
        if self.warned.insert(id.into()) {
            warn(message);
        }
    }

    /// What will not resolve: something with no number, v3's `@A` for `@a`,
    /// an id that is nowhere but reads like one of ours, a mixed citation.
    fn check(&mut self, x: &Inline) {
        let ids: Vec<String> = match x {
            Inline::Cite(cite) => cite.citations.iter().map(|c| c.id.to_string()).collect(),
            Inline::RawInline(r) if r.format.as_str() == "tex" => match raw_ref(&r.text) {
                Some(("ref" | "eqref", id)) => vec![id.into()],
                _ => return,
            },
            _ => return,
        };
        let is_cite = matches!(x, Inline::Cite(_));
        let (mut ours, mut others) = (false, false);
        for id in &ids {
            if self.index.entries.contains_key(id) {
                ours = true;
                if self.index.repeated.contains(id) {
                    self.warn_once(
                        id,
                        format!("{id} is the id of more than one thing; a reference to it gives the first, in LaTeX the last"),
                    );
                }
                continue;
            }
            if self.index.unnumbered.contains_key(id) {
                ours = true;
                self.warn_once(
                    id,
                    format!("a reference to {id}, which has no number; LaTeX prints the last number before it, other output leaves it unresolved"),
                );
                continue;
            }
            others = true;
            if !is_cite {
                continue;
            }
            let lower = {
                let mut chars = id.chars();
                chars
                    .next()
                    .map(|c| c.to_ascii_lowercase().to_string() + chars.as_str())
                    .unwrap_or_default()
            };
            if lower != *id
                && (self.index.entries.contains_key(&lower)
                    || self.index.unnumbered.contains_key(&lower))
            {
                self.warn_once(
                    id,
                    format!("@{id} is not an id of this document; @{lower} gives the name and the number (see {PORTING_GUIDE})"),
                );
            } else if self.all_kinds
                && id
                    .split_once(':')
                    .is_some_and(|(prefix, _)| self.prefixes.contains(prefix))
            {
                self.warn_once(
                    id,
                    format!("@{id}: nothing numbered in this document has this id"),
                );
            }
        }
        if is_cite && ours && others {
            warn(format!(
                "a citation mixes ids of this document with other keys, and is left to citeproc: {}",
                stringify(x)
            ));
        }
    }
}

impl Filter for Refs {
    fn order(&self) -> Order {
        Order::Topdown
    }

    fn inline(&mut self, x: &mut Inline, ctx: &mut Ctx) -> Option<Vec<Inline>> {
        if let Inline::Image(image) = x
            && self.latex
        {
            // its description is an attribute there, which takes text and no
            // commands: the numbers as the other formats have them
            ctx.skip_children();
            self.latex = false;
            let done = ctx.apply(&mut image.content, self);
            self.latex = true;
            return done.and(None);
        }
        if !matches!(x, Inline::Cite(_) | Inline::RawInline(_)) {
            return None;
        }
        self.check(x);
        match x {
            Inline::Cite(cite) => self.cite(cite),
            Inline::RawInline(r) if !self.latex && r.format.as_str() == "tex" => {
                match raw_ref(&r.text) {
                    Some((kind @ ("ref" | "eqref"), id)) if self.known(id) => {
                        Some(self.number(id, kind == "eqref"))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}
