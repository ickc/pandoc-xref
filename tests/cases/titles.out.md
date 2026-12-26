# Thanks to *all*, and $x$ {#sec:thanks .unnumbered}

# Numbered, with a stop.[^1] {#sec:one}

# See [a link](https://example.org), [a span]{#in .c}, fig. [1](#fig:a) and [Thanks to *all*, and $x$](#sec:thanks) {#sec:see .unnumbered}

# After [Before After \@sec:before](#sec:before) {#sec:after .unnumbered}

# Before [After Before \@sec:after](#sec:after) {#sec:before .unnumbered}

![[Figure 1:]{.xref-label} Its *caption*. Two sentences.](a.png){#fig:a alt="Its caption. Two sentences."}

![Not counted](a.png){#fig:none}

::: {#fig:rows}
![[(a)]{.xref-label} Left](a.png){#fig:l alt="Left"}

![[(b)]{.xref-label} Right](b.png){alt="Right"}

[Figure 2:]{.xref-label} Both.
:::

  a   b
  --- ---
  1   2

  : [Table 1:]{.xref-label} Of a table {#tbl:a}

::: {#alg:a .algorithm}
Do it.

[Algorithm 1:]{.xref-label} Of an algorithm.
:::

[$$a = b\qquad(1)$$]{#eq:a}

::: {#thm:a .Theorem .amsthm .amsthm-plain}
[**Theorem 1** (Of *Lagrange*)**.**]{.amsthm-title} *See [Numbered, with a stop](#sec:one).*
:::

::: {#fact .Fact .amsthm .amsthm-plain}
[**Fact** (Known)**.**]{.amsthm-title} *It is.*
:::

::: {#thm:none .Theorem .amsthm .amsthm-plain}
[**Theorem 2.**]{.amsthm-title} *No note.*
:::

::: {#prf .proof .amsthm .amsthm-proof}
[*Of it**.*]{.amsthm-title} So.[$\quad\Box$]{.amsthm-qed}
:::

- [Thanks to *all*, and $x$](#sec:thanks), ([Thanks to *all*, and $x$](#sec:thanks)), [Thanks to *all*, and $x$](#sec:thanks), (see [Thanks to *all*, and $x$](#sec:thanks), end)
- [See a link, [a span]{.c}, fig. 1 and Thanks to *all*, and $x$](#sec:see)
- [After Before \@sec:after](#sec:after) and [Before After \@sec:before](#sec:before)
- [Thanks to *all*, and $x$](#sec:thanks) and Section [1](#sec:one)
- `\ref{sec:thanks}`{=tex}
- [Thanks to *all*, and $x$](#sec:thanks), [Numbered, with a stop](#sec:one)
- [Its *caption*. Two sentences](#fig:a), [Not counted](#fig:none), [Both](#fig:rows), [Left](#fig:l)
- [Of a table](#tbl:a), [Of an algorithm](#alg:a)
- [Of *Lagrange*](#thm:a), [Known](#fact)
- None: `\nameref{eq:a}`{=tex}, `\nameref{thm:none}`{=tex}, `\nameref{prf}`{=tex}, `\nameref{nowhere}`{=tex}

![[Figure 3:]{.xref-label} In a description: [Thanks to *all*, and $x$](#sec:thanks), [Its *caption*. Two sentences](#fig:a)](a.png){alt="In a description: Thanks to all, and x, Its caption. Two sentences"}

[^1]: A note.
%% [pandoc-xref] warning: a reference to sec:before, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to sec:after, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to sec:thanks, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a \nameref to eq:a, which has no title that the filter knows; other output than LaTeX leaves it out
%% [pandoc-xref] warning: a \nameref to thm:none, which has no title that the filter knows; other output than LaTeX leaves it out
%% [pandoc-xref] warning: a \nameref to prf, which has no title that the filter knows; other output than LaTeX leaves it out
