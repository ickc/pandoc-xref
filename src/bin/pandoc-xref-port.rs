//! Rewrites a document written for pandoc-crossref, once:
//! `pandoc old.md --filter pandoc-xref-port -s -o new.md`.

fn main() {
    panir::filter(|doc, _| pandoc_xref::port(doc));
}
