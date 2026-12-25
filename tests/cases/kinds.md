<!-- pandoc: -N -->

# One {#sec:one}

![A caption](a.png){#fig:a width=30%}

![No id, but a caption, and so a number](a.png)

| a | b |
|---|---|
| 1 | 2 |

: Of a table {#tbl:a}

[$$a = b$$]{#eq:a}

$$c = d$$

::: {#lst:a .listing}
~~~python
sorted(x)
~~~

Sorting, with *markup* and @fig:a.
:::

## Two {#sec:two}

By @fig:a, @tbl:a, @eq:a, @lst:a, @sec:one and @sec:two.
