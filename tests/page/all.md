---
xref:
  within: section
  table: {within: none}
amsthm:
  plain: [Theorem, {Lemma: [Claim]}]
  remark: ['Remark\*']
  parent_counter: section
---

# One {#sec:one}

![A caption, by @fig:b](a.png){#fig:a}

::: {#fig:rows .figure}
![Left](a.png){#fig:l width=50%}
![Right](b.png)

Both.
:::

| a | b |
|---|---|
| 1 | 2 |

: Of a table {#tbl:a}

[$$a = b$$]{#eq:a}

$$\begin{align} no &= id \end{align}$$

$$\begin{align} a &= b \label{eq:x} \\ c &= d \label{eq:y} \end{align}$$

::: {#lst:a .listing}
~~~python
sorted(x)
~~~

Sorting.
:::

# Not *counted*,^[A note.] as @fig:a {#sec:none .unnumbered}

![Without a number](a.png){#fig:none .unnumbered}

::: {#thm:a .Theorem}
By @fig:a, [$$c$$]{#eq:c}.
:::

::: {#cl:a .Claim}
[Of *whom*]{.info}
Shares a counter.
:::

::: Remark
Without a number.
:::

[see *really* @fig:a, left], [-@eq:a], [@thm:a; @knuth], \ref{fig:a}, \eqref{eq:a} and @sec:one.

####### Deeper than HTML has {#sec:deep}

\begin{align} g &= h \label{eq:raw} \end{align}

\begin{equation} i \end{equation}

Raw TeX: @eq:raw.

Titles: @sec:none, \nameref{fig:none}, \nameref{cl:a}. A capital: @Fig:a, [-@Fig:a].
