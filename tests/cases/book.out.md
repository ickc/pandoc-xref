---
title: A book
documentclass: book
xref:
  figure:
    name: Fig.
  table:
    within: none
---

![[Fig. 1:]{.xref-label} Before the first chapter](a.png){#fig:zero alt="Before the first chapter"}

# One {#ch:one}

![[Fig. 1.1:]{.xref-label} A](a.png){#fig:a alt="A"}

[$$a\qquad(1.1)$$]{#eq:a}

  a   b
  --- ---
  1   2

  : [Table 1:]{.xref-label} A {#tbl:a}

## A section {#sec:a}

# Two

![[Fig. 2.1:]{.xref-label} B](a.png){#fig:b alt="B"}

  a   b
  --- ---
  1   2

  : [Table 2:]{.xref-label} B {#tbl:b}

::: {#lst:a .listing}
    code

[Listing 2.1:]{.xref-label} A listing.
:::

Fig. [1](#fig:zero), Fig. [1.1](#fig:a), Fig. [2.1](#fig:b), Equation ([1.1](#eq:a)), Table [2](#tbl:b), Listing [2.1](#lst:a), Chapter [1](#ch:one), Section [1.1](#sec:a).
