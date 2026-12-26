---
title: A short report
xref:
  within: section
  figure: {reference: figure}
  table: {reference: table}
  equation: {reference: equation}
  listing: {reference: listing}
  section: {reference: section}
  algorithm: {name: Algorithm, reference: algorithm}
amsthm:
  plain:
    - Proposition
  parent_counter: section
---

# Introduction {#sec:introduction}

We fit a line to the points in @fig:points, by @eq:model. How is in @sec:method,
and what came of it in @tbl:results. We thank those in @sec:thanks.

![The points, as measured](../examples/points.png){#fig:points width=50%}

# Method {#sec:method}

The model is a line,

[$$y = a x + b,$$]{#eq:model}

and the parameters are those with the least sum of squares:

$$\begin{align}
a &= \frac{\sum_i (x_i - \bar x)(y_i - \bar y)}{\sum_i (x_i - \bar x)^2}, \label{eq:slope} \\
b &= \bar y - a \bar x. \label{eq:intercept}
\end{align}$$

::: {#prp:centre .Proposition}
[The centre]{.info} The line goes through $(\bar x, \bar y)$.
:::

::: proof
Put \eqref{eq:intercept} in @eq:model.
:::

@Fig:both has both, and @lst:fit is the program.

::: {#lst:fit .listing}
```python
a = ((x - x.mean()) * (y - y.mean())).sum() / ((x - x.mean()) ** 2).sum()
b = y.mean() - a * x.mean()
```

The parameters, by \eqref{eq:slope} and \eqref{eq:intercept}.
:::

::: {#alg:fit .algorithm}
1.  Measure.
2.  Run @lst:fit.
3.  Look at @fig:line, and if it is wrong go to 1.

What we did.
:::

# Results {#sec:results}

::: {#fig:both .figure}
![The points](../examples/points.png){#fig:data width=45%}
![The line](../examples/curve.png){#fig:line width=45%}

The points, and the line through them.
:::

| Parameter | Value |
| --------- | ----: |
| $a$       |   0.5 |
| $b$       |   1.0 |

: The parameters of @eq:model {#tbl:results}

By @prp:centre ("\nameref{prp:centre}"), the values in @tbl:results
[see also @fig:line] are not independent. They are from @alg:fit.

# Acknowledgements {#sec:thanks .unnumbered}

To those who measured.
