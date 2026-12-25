<!-- pandoc: -N -->

# Not counted {#sec:none .unnumbered}

# Counted {#sec:one}

![Not counted](a.png){#fig:none .unnumbered}

![Counted](a.png){#fig:a}

| a | b |
|---|---|
| 1 | 2 |

: Not counted {#tbl:none .unnumbered}

| a | b |
|---|---|
| 1 | 2 |

: Counted {#tbl:a}

[$$a$$]{#eq:none .unnumbered}

[$$b$$]{#eq:b}

::: {#fig:rows .figure .unnumbered}
![Left](a.png){#fig:l}
![Right](b.png)

Not counted.
:::

@sec:one, @fig:a, @tbl:a, @eq:b; @sec:none, @fig:none, @fig:l.
