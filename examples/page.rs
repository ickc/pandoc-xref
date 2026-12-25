//! A pandoc filter that writes a document for a page that counts for itself
//! (`pandoc_xref::Page`), to see and to test what the page is given:
//!
//!     pandoc -t html --math-method=mathjax -F target/debug/examples/page a.md

fn main() {
    panir::filter_with(|doc, _| {
        if let Some(mut page) = pandoc_xref::Page::new(&mut doc.meta, true) {
            // one block at a time, as a preview does it
            for block in std::mem::take(&mut doc.blocks) {
                let mut one = vec![block];
                page.blocks(&mut one);
                doc.blocks.append(&mut one);
            }
        }
        Ok::<(), panir::FilterError>(())
    });
}
