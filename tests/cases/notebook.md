---
xref: true
---

The one form that pandoc chose:

:::: {.output .execute_result execution_count="1"}
```{=latex}
\begin{align}
a & = b \label{eq:chosen}
\end{align}
```
::::

All of them, left as they are:

:::: {.output .execute_result execution_count="2"}
```{=html}
<p>c = d</p>
```

```{=latex}
\begin{align}
c & = d \label{eq:kept}
\end{align}
```

    c = d
::::

The next is \eqref{eq:next}, after \eqref{eq:chosen}:

\begin{equation}
e = f \label{eq:next}
\end{equation}

# Part a

# Part b

::: {#part-a}
:::

## Part {#part-b}
