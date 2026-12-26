# pandoc-xref

A [pandoc](https://pandoc.org) filter that numbers figures, tables,
equations, listings, sections and theorems, and makes references to them.

It is a superset of [pandoc-amsthm](https://github.com/ickc/pandoc-amsthm),
which gives pandoc the theorem environments of LaTeX's `amsthm`: declared once
in the metadata, typeset by LaTeX itself in LaTeX, and the same in every
other format. This filter does all that, with the same syntax, and does so for
everything else that LaTeX puts a number on:

```markdown
![The fit, and its bands](fit.png){#fig:fit}

[$$E = mc^2$$]{#eq:energy}

By @eq:energy, the bands in @fig:fit are narrow.
```

> By Equation (1), the bands in Figure 1 are narrow.

The model is LaTeX's `\label` and `\ref`. In LaTeX the filter writes just
those, and LaTeX does the numbering; in every other format (HTML, Word,
EPUB, Typst, plain text, ...) it computes the same numbers and writes them.

This is not [pandoc-crossref](https://github.com/lierdakil/pandoc-crossref),
which does much the same with a syntax of its own; the two are separate
projects and do not read each other's documents. What a document says here
is only what pandoc itself reads as an attribute or a citation. A second
program, `pandoc-xref-port`, rewrites a document from pandoc-crossref's
syntax: see [Porting](#porting-from-pandoc-crossref).

**If you know LaTeX,** the
[guide for LaTeX users](https://ickc.github.io/pandoc-xref/latex.html) is one
page with each LaTeX construct and what to write instead. It is also the
shortest way to teach the syntax to an agent.

**Learn by example:** the [examples](https://ickc.github.io/pandoc-xref/examples.html)
are short documents, one for each topic, with their source and what the filter
makes of it. A guide to [porting](https://ickc.github.io/pandoc-xref/porting.html)
from pandoc-crossref is there too.

**Status: alpha.** The syntax may still change; the
[changelog](https://ickc.github.io/pandoc-xref/changelog.html) will say so.

## Usage

With [pixi](https://pixi.sh), from pandoc-forge:

```sh
pixi workspace channel add --prepend https://prefix.dev/pandoc-forge
pixi add pandoc pandoc-xref
```

or the program for your system from the
[releases](https://github.com/ickc/pandoc-xref/releases), or
`cargo install --git https://github.com/ickc/pandoc-xref`. Then

```sh
pandoc --filter pandoc-xref --citeproc --number-sections paper.md -o paper.pdf
```

It is a program on its own, which needs nothing but pandoc 3 and does not
call it. Put it before `--citeproc`, which would take the references for
citations of a bibliography.

## What is numbered

| | Write | Numbered if it has |
|---|---|---|
| Figure | `![Caption](a.png){#fig:a}` | a caption |
| Table | `: Caption {#tbl:a}` | a caption |
| Equation | `[$$a = b$$]{#eq:a}` | an id |
| Listing | a div with the class `listing` | a caption |
| Section | `# Heading {#sec:a}` | (always) |
| Theorem | [pandoc-amsthm](https://github.com/ickc/pandoc-amsthm)'s divs | as that has it |

As in LaTeX, a caption gets a number whether or not anything refers to it.
The class `unnumbered` takes the number away, from any of them. The `fig:`
of an id is a habit, not a rule: the id can be anything, and what a thing is
comes from what it is.

**Equations.** Where the reader takes attributes on anything (pandoc's
`attributes` extension, in `commonmark_x`), `$$a = b$${#eq:a}` is the same
as the span above. (But `commonmark_x` has no citations, and so no
references.) An equation in raw TeX, `\begin{align}…\end{align}`, is counted
as LaTeX counts it, and is in every format. (Not in a notebook's output that
`--ipynb-output=all` keeps in several forms, which is left alone.) `\tag{A}` in an equation is its
number. An `align` with an id has one number; to number its rows, give them
labels, as in LaTeX:

```markdown
$$\begin{align}
a &= b \label{eq:first} \\
c &= d \notag \\
e &= f \label{eq:last}
\end{align}$$
```

**Listings, and anything else with more in it than an image**, are divs that
end with their caption, a paragraph:

````markdown
::: {#lst:sort .listing}
```python
sorted(x)
```

Sorting, by default.
:::
````

A div with the class `figure` is a figure in the same way. Images in it are
subfigures, if they have a caption or an id; a paragraph of images is a row:

```markdown
::: {#fig:both .figure}
![Before](a.png){#fig:before width=50%}
![After](b.png){#fig:after width=50%}

The two of them.
:::
```

`@fig:before` is then "Figure 1a".

## References

A reference is a citation of an id:

| Write | Get |
|---|---|
| `@fig:a` | Figure 1 |
| `[@fig:a]` | (Figure 1) |
| `[-@fig:a]` | 1 |
| `[see @fig:a, left]` | (see Figure 1, left) |
| `[@fig:a; @eq:b]` | (Figure 1; Equation (2)) |
| `Figures [-@fig:a; -@fig:b]` | Figures 1, 2 |
| `@thm:a` | Theorem 1 |
| `\ref{fig:a}`, `\eqref{eq:b}`, in a formula too | 1, (2) |
| `\nameref{sec:a}` | the title of the section |
| `@sec:b`, a heading that is `.unnumbered` | its title |

The name is the one in the caption, and a theorem's is the one it is declared
with. If you would rather have "figure 1" in the middle of a sentence, that is
[a setting](#references-in-lower-case).

**Titles.** `\nameref` gives, in every format, the title of a heading, the
caption of a figure, table or listing (the short one, if there is one), or the
note of a theorem; without a full stop at the end, and without its notes. An
equation has no title.

**At the start of a sentence** `@Fig:a` is `@fig:a` with the first letter of
the name in upper case, for names that you have set in lower case. An id that is
there as it is written comes first, so `@Fig:a` is `Fig:a` if something has that
id.

An id that is nowhere in the document is left as it was, with a warning: a
bibliography may have it, or another chapter, if the document is one of
several.

## Options

Everything is in the metadata, and all of it can be left out.

### Recommended settings

To start a document, copy this block:

```yaml
xref: true
amsthm:
  plain:
    - Theorem:
        - Lemma
        - Corollary
    - Proposition:
        - Conjecture
  definition:
    - Definition
  remark:
    - Case
```

- **`xref: true`** numbers everything but theorems, with the names that LaTeX has
  in captions: "Figure 1", and the same in a reference to it, wherever it is in
  the sentence. (Without `amsthm`, that is what the filter does anyway.)
- **`amsthm`** declares the theorems. The filter is made to be general, so, as in
  LaTeX, there are none until you do. This is a common set; add and take away
  as you like. `Lemma` and `Corollary`, under `Theorem`, share its counter.
  These are the options of pandoc-amsthm, and
  [its documentation](https://ickc.github.io/pandoc-amsthm/#options) has the
  rest of them: names, styles, numbers within sections.

What gets a number, and which, is LaTeX's default in either case: through the
document, or within chapters in a class that has them.

### References in lower case

"As Figure 1 shows" and "as figure 1 shows" are both widely used. LaTeX's
packages differ too: hyperref's `\autoref` has a capital there, and cleveref's
`\cref` has none. For lower case, write this in place of `xref: true`:

```yaml
xref:
  figure: {reference: figure}
  table: {reference: table}
  equation: {reference: equation}
  listing: {reference: listing}
  section: {reference: section}
  chapter: {reference: chapter}
```

Then `@fig:a` is "figure 1", and at the start of a sentence `@Fig:a` is
"Figure 1". Captions still say "Figure 1". A theorem is called what it is
declared as, "Theorem 1".

### The `xref` map

| Key | Its value | In LaTeX |
|---|---|---|
| `figure`, `table`, `equation`, `listing`, `part`, `chapter`, `section` | the settings of that kind (next table) | |
| any other word, such as `algorithm` | the same, for a kind of your own: divs with that class are numbered like listings | `\DeclareFloatingEnvironment` |
| `within` | the sections that every kind is numbered within | `\counterwithin` |
| `css` | `false`: no style of the filter's in HTML | |
| `top-level-division` | `part`, `chapter` or `section`: what a heading of level 1 is. Pandoc does not tell a filter of its `--top-level-division`: if you use that option, say the same here. | |

The settings of one kind:

| Key | Its value | In LaTeX |
|---|---|---|
| `name` | what it is called in captions, and in references if `reference` is not given | `\figurename` |
| `reference` | what it is called in references | |
| `within` | the sections that this kind is numbered within, whatever the others are | `\counterwithin` |

A word alone is the name: `algorithm: Algorithm` is
`algorithm: {name: Algorithm}`.

**`within`** is `part`, `chapter`, `section`, `subsection`, ... or `none`. It can
be said for every kind, and again for one that is to differ:

```yaml
xref:
  within: section     # figures, equations and the rest: 1.1, 1.2, 2.1, ...
  table:
    within: none      # but tables through the document: 1, 2, 3, ...
```

Unless it is given, numbers are as the document class has them: through the
document, or within chapters in `book`, `report` and other classes that
pandoc knows to have chapters. For a class that it does not know, say
`within: chapter`, so that the other formats number as the class does.
(Theorems have a setting of their own for this, `parent_counter` under
`amsthm`.)

### On and off

| `xref:` | `amsthm:` | What the filter does |
|---|---|---|
| none | none | all but theorems, as no theorem is declared |
| a map, or `true` | none | the same, with those settings |
| a map, or `true` | a map | everything |
| none | a map | theorems and nothing else, as pandoc-amsthm |
| `false` | a map | the same |

So the filter can take the place of `amsthm.lua` in a project as it is. Do not
run both.

## As wasm

`cargo build --release --target wasm32-wasip1 --bin pandoc-xref` makes the
filter as a WASI program, for a host that runs filters in a sandbox. A
package installs it where pandoc looks for filters by name, with what a live
preview needs beside it:

```
share/pandoc/filters/pandoc-xref.wasm
share/pandoc/filters/pandoc-xref.preview/xref.js
share/pandoc/filters/pandoc-xref.preview/xref.css
```

[para](https://github.com/ickc/parasite) finds it there as
`{ wasm = "pandoc-xref" }`.

## In a live preview

An editor that made every number again at each key would send and draw most
of the document again for a figure added at the top. `pandoc_xref::Page`, in
the library, writes each block with no number in it, and the page counts:
[preview/xref.js](https://github.com/ickc/pandoc-xref/blob/main/preview/xref.js)
with [preview/xref.css](https://github.com/ickc/pandoc-xref/blob/main/preview/xref.css),
which need nothing else and no build step. The three are of one version.
[Panda](https://github.com/ickc/panda-editor) does so.

## Porting from pandoc-crossref

```sh
pandoc --filter pandoc-xref-port -s old.md -o new.md
```

Run it once, and read what it lists. It changes

- `$$...$$ {#eq:a}` to a span with the id, and figure divs, code blocks with
  a caption and table divs to what is above;
- `[@fig:a]`, "fig. 1" there, to `@fig:a` (`@Fig:a` is the same in both); and
  `[@fig:a; @fig:b]` to `Figures [-@fig:a; -@fig:b]`;
- the options `chapters`, `figureTitle`, `figPrefix` and their like to an
  `xref:` map. It warns of those that have nothing in their place, the
  templates above all.

Two differences to expect: a figure or table with a caption and no id now
has a number, as in LaTeX, so those after it may move up by one; and names
are whole words, "Figure 1" for "fig. 1", unless `xref:` says otherwise
(`figure: {reference: fig.}`, and so for `eq.`, `tbl.`, `lst.` and `sec.`).

Pandoc writes the whole document anew, in its own layout. If you keep
documents formatted, with [panblack](https://github.com/ickc/panblack) for
one, format it before and after, and the difference is the porting.

## Limits

- There are no lists of figures or tables outside of LaTeX, and no ranges
  (`Figures 1-3`).
- `\appendix` is LaTeX's; other formats go on counting.
- With parts at the top, other formats number a chapter within its part, as
  pandoc numbers its heading, where LaTeX goes on through the parts.
- Section numbers are those of `--number-sections`. Without it the headings
  have none to match.
- In Word, the subfigures of a figure are all in one row.
- A title in LaTeX is what LaTeX's `\nameref` prints: of an `.unnumbered`
  heading with a footnote, the footnote again; of a heading with emphasis
  or a formula in it, the full stop at its end; and not the words that have an
  id of their own. A TeX of 2022 or before, as tectonic has, also leaves the
  full stop of a caption. (In beamer, where `\nameref`
  does not work, the filter writes the title.) Two headings with no number
  that refer to each other have no end in LaTeX.
- An id given twice: a reference goes to the first, in LaTeX to the last.
  The filter warns.

## Development

```sh
pixi run test
```

runs `cargo test` and the scripts of `tests/`: `cases.py` compares with the
output kept beside each document in `tests/cases` and `tests/port` (after a
change, `--update`, and read the diff), and in `tests/page` for `Page`;
`guide.py` checks what the guide for LaTeX users says;
`formats.py` makes PDFs with LaTeX and Typst, HTML, Word, OpenDocument, EPUB
and plain text of one document, and checks that all say the same; `amsthm.py`
compares with pandoc-amsthm.

The [site](https://ickc.github.io/pandoc-xref/) is made from `docs/` by
[para](https://github.com/ickc/parasite), with the filter of the same commit;
its PDFs need LuaLaTeX:

```sh
pixi run para-install   # once: para, in ~/.local/opt/para
~/.local/opt/para/bin/para trust docs
pixi run docs           # into docs/output
```

The filter is also a Rust library, on
[panir](https://github.com/ickc/panir)'s types: `pandoc_xref::xref(&mut doc,
&conversion)`. For a live preview, `pandoc_xref::Page` writes a document block by
block with a place where each number goes, for the page to count: a block then
never changes because of another. Its documentation says what the page is
given.

BSD-3-Clause.
