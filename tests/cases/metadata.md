<!-- pandoc: -s -N -->
---
title: By @fig:a
abstract: |
  # No section

  By @fig:a and [$$a$$]{#eq:first}.
xref:
  figure: {colour: red, within: page}
  within: chapter
documentclass: report
---

# One

![A](a.png){#fig:a}

![The same id](b.png){#fig:a}

[$$b$$]{#eq:second}

@eq:first, @eq:second.
