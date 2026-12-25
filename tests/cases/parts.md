<!-- pandoc: -s -N --top-level-division=part -->
---
documentclass: book
xref:
  top-level-division: part
---

# One {#sec:part}

![A](a.png){#fig:a}

## Chapter {#sec:chapter}

![B](a.png){#fig:b}

::: {#lst:a .listing}
~~~
code
~~~

A listing.
:::

### Section {#sec:section}

@fig:a, @fig:b, @lst:a, @sec:part, @sec:chapter, @sec:section.
