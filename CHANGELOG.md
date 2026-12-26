# Changelog

## 0.1.1 (2026-12-26)

- A notebook's output kept in all its forms (`--ipynb-output=all`) is left
  as it is, for whoever picks one of them. Its equation in LaTeX became one
  in every format, beside the other forms.
- An id of more than one thing is warned of only where something refers to
  it.

## 0.1.0 (2026-12-26)

The first version: figures, subfigures, tables, equations, listings, other
kinds and sections; theorems as pandoc-amsthm 4.0.0 has them; and
`pandoc-xref-port`, from pandoc-crossref's syntax. In the library, `Page`, for
a live preview that counts for itself, with `preview/xref.js` and
`preview/xref.css`, which do.
