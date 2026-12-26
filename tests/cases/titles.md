<!-- pandoc: -N -->
---
xref:
  figure: {reference: fig.}
  algorithm: Algorithm
amsthm:
  plain: [Theorem, 'Fact\*']
---

# Thanks to *all*, and $x$ {#sec:thanks .unnumbered}

# Numbered, with a stop.^[A note.] {#sec:one}

# See [a link](https://example.org), [a span]{#in .c}, @fig:a and @sec:thanks {#sec:see .unnumbered}

# After @sec:before {#sec:after .unnumbered}

# Before @sec:after {#sec:before .unnumbered}

# Itself: @sec:self {#sec:self .unnumbered}

![Its *caption*. Two sentences.](a.png){#fig:a}

![Not counted](a.png){#fig:none .unnumbered}

::: {#fig:rows .figure}
![Left](a.png){#fig:l}
![Right](b.png)

Both.
:::

| a | b |
|---|---|
| 1 | 2 |

: Of a table {#tbl:a}

::: {#alg:a .algorithm}
Do it.

Of an algorithm.
:::

[$$a = b$$]{#eq:a}

::: {#thm:a .Theorem}
[Of *Lagrange*]{.info} See \nameref{sec:one}.
:::

::: {#fact .Fact}
[Known]{.info} It is.
:::

::: {#thm:none .Theorem}
No note.
:::

::: {#prf .proof}
[Of it]{.info} So.
:::

- @sec:thanks, [@sec:thanks], [-@sec:thanks], [see @sec:thanks, end]
- @sec:see
- @sec:after and @sec:before
- @sec:self
- @Sec:thanks and @Sec:one
- \ref{sec:thanks}
- \nameref{sec:thanks}, \nameref{sec:one}
- \nameref{fig:a}, \nameref{fig:none}, \nameref{fig:rows}, \nameref{fig:l}
- \nameref{tbl:a}, \nameref{alg:a}
- \nameref{thm:a}, \nameref{fact}
- None: \nameref{eq:a}, \nameref{thm:none}, \nameref{prf}, \nameref{nowhere}

![In a description: @sec:thanks, \nameref{fig:a}](a.png)
