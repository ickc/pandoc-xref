---
title: References
xref:
  figure: {reference: figure}
  equation: {reference: equation}
  section: {reference: section}
---

# A section {#sec:a}

![A curve](curve.png){#fig:a width=40%}

![Some points](points.png){#fig:b width=40%}

[$$a = b$$]{#eq:a}

# References to them

A reference is a citation of an id. It can come before what it refers to.

| You write | You get | LaTeX gets |
| --------- | ------- | ---------- |
| `@fig:a` | @fig:a | `figure~\ref{fig:a}` |
| `@Fig:a` | @Fig:a | `Figure~\ref{fig:a}` |
| `[@fig:a]` | [@fig:a] | `(figure~\ref{fig:a})` |
| `[-@fig:a]` | [-@fig:a] | `\ref{fig:a}` |
| `[see @fig:a, left]` | [see @fig:a, left] | `(see figure~\ref{fig:a}, left)` |
| `[@fig:a; @eq:a]` | [@fig:a; @eq:a] | `(figure~\ref{fig:a}; equation~\eqref{eq:a})` |
| `figures [-@fig:a; -@fig:b]` | figures [-@fig:a; -@fig:b] | `figures \ref{fig:a}, \ref{fig:b}` |
| `@sec:a` | @sec:a | `section~\ref{sec:a}` |
| `\ref{fig:a}` | \ref{fig:a} | `\ref{fig:a}` |
| `\eqref{eq:a}` | \eqref{eq:a} | `\eqref{eq:a}` |
| `\nameref{sec:a}` | \nameref{sec:a} | `\nameref{sec:a}` |

It reads as a citation of a paper does: `@` is the name in the sentence,
brackets are parentheses, and `-` leaves the name out.

This document has the names of the
[recommended settings](../index.md#recommended-settings), which are for the
middle of a sentence; `@Fig:a`, with a capital, is for its beginning. Without
them, `@fig:a` too has the name of the caption, "Figure".

`fig:` and the like are a habit, not a rule. The name comes from what the thing
is, so an id can be anything.
