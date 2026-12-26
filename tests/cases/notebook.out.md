The one form that pandoc chose:

::: {.output .execute_result execution_count="1"}
[$$\begin{aligned}
a & = b\qquad(1)\end{aligned}$$]{#eq:chosen}
:::

All of them, left as they are:

::: {.output .execute_result execution_count="2"}
<p>c = d</p>
\begin{align}
c & = d \label{eq:kept}
\end{align}

    c = d
:::

The next is ([2](#eq:next)), after ([1](#eq:chosen)):

[$$e = f\qquad(2)$$]{#eq:next}

# Part a

# Part b

::: {#part-a}
:::

## Part {#part-b}
