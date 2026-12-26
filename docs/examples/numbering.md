---
title: Numbering
xref:
  within: section
  table:
    within: none
---

The metadata of this document has

```yaml
xref:
  within: section
  table:
    within: none
```

so everything is numbered within its section, but for tables, which are numbered
through the document. Without `within`, numbers are as LaTeX's class has them:
through an article, and within the chapters of a book.

Number the sections, with `--number-sections`: a section's own number is
pandoc's.

# First

![Of the first section](curve.png){#fig:first width=40%}

| a | b |
| - | - |
| 1 | 2 |

: A table {#tbl:first}

# Second

![Of the second section](points.png){#fig:second width=40%}

| a | b |
| - | - |
| 3 | 4 |

: Another table {#tbl:second}

[$$a = b$$]{#eq:second}

Here are @fig:first, @fig:second and @eq:second; and @tbl:first and @tbl:second.
