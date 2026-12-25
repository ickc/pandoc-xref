//! The pandoc JSON filter: `pandoc --filter pandoc-xref`.

fn main() {
    panir::filter_with(pandoc_xref::xref);
}
