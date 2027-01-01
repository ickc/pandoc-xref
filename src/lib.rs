//! Numbered figures, tables, equations, listings, sections and theorems, and
//! references to them, the same in every pandoc format.
//!
//! [`xref`] is the filter, on a document already read; the program
//! `pandoc-xref` is a pandoc JSON filter that calls it. It has three steps:
//! the metadata says what is numbered and how; one walk of the document, in
//! order, numbers it and makes an index of the ids; a second replaces the
//! references. In LaTeX the first writes the commands that make LaTeX number
//! the same things, and the second writes `\ref` and `\nameref`.
//!
//! [`port`] rewrites a document that was written for pandoc-crossref.

mod kinds;
mod number;
mod port;
mod refs;
mod theorems;
mod writer;

use panir::{Block, Conversion, FilterError, Meta, MetaValue, Pandoc};

use kinds::Kinds;
use number::{Numberer, Output};
use refs::{Index, Refs};
use theorems::Theorems;
use writer::{Sections, Writer};

pub use port::port;

const LATEX_LIKE: [&str; 2] = ["latex", "beamer"];
/// Formats whose header-includes are HTML.
const HTML_LIKE: [&str; 12] = [
    "html",
    "html4",
    "html5",
    "chunkedhtml",
    "epub",
    "epub2",
    "epub3",
    "revealjs",
    "slidy",
    "slideous",
    "dzslides",
    "s5",
];
/// Formats whose writers show no caption but an image's (pandoc 3.15), and
/// markdown, which would be HTML; by how their names start.
const MARKUP: [&str; 9] = [
    "asciidoc",
    "commonmark",
    "gfm",
    "jira",
    "markdown",
    "mediawiki",
    "ms",
    "rst",
    "djot",
];
/// (`:where` has no specificity: any rule of the page's own wins)
const CSS: &str = "<style>
:where(.xref-equation) { display: flex; align-items: center; }
:where(.xref-equation > :first-child) { flex: 1; min-width: 0; }
:where(.xref-row) { display: flex; flex-wrap: wrap; justify-content: center; align-items: flex-end; }
:where(.xref-row > figure) { box-sizing: border-box; margin: 0; padding: 0 0.5%; }
</style>";

/// How long a text may be, in characters, that the document has once and its
/// output at each figure, theorem or reference: a name, a tag. (Without an
/// end to it, what a document becomes grows with the square of its size.)
const LONGEST: usize = 100;
/// The same for the end-of-proof symbol, which is TeX.
const LONGEST_TEX: usize = 1000;

fn is_short(text: &str, longest: usize) -> bool {
    text.chars().nth(longest).is_none()
}

/// A text of the metadata, if it is not too long to be written many times.
fn short(text: String, longest: usize, what: &str) -> Option<String> {
    let fits = is_short(&text, longest);
    if !fits {
        warn(format!(
            "{what} is longer than {longest} characters; ignoring it"
        ));
    }
    fits.then_some(text)
}

fn warn(message: impl std::fmt::Display) {
    // (cut, as it may hold a name of any length, and there may be many)
    eprintln!("[pandoc-xref] warning: {message:.1000}");
}

fn add_header_include(meta: &mut Meta, block: Block, at_start: bool) {
    let existing = panir::into_items(meta.remove("header-includes"));
    let new = MetaValue::from(block);
    let values: Vec<MetaValue> = if at_start {
        std::iter::once(new).chain(existing).collect()
    } else {
        existing.into_iter().chain(std::iter::once(new)).collect()
    };
    meta.insert("header-includes".into(), MetaValue::MetaList(values));
}

/// The filter: numbers what a document has to number, and replaces the
/// references to it.
pub fn xref(doc: &mut Pandoc, conversion: &Conversion) -> Result<(), FilterError> {
    let format = conversion.format.as_deref().unwrap_or_default();
    let output = match format {
        f if LATEX_LIKE.contains(&f) => Output::Latex,
        f if HTML_LIKE.contains(&f) => Output::Html,
        "typst" => Output::Typst,
        "plain" => Output::Plain,
        f if MARKUP.iter().any(|m| f.starts_with(m)) => Output::Markup,
        _ => Output::Other,
    };
    let latex = output == Output::Latex;
    let writer = Writer::of(conversion, &doc.meta);
    let kinds = Kinds::new(&doc.meta, &writer, latex);
    let all_kinds = kinds.is_some();
    let theorems = match doc.meta.contains_key("amsthm") {
        true => Theorems::new(&mut doc.meta, &writer, format, latex)
            .map_err(|e| warn(format!("amsthm: {e}; no theorems")))
            .ok(),
        false => None,
    };

    let mut numberer = Numberer {
        output,
        kinds,
        theorems,
        sections: Sections::new(&writer.number_offset),
        index: Index::default(),
        in_body: false,
        inside: None,
        captions: false,
        subfigures: false,
        styled: false,
    };
    // the metadata first, as an abstract comes first; its headings (the
    // titles of lists, say) are no sections
    let blocks = std::mem::take(&mut doc.blocks);
    panir::apply_with(doc, &mut numberer, conversion)?;
    doc.blocks = blocks;
    numberer.in_body = true;
    panir::apply_with(&mut doc.blocks, &mut numberer, conversion)?;

    let meta = &mut doc.meta;
    if let Some(kinds) = &numberer.kinds {
        match output {
            Output::Latex => {
                if let Some(definitions) = kinds.latex() {
                    add_header_include(meta, definitions, false);
                }
                let packages = [
                    (numberer.captions, "\\usepackage{caption}"),
                    (numberer.subfigures, "\\usepackage{subcaption}"),
                ];
                for (_, package) in packages.iter().filter(|(needed, _)| *needed) {
                    add_header_include(meta, Block::raw("latex", *package), true);
                }
            }
            Output::Html if numberer.styled && kinds.css => {
                add_header_include(meta, Block::raw("html", CSS), true);
            }
            // (the numbers are in the captions)
            Output::Typst => {
                let off = "#set figure(numbering: none)";
                add_header_include(meta, Block::raw("typst", off), false);
            }
            _ => {}
        }
    }
    let mut refs = Refs::new(numberer.index, latex, all_kinds);
    refs.beamer = format == "beamer";
    panir::apply_with(doc, &mut refs, conversion)
}
