<!-- pandoc: -s -N -->
---
title: Within
xref:
  within: section
  table: {within: subsection}
  equation: {within: none}
  algorithm: {name: Alg., reference: algorithm}
---

![Before the first section](a.png){#fig:zero}

# One

![A](a.png){#fig:a}

| a | b |
|---|---|
| 1 | 2 |

: A {#tbl:a}

[$$a$$]{#eq:a}

## Sub

| a | b |
|---|---|
| 1 | 2 |

: B {#tbl:b}

![B](a.png){#fig:b}

# Not numbered {.unnumbered}

![C](a.png){#fig:c}

# Two

![D](a.png){#fig:d}

[$$b$$]{#eq:b}

::: {#alg:a .algorithm}
1. Do this.

The caption.
:::

@fig:zero, @fig:a, @fig:b, @fig:c, @fig:d, @tbl:a, @tbl:b, @eq:a, @eq:b, @alg:a.
