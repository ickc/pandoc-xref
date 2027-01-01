---
xref: true
amsthm:
  plain: [Theorem]
---

![A](a.png){#fig:a}

![B](a.png){#fig:b}

[$$a = b$$]{#eq:a}

::: {#thm:a .Theorem}
Italic: @fig:a, [@fig:a], [-@eq:a], [see *really* @fig:a, left] and [$$c$$]{#eq:c}.
:::

- @fig:a
- [@fig:a]
- [-@fig:a]
- -@eq:a
- [see @fig:a, left]
- @fig:a [left]
- -@fig:a [left], -@fig:a [left; @fig:b] and [-@fig:a, left]
- [@fig:a; @fig:b]
- Figures [-@fig:a; -@fig:b]
- @fig:a [@fig:b]
- [@fig:a; @thm:a]
- \ref{fig:a}, \eqref{eq:a} and \ref{eq:a}
- [@knuth] and @knuth
- [@fig:a; @knuth]
- @Fig:a
- @fig:none, @fig:none and \ref{fig:none}
- @Fig:nowhere
- A note.[^1]

[^1]: In a note, @eq:a.
