---
title: Porting from pandoc-crossref
---

[pandoc-crossref](https://github.com/lierdakil/pandoc-crossref) does much the
same as this filter, with a syntax of its own. A second program,
`pandoc-xref-port`, rewrites a document from that syntax to this one. It is in
each [release](https://github.com/ickc/pandoc-xref/releases) and in the conda
package, beside the filter.

# What changes

| pandoc-crossref | pandoc-xref |
| --------------- | ----------- |
| `$$a = b$$ {#eq:a}` | `[$$a = b$$]{#eq:a}` |
| a div with the id `fig:...` | the same, with the class `figure` |
| a code block with `#lst:a` and a `caption` | a div with the class `listing`, which ends with the caption |
| a div with the id `tbl:...` around a table | the id in the table's caption, `: Caption {#tbl:a}` |
| `[@fig:a]`, "fig. 1" | `@fig:a` |
| `[@fig:a; @fig:b]` | `Figures [-@fig:a; -@fig:b]` |
| `[Panel @fig:a]` | `Panel [-@fig:a]` |
| `[@fig:a; @eq:a]` | `@fig:a, @eq:a` |

Figures, `@fig:a`, `@Fig:a` and `[-@fig:a]` are written alike in both. Brackets
are the difference to remember: here `[@fig:a]` is "(Figure 1)", in
parentheses, as a citation of a paper is.

The options become an `xref:` map:

| pandoc-crossref | pandoc-xref |
| --------------- | ----------- |
| `figureTitle: Fig.` | `xref: {figure: {name: Fig.}}` |
| `figPrefix: fig.` | `xref: {figure: {reference: fig.}}` |
| `chapters: true` | `xref: {within: section}`, or `chapter` for a book |

and so for `tableTitle`, `listingTitle`, `tblPrefix`, `eqnPrefix`, `lstPrefix`
and `secPrefix`. `cref`, `linkReferences`, `autoSectionLabels` and `listings`
are taken out, as there is nothing left for them to say. The other options have
nothing in their place, the templates above all: the program takes them out
too, and warns of each.

# Port in three steps

pandoc can only port a document by writing all of it again, and its Markdown
writer spells many things in its own way: line breaks, list markers, tables,
the metadata (whose comments it drops). So format the document with that writer
first, and commit, to keep those changes out of the porting's diff.

## 1. Format and commit

[panblack](https://github.com/ickc/panblack) formats Markdown with pandoc, and
writes a file only if pandoc renders it as it did the original. Without it, the
command of the next step without the filter formats a document, with no such
check.

## 2. Run the porting filter

With `-s`, without which pandoc leaves out the metadata, and the reader's
extensions and the writer's options that you formatted with:

```sh
for f in *.md; do
  pandoc "$f" -s -t markdown --wrap=preserve \
    --filter pandoc-xref-port -o "$f.new" && mv "$f.new" "$f"
done
```

**Run it once**: a second run would take this filter's `[@fig:a]` for
pandoc-crossref's. It lists each way that a reference was rewritten, and warns
of what it leaves to you:

```
[pandoc-xref-port] ported [@fig:a; @fig:b]: Figures [-@fig:a; -@fig:b]
[pandoc-xref-port] warning: figureTemplate has nothing in its place, and is dropped
```

## 3. Review the diff, and the output

Then replace `--filter pandoc-crossref` by `--filter pandoc-xref`, still before
`--citeproc`, and compare the documents. Expect two differences:

- A figure or a table with a caption and no id now has a number, as in LaTeX, so
  those after it may move up by one. The class `unnumbered` takes it away.
- Names are whole words, "Figure 1" for "fig. 1", unless `xref:` says
  otherwise.

# What it leaves to you

- **A citation of a reference and a paper together**, `[@fig:a; @knuth84]`. It
  warns, and leaves it as it is.
- **An equation with more attributes than an id.** It warns, and leaves them as
  text.
- **A listing with no caption.** It warns: a listing has a number by its
  caption.
- **Options in a file of their own**, such as `pandoc-crossref.yaml`. It reads
  the document only.
- **Lists of figures, tables or listings.** Only LaTeX has them, by its own
  commands.
