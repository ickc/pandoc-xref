---
title: Every format
numbersections: true
xref:
  within: section
  algorithm: {name: Algorithm, reference: algorithm}
amsthm:
  plain: [Theorem, Claim]
  parent_counter: section
---

# First {#sec:first}

Ref @fig:a end.

Ref [@fig:a] end.

Ref [-@fig:a] end.

Ref [see @fig:rows, left] end.

Ref @fig:l end.

Ref Figures [-@fig:r; -@fig:below] end.

Ref @fig:d end.

Ref @tbl:a end.

Ref @tbl:d end.

Ref @eq:a end.

Ref [-@eq:c] end.

Ref [@eq:rows; @eq:tag] end.

Ref @lst:a end.

Ref @alg:a end.

Ref @thm:a end.

Ref @thm:b end.

Ref @sec:first end.

Ref @sec:second end.

Ref @sec:below end.

Ref \ref{fig:d} end.

Ref \eqref{eq:rows} end.

Ref @eq:k and [@eq:o] end.

![Cap one](a.png){#fig:a width=20%}

![Cap with no id](b.png){width=20%}

![Unnumbered](c.png){#fig:no .unnumbered width=20%}

::: {#fig:rows .figure}
![Panel left](a.png){#fig:l width=40%}
![Panel right](b.png){#fig:r width=40%}

![Panel below](c.png){#fig:below width=30%}

Cap of three panels.
:::

| a | b |
|---|---|
| 1 | 2 |

: Cap of a table {#tbl:a}

| a | b |
|---|---|
| 1 | 2 |

: Unnumbered {.unnumbered}

[$$a = b$$]{#eq:a}

$$\begin{align} no &= id \\ no &= number \end{align}$$

::: {#thm:a .Theorem}
Cap: a theorem, with [$$c = d$$]{#eq:c}.
:::

# Second {#sec:second}

## Below {#sec:below}

![Cap in the second section](a.png){#fig:d width=20%}

| a | b |
|---|---|
| 1 | 2 |

: Cap of another table {#tbl:d}

::: {#lst:a .listing}
~~~python
sorted(x)
~~~

Cap of a listing.
:::

::: {#alg:a .algorithm}
Do it.

Cap of an algorithm.
:::

[$$\begin{align} e &= f \\ g &= h \end{align}$$]{#eq:rows}

[$$i = j \tag{A}$$]{#eq:tag}

$$\begin{align} k &= l \label{eq:k} \\ m &= n \notag \\ o &= p \label{eq:o} \end{align}$$

::: {#thm:b .Claim}
Cap: a claim.
:::

Raw TeX, counted too, with a label or not:

\begin{align} q &= r \label{eq:raw} \\ s &= t \label{eq:raw2} \end{align}

Ref @eq:raw and \eqref{eq:raw2} end.

\begin{equation} u = v \end{equation}

And one after it:

[$$c = d$$]{#eq:after}

Ref @eq:after end.

# Thanks to *all* {#sec:thanks .unnumbered}

# Ends with a stop. {#sec:stop .unnumbered}

Ref @sec:thanks end.

Ref [see @sec:thanks, whole] end.

Ref @Sec:first and @Sec:thanks end.

Ref \nameref{sec:thanks} end.

Ref \nameref{sec:first} and @sec:stop end.

Ref \nameref{fig:a} and \nameref{fig:no} end.

Ref \nameref{fig:rows} and \nameref{fig:l} end.

Ref \nameref{tbl:d} end.

Ref \nameref{lst:a} and \nameref{alg:a} end.

Ref \nameref{thm:c} end.

Ref @Alg:a end.

::: {#thm:c .Theorem}
[Of *Lagrange*, with a note]{.info} Cap: a theorem with a title.
:::
