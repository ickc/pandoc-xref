//! References: a citation of a numbered thing's id, each part of it meaning
//! what it means for a paper.

use std::collections::{BTreeSet, HashMap};

use panir::{
    Attr, Block, Citation, CitationMode, Cite, Ctx, Filter, Inline, Link, Order, Pandoc, Target,
    stringify,
};

use crate::kinds::capitalised;
use crate::theorems::PORTING_GUIDE;
use crate::{LONGEST, is_short, warn};

/// How long an id in math may be, with its command, in bytes.
const LONGEST_ID: usize = 1000;

/// How much the references to titles may copy, in all (`size`): so much for
/// each, and a good deal more. So what a document takes is in proportion to
/// its text, however long a title is and however often it is referred to, or
/// has others in it.
const TITLE_FOR_EACH: usize = 500;
const TITLES_ANYWAY: usize = 10_000_000;

/// How much there is of a title, as its JSON in bytes.
fn size(title: &[Inline]) -> usize {
    panir::to_string(&Pandoc::new(vec![Block::Plain(title.to_vec())])).len()
}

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
    part_of: HashMap<String, String>,
    /// By id, what a heading says, a caption, or the note of a theorem.
    titles: HashMap<String, Vec<Inline>>,
    /// The headings with no number, which a citation calls by their titles.
    by_title: BTreeSet<String>,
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

    /// (of an id that is there twice, the first, as for its number)
    pub fn insert_title(&mut self, id: &str, title: &[Inline]) {
        if !id.is_empty() && !title.is_empty() && !self.titles.contains_key(id) {
            self.titles.insert(id.into(), title.to_vec());
        }
    }

    /// (of a thing whose id is not one to repeat at each reference, nothing:
    /// then they link to the part's own)
    pub fn insert_part(&mut self, id: &str, of: &str) {
        if is_short(of, LONGEST) {
            self.part_of.insert(id.into(), of.into());
        }
    }

    pub fn insert_unnumbered_heading(&mut self, id: &str, name: &str) {
        self.insert_unnumbered(id, name);
        self.by_title.insert(id.into());
    }

    fn has(&self, id: &str) -> bool {
        self.entries.contains_key(id) || self.unnumbered.contains_key(id)
    }

    /// Whether a citation of it gives its title.
    fn goes_by_title(&self, id: &str) -> bool {
        !self.entries.contains_key(id) && self.by_title.contains(id) && self.titles.contains_key(id)
    }
}

/// An id with its first letter in lower case, if it is not.
pub(crate) fn uncapitalised(id: &str) -> Option<String> {
    let first = id.chars().next().filter(|c| c.is_uppercase())?;
    Some(first.to_lowercase().collect::<String>() + &id[first.len_utf8()..])
}

/// Leaves of a title, its references replaced, what can be in a link in
/// another place: no notes, no links, no ids. A reference still there is one
/// too deep (`Refs::title`), and becomes its text.
struct Bare<'a>(&'a Index);

impl Filter for Bare<'_> {
    fn inline(&mut self, x: &mut Inline, _: &mut Ctx) -> Option<Vec<Inline>> {
        match x {
            Inline::Note(_) => return Some(vec![]),
            Inline::Link(link) => return Some(std::mem::take(&mut link.content)),
            Inline::Cite(cite) if cite.citations.iter().any(|c| self.0.has(&c.id)) => {
                return Some(std::mem::take(&mut cite.content));
            }
            Inline::Span(e) => e.attr.identifier = Default::default(),
            Inline::Code(e) => e.attr.identifier = Default::default(),
            Inline::Image(e) => e.attr.identifier = Default::default(),
            _ => {}
        }
        None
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
    /// Beamer, where `\nameref` finds no titles.
    pub beamer: bool,
    /// Whether figures and the like are ours, not only theorems.
    pub all_kinds: bool,
    /// How many titles we are in, each in the one before.
    within: usize,
    /// How much of titles may still be copied.
    spare: usize,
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
            beamer: false,
            all_kinds,
            within: 0,
            spare: TITLES_ANYWAY,
            warned: BTreeSet::new(),
            prefixes,
        }
    }

    /// The id that a citation means, and whether its name is to have a
    /// capital: `@Fig:a`, at the start of a sentence, is `fig:a` where
    /// nothing has the id `Fig:a`.
    fn meant(&self, id: &str) -> (String, bool) {
        match uncapitalised(id) {
            Some(lower) if self.all_kinds && !self.index.has(id) && self.index.has(&lower) => {
                (lower, true)
            }
            _ => (id.into(), false),
        }
    }

    /// Whether a citation of it is a reference.
    fn known(&self, id: &str) -> bool {
        let (id, _) = self.meant(id);
        self.index.entries.contains_key(&id)
            || self.index.goes_by_title(&id)
            || (self.latex && self.index.unnumbered.contains_key(&id))
    }

    /// The title, a link to the thing; in LaTeX `\nameref`. None if it has
    /// none.
    fn title(&mut self, id: &str, ctx: &mut Ctx) -> Option<Vec<Inline>> {
        let title = self.index.titles.get(id)?;
        if self.latex && !self.beamer {
            return Some(vec![Inline::raw("latex", format!("\\nameref{{{id}}}"))]);
        }
        // (a title in a title, and no deeper: each could have the one before
        // it twice, or itself)
        if self.within == 2 || self.spare == 0 {
            return None;
        }
        // (not for one in a title, which is written again with each)
        let own = if self.within == 0 { TITLE_FOR_EACH } else { 0 };
        self.spare = (self.spare + own).saturating_sub(size(title));
        if self.spare == 0 {
            warn(format!(
                "the references to titles, such as {id}'s, copy too much; this one and those after it are left as they are"
            ));
            return None;
        }
        let mut title = title.clone();
        self.within += 1;
        let done = ctx.apply(&mut title, self);
        self.within -= 1;
        done?;
        ctx.apply(&mut title, &mut Bare(&self.index))?;
        // (as \nameref does)
        if let Some(Inline::Str(last)) = title.last_mut()
            && let Some(rest) = last.strip_suffix('.')
        {
            *last = rest.into();
        }
        let link = Link {
            attr: Attr::default(),
            content: title,
            target: Target::new(&format!("#{id}"), ""),
        };
        Some(vec![link.into()])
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
    /// Or its title, if it is a heading without a number.
    fn one(&mut self, c: &Citation, ctx: &mut Ctx) -> Option<Vec<Inline>> {
        let (id, capital) = self.meant(&c.id);
        if self.index.goes_by_title(&id) {
            return self.title(&id, ctx);
        }
        let (name, parentheses) = match self.index.entries.get(&id) {
            Some(e) => (e.name.as_str(), e.parentheses),
            None => (self.index.unnumbered[&id].as_str(), false),
        };
        let number = self.number(&id, parentheses);
        if c.mode == CitationMode::SuppressAuthor || name.is_empty() {
            return Some(number);
        }
        let mut out = match capital {
            true => panir::inlines(&capitalised(name)),
            false => panir::inlines(name),
        };
        out.push("\u{a0}".into());
        out.extend(number);
        Some(out)
    }

    /// A citation of numbered things only: `@a` in the sentence, `[@a; @b]`
    /// in parentheses, without them if every name is left out.
    pub fn cite(&mut self, cite: &Cite, ctx: &mut Ctx) -> Option<Vec<Inline>> {
        if cite.citations.is_empty() || !cite.citations.iter().all(|c| self.known(&c.id)) {
            return None;
        }
        // A bare `-@a [p. 3]` has the mode of `[-@a, p. 3]`; only what was
        // typed, which pandoc keeps without the hyphen, says that it is in the
        // sentence.
        let bare = match cite.citations[0].mode {
            CitationMode::AuthorInText => true,
            CitationMode::SuppressAuthor => {
                let typed = panir::stringify(&cite.content);
                typed.starts_with('@') || typed.starts_with("-@")
            }
            CitationMode::NormalCitation => false,
        };
        let mut out: Vec<Inline> = vec![];
        let mut rest: Vec<Vec<Inline>> = vec![];
        for (i, c) in cite.citations.iter().enumerate() {
            if i == 0 && bare {
                // in the sentence; what follows in brackets is in parentheses
                out = self.one(c, ctx)?;
                if !c.suffix.is_empty() {
                    rest.push(c.suffix.clone());
                }
                continue;
            }
            let mut part = c.prefix.clone();
            if !part.is_empty() {
                part.push(Inline::Space);
            }
            part.extend(self.one(c, ctx)?);
            part.extend(c.suffix.iter().cloned());
            rest.push(part);
        }
        if rest.is_empty() {
            return Some(out);
        }
        if bare {
            out.push(Inline::Space);
        }
        let parens = bare
            || cite
                .citations
                .iter()
                .any(|c| c.mode != CitationMode::SuppressAuthor);
        if parens {
            out.push("(".into());
        }
        for (i, part) in rest.into_iter().enumerate() {
            if i > 0 {
                out.extend([if parens { ";" } else { "," }.into(), Inline::Space]);
            }
            out.extend(part);
        }
        if parens {
            out.push(")".into());
        }
        Some(out)
    }

    /// TeX math with its `\ref` and `\eqref` to numbered things made their
    /// numbers: the labels are not in the output, so nothing else would find
    /// them. None if there is none.
    fn math(&self, tex: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = tex;
        let mut found = false;
        while let Some(at) = rest.find('\\') {
            let (before, from) = rest.split_at(at);
            out.push_str(before);
            // (no further than an id may be: there may be a backslash for each
            // character, and no brace)
            let end = from.bytes().take(LONGEST_ID).position(|b| b == b'}');
            let end = end.map_or(0, |e| e + 1);
            let entry = match raw_ref(&from[..end]) {
                Some((kind @ ("ref" | "eqref"), id)) => {
                    self.index.entries.get(id).map(|e| (kind == "eqref", e))
                }
                _ => None,
            };
            let Some((parentheses, entry)) = entry else {
                // (the command's name, or a character that is escaped)
                let next = from[1..].chars().next().map_or(1, |c| 1 + c.len_utf8());
                out.push_str(&from[..next]);
                rest = &from[next..];
                continue;
            };
            found = true;
            let number = stringify(&entry.number);
            out.push_str(&match parentheses {
                true => format!("\\text{{({number})}}"),
                false => format!("\\text{{{number}}}"),
            });
            rest = &from[end..];
        }
        out.push_str(rest);
        found.then_some(out)
    }

    fn warn_once(&mut self, id: &str, message: String) {
        if self.warned.insert(id.into()) {
            warn(message);
        }
    }

    /// What will not resolve: something with no number or no title, v3's `@A`
    /// for `@a`, an id that is nowhere but reads like one of ours, a mixed citation.
    fn check(&mut self, x: &Inline) {
        let mut nameref = false;
        let ids: Vec<String> = match x {
            Inline::Cite(cite) => cite.citations.iter().map(|c| self.meant(&c.id).0).collect(),
            Inline::RawInline(r) if r.format.as_str() == "tex" => match raw_ref(&r.text) {
                Some((command @ ("ref" | "eqref" | "nameref"), id)) => {
                    nameref = command == "nameref";
                    vec![id.into()]
                }
                _ => return,
            },
            _ => return,
        };
        let is_cite = matches!(x, Inline::Cite(_));
        let (mut ours, mut others) = (false, false);
        for id in &ids {
            if nameref && self.index.has(id) && !self.index.titles.contains_key(id) {
                self.warn_once(
                    id,
                    format!("a \\nameref to {id}, which has no title that the filter knows; other output than LaTeX leaves it out"),
                );
                continue;
            }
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
                if nameref || (is_cite && self.index.goes_by_title(id)) {
                    continue;
                }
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
            // (in a document of theorems alone, which is as pandoc-amsthm has it)
            if let Some(lower) = uncapitalised(id)
                && self.index.has(&lower)
            {
                self.warn_once(
                    id,
                    format!("@{id} is not an id of this document; @{lower} gives the name and the number (see {PORTING_GUIDE})"),
                );
            } else if self.all_kinds
                && uncapitalised(id)
                    .as_deref()
                    .unwrap_or(id)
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
        if let Inline::Math(math) = x {
            if !self.latex
                && let Some(tex) = self.math(&math.text)
            {
                math.text = tex.into();
            }
            return None;
        }
        if !matches!(x, Inline::Cite(_) | Inline::RawInline(_)) {
            return None;
        }
        self.check(x);
        match x {
            Inline::Cite(cite) => self.cite(cite, ctx),
            Inline::RawInline(r) if r.format.as_str() == "tex" => match raw_ref(&r.text)? {
                (kind @ ("ref" | "eqref"), id)
                    if !self.latex && self.index.entries.contains_key(id) =>
                {
                    Some(self.number(id, kind == "eqref"))
                }
                ("nameref", id) => self.title(id, ctx),
                _ => None,
            },
            _ => None,
        }
    }
}
