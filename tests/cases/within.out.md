---
title: Within
xref:
  within: section
  table:
    within: subsection
  equation:
    within: none
  algorithm:
    name: Alg.
    reference: algorithm
---

![[Figure 0.1:]{.xref-label} Before the first section](a.png){#fig:zero alt="Before the first section"}

# One

![[Figure 1.1:]{.xref-label} A](a.png){#fig:a alt="A"}

  a   b
  --- ---
  1   2

  : [Table 1.0.1:]{.xref-label} A {#tbl:a}

[$$a\qquad(1)$$]{#eq:a}

## Sub

  a   b
  --- ---
  1   2

  : [Table 1.1.1:]{.xref-label} B {#tbl:b}

![[Figure 1.2:]{.xref-label} B](a.png){#fig:b alt="B"}

# Not numbered {#not-numbered .unnumbered}

![[Figure 1.3:]{.xref-label} C](a.png){#fig:c alt="C"}

# Two

![[Figure 2.1:]{.xref-label} D](a.png){#fig:d alt="D"}

[$$b\qquad(2)$$]{#eq:b}

::: {#alg:a .algorithm}
1.  Do this.

[Alg. 2.1:]{.xref-label} The caption.
:::

Figure [0.1](#fig:zero), Figure [1.1](#fig:a), Figure [1.2](#fig:b), Figure [1.3](#fig:c), Figure [2.1](#fig:d), Table [1.0.1](#tbl:a), Table [1.1.1](#tbl:b), Equation ([1](#eq:a)), Equation ([2](#eq:b)), algorithm [2.1](#alg:a).
