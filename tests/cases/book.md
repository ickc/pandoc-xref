<!-- pandoc: -s -N -->
---
title: A book
documentclass: book
xref:
  figure: {name: Fig.}
  table: {within: none}
---

![Before the first chapter](a.png){#fig:zero}

# One {#ch:one}

![A](a.png){#fig:a}

[$$a$$]{#eq:a}

| a | b |
|---|---|
| 1 | 2 |

: A {#tbl:a}

## A section {#sec:a}

# Two

![B](a.png){#fig:b}

| a | b |
|---|---|
| 1 | 2 |

: B {#tbl:b}

::: {#lst:a .listing}
~~~
code
~~~

A listing.
:::

@fig:zero, @fig:a, @fig:b, @eq:a, @tbl:b, @lst:a, @ch:one, @sec:a.
