# Changelog

## 0.4.0 (2027-01-01)

- `number-sections: false` in the metadata says that the sections are not
  numbered, where pandoc, which does not tell a filter, is given no
  `--number-sections`: theorems within sections are then 0.1, 0.2, ..., as in
  LaTeX. A host that tells the filter is believed first.
- What a small document becomes is in proportion to its text. A name, a tag or a
  style's punctuation of more than 100 characters (1000 for `qed_symbol`) is
  ignored, with a warning but for a tag; the references to titles copy 10 MB in
  all, and 500 bytes more for each, and past that stay as they are, with a
  warning; `counter_depth` is 100 at most. Before, 100 KB could take all the
  memory there was.

## 0.3.1 (2027-01-01)

- `-@fig:a [left]`, the number in the sentence with a locator, is "1 (left)", as
  `@fig:a [left]` is "Figure 1 (left)"; it was "1left".

## 0.3.0 (2026-12-27)

- `\ref{id}` and `\eqref{id}` inside a formula are the number, in every format:
  outside LaTeX they stayed as they were, to a label that is not there.
- Taken out: `Page`, `preview/xref.js` and `preview/xref.css`, and
  `pandoc-xref.preview/` in the package. An editor's live preview runs the
  filter itself, as Panda does now.

## 0.2.0 (2026-12-26)

- A reference to a heading with no number gives its title: `\nameref` in
  LaTeX, a link with the title in it elsewhere.
- `\nameref{id}` in the source gives the title of a heading, a caption or the
  note of a theorem in every format, as `\ref` and `\eqref` give the number.
- `@Fig:a` is `@fig:a` with the first letter of the name in upper case, for the
  start of a sentence, unless something has the id `Fig:a`. A document with
  theorems alone (`amsthm:` and no `xref:`) is as it was. `pandoc-xref-port`
  leaves `@Fig:a` as it is.
- `pandoc-xref-port` takes the plural that `figPrefix: [fig., figs.]` has, where
  it wrote "fig.s".
- The documentation has a site, <https://ickc.github.io/pandoc-xref/>, with a
  guide for LaTeX users, and the README recommends settings to start with.
- For a live preview: `Page` writes `span.xref-title`, `data-xref-title` and
  `data-xref-or`, which this version's `preview/xref.js` reads.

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
