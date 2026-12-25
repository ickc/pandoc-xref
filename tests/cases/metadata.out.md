---
title: "By Figure [1.1](#fig:a)"
abstract: |
  # No section

  By Figure [1.1](#fig:a) and [$$a\qquad(0.1)$$]{#eq:first}.
xref:
  figure:
    colour: red
    within: page
  within: chapter
documentclass: report
---

# One

![[Figure 1.1:]{.xref-label} A](a.png){#fig:a alt="A"}

![[Figure 1.2:]{.xref-label} The same id](b.png){#fig:a alt="The same id"}

[$$b\qquad(1.1)$$]{#eq:second}

Equation ([0.1](#eq:first)), Equation ([1.1](#eq:second)).
%% [pandoc-xref] warning: xref: figure has no setting colour; ignoring it
%% [pandoc-xref] warning: xref: within: page is not a sectioning unit of LaTeX (chapter, section, ...); ignoring it
%% [pandoc-xref] warning: fig:a is the id of more than one thing; a reference to it gives the first, in LaTeX the last
