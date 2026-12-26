//! For a page that counts for itself: a live preview, where a figure added
//! at the top would otherwise change every block after it.
//!
//! Each block is written as in HTML, but where a number goes there is an
//! empty place, and attributes say what the block numbers and cites. So a
//! block's HTML depends on the block and the metadata, never on the other
//! blocks; the page walks these in the order of the document, counts, and
//! fills the places.
//!
//! What the page finds:
//!
//! - **A numbered thing**: an element with `data-xref`, what it counts with
//!   (`figure`, `section 1`, `theorem Lemma`); `data-xref-name`, what a
//!   reference calls it; and its `id`. Its number goes into the
//!   `span.xref-n` that has it for its closest `[data-xref]`.
//! - **What it is numbered within**: `data-xref-in`, heading levels whose
//!   numbers come before its own (`1 2`), which starts again after a heading
//!   of one of them. `R1` is a Roman numeral, empty for 0; a `?` at the end:
//!   none of them while the last is 0.
//! - **A heading** that is counted has `section` and its level
//!   (`data-xref="section 2"`), on it or on the section it begins. For theorems
//!   (`data-xref` starts with `theorem`), a heading with
//!   `data-xref-theorems="skip"` is not, and one with `"part"` does not
//!   start the levels below it again.
//! - **A subfigure**: `data-xref-sub`, its letter, which goes after the
//!   number of the closest figure around it.
//! - **An equation** (`data-xref="equation"`) is in LaTeX for MathJax to
//!   number, with `tags: "ams"`; `data-xref-label` is the label it has
//!   there, if not the `id`.
//! - **A reference**: a `span.xref-cite` with the text as it was
//!   (`span.xref-as`), for when an id in it is not there, and as it is to be
//!   (`span.xref-is`). In that, each `span.xref-to` holds an empty link; its
//!   `data-xref-to` is the id. The name goes before the link, the number into
//!   it, an equation's in parentheses. With `data-xref-bare` there is no
//!   name: `number`; or as `\ref` (`ref`: no parentheses) and `\eqref`
//!   (`eqref`: parentheses) have it; or `nameref`, the title.
//! - **An id with a capital** (`@Fig:a`) has `data-xref-or`, the id it is if
//!   nothing has the first; the name then has a capital too. The page says on
//!   the place that it is so, in `data-xref-is`.
//! - **A title** is a `span.xref-title`, of the closest `[data-xref]` or
//!   `[data-xref-title]` around it: what has a title and no number. Of a
//!   heading that is `cited`, and any reference to it gives the title.

use panir::{Attr, Block, Conversion, Ctx, Filter, Inline, Link, Meta, MetaValue, Order, Span};

use crate::kinds::Kinds;
use crate::number::{Numberer, Output};
use crate::refs::{Index, Refs, raw_ref, uncapitalised};
use crate::theorems::Theorems;
use crate::writer::{Sections, Writer};
use crate::{Quiet, warn};

/// Writes a document's blocks, one or some at a time and in any order, for
/// a page that counts.
///
/// ```
/// use panir::{Block, Meta};
///
/// let mut page = pandoc_xref::Page::new(&mut Meta::new(), true).unwrap();
/// let mut blocks = vec![Block::Para(vec!["No reference here.".into()])];
/// let before = blocks.clone();
/// page.blocks(&mut blocks);
/// assert_eq!(blocks, before);
/// assert!(pandoc_xref::Page::new(&mut Meta::new(), false).is_none());
/// ```
pub struct Page {
    numberer: Numberer,
    refs: Refs,
    conversion: Conversion,
}

impl Page {
    /// By the document's metadata; `None` where there is nothing to do. A
    /// document asks for it with an `xref:` or an `amsthm:` in its metadata;
    /// `always`: also one that has neither.
    pub fn new(meta: &mut Meta, always: bool) -> Option<Page> {
        let has_theorems = meta.contains_key("amsthm");
        let asks = match meta.get("xref") {
            Some(MetaValue::MetaBool(false)) => false,
            Some(_) => true,
            None => always,
        };
        if !asks && !has_theorems {
            return None;
        }
        let _quiet = Quiet::new();
        let writer = Writer::default();
        // (what is so of every document here is not a document's to say)
        if always && !meta.contains_key("xref") {
            meta.insert("xref".into(), MetaValue::MetaBool(true));
        }
        let kinds = Kinds::new(meta, &writer, false);
        let theorems = has_theorems
            .then(|| Theorems::new(meta, &writer, "", false).ok())
            .flatten()
            .map(Theorems::for_page);
        let all_kinds = kinds.is_some();
        let mut refs = Refs::new(Index::default(), false, all_kinds);
        refs.page = true;
        Some(Page {
            numberer: Numberer {
                output: Output::Page,
                kinds,
                theorems,
                sections: Sections::new(&[]),
                index: Index::default(),
                in_body: true,
                inside: None,
                captions: false,
                subfigures: false,
                styled: false,
            },
            refs,
            conversion: Conversion::default(),
        })
    }

    /// Rewrites blocks of the document's top level.
    pub fn blocks(&mut self, blocks: &mut Vec<Block>) {
        let _quiet = Quiet::new();
        let done = panir::apply_with(blocks, &mut self.numberer, &self.conversion)
            .and_then(|()| panir::apply_with(blocks, &mut Cites(&mut self.refs), &self.conversion));
        if let Err(e) = done {
            warn(e);
        }
        // (nothing of a block is for the next)
        self.numberer.index = Index::default();
        self.numberer.inside = None;
    }
}

/// The references, each with its text beside it.
struct Cites<'a>(&'a mut Refs);

fn span(class: &str, content: Vec<Inline>) -> Inline {
    Span {
        attr: Attr::new("", &[class], &[]),
        content,
    }
    .into()
}

/// The place of one reference; `capitals`: as [`Refs::meant`] has them.
pub(crate) fn place(id: &str, bare: Option<&str>, capitals: bool) -> Inline {
    let mut attr = Attr::new("", &["xref-to"], &[("data-xref-to", id)]);
    if let Some(lower) = uncapitalised(id).filter(|_| capitals) {
        attr.set("data-xref-or", lower);
    }
    if let Some(bare) = bare {
        attr.set("data-xref-bare", bare);
    }
    Span {
        attr,
        content: vec![
            Link {
                attr: Attr::default(),
                content: vec![],
                target: panir::Target::new(&format!("#{id}"), ""),
            }
            .into(),
        ],
    }
    .into()
}

/// What a reference may copy.
pub(crate) fn title(content: Vec<Inline>) -> Inline {
    span("xref-title", content)
}

/// The place of a number.
pub(crate) fn number() -> Inline {
    span("xref-n", vec![])
}

impl Filter for Cites<'_> {
    fn order(&self) -> Order {
        Order::Topdown
    }

    fn inline(&mut self, x: &mut Inline, ctx: &mut Ctx) -> Option<Vec<Inline>> {
        let is = match x {
            // (its description is an attribute, which has no place in it)
            Inline::Image(_) => {
                ctx.skip_children();
                return None;
            }
            Inline::Cite(cite) => self.0.cite(cite, ctx)?,
            Inline::RawInline(r) if r.format.as_str() == "tex" => match raw_ref(&r.text)? {
                (kind @ ("ref" | "eqref" | "nameref"), id) => vec![place(id, Some(kind), false)],
                _ => return None,
            },
            _ => return None,
        };
        ctx.skip_children();
        let was = std::mem::replace(x, Inline::Space);
        Some(vec![span(
            "xref-cite",
            vec![span("xref-as", vec![was]), span("xref-is", is)],
        )])
    }
}
