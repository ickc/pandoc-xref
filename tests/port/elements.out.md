::: {#fig:rows .figure}
![Left](a.png){#fig:l width="50%"} ![Right](b.png){width="50%"}

Both.
:::

  a   b
  --- ---
  1   2

  : A table whose id is the div's. {#tbl:a}

::: wide
  a   b
  --- ---
  1   2

  : The div has more to say. {#tbl:b}
:::

::: {#lst:a .listing}
``` python
sorted(x)
```

Sorting, by default
:::

``` {#lst:b .python}
no caption
```

  a   b
  --- ---
  1   2

  : As it was {#tbl:c}
%% [pandoc-xref-port] warning: lst:b: a listing with no caption gets no number
