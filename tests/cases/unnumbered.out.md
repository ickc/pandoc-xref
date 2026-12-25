# Not counted {#sec:none .unnumbered}

# Counted {#sec:one}

![Not counted](a.png){#fig:none}

![[Figure 1:]{.xref-label} Counted](a.png){#fig:a alt="Counted"}

  a   b
  --- ---
  1   2

  : Not counted {#tbl:none}

  a   b
  --- ---
  1   2

  : [Table 1:]{.xref-label} Counted {#tbl:a}

[$$a$$]{#eq:none .unnumbered}

[$$b\qquad(1)$$]{#eq:b}

::: {#fig:rows}
![[(a)]{.xref-label} Left](a.png){#fig:l alt="Left"}

![[(b)]{.xref-label} Right](b.png){alt="Right"}

Not counted.
:::

Section [1](#sec:one), Figure [1](#fig:a), Table [1](#tbl:a), Equation ([1](#eq:b)); @sec:none, @fig:none, @fig:l.
%% [pandoc-xref] warning: a reference to sec:none, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to fig:none, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to fig:l, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
