::: {#fig:rows}
![[(a)]{.xref-label} Left, by Equation ([1](#eq:a))](a.png){#fig:l alt="Left, by Equation (1)" width="50%"}

![[(b)]{.xref-label}](b.png){#fig:r width="50%"}

![[(c)]{.xref-label} Below](c.png){#below alt="Below" width="30%"}

[Figure 1:]{.xref-label} Two rows, *of three*.
:::

::: {#fig:shared}
![](a.png)

![](b.png)

![](c.png)

[Figure 2:]{.xref-label} Images with no captions and no ids are no subfigures.
:::

![[Figure 3:]{.xref-label} A long caption of one image.](a.png){#fig:one alt="What it shows, for who cannot see it" width="20%"}

::: {#fig:text}
Some text is a figure too, [$$a\qquad(1)$$]{#eq:a} included.

- a list

[Figure 4:]{.xref-label} Its caption.
:::

::: {#fig:none .figure}
![[Figure 5:]{.xref-label} No caption paragraph](a.png){alt="No caption paragraph"}
:::

Figure [1](#fig:rows), Figure [1a](#fig:l), Figure [1b](#fig:r), Figure [1c](#below), Figure [2](#fig:shared), Figure [3](#fig:one), Figure [4](#fig:text).
%% [pandoc-xref] warning: the figure fig:none has no caption, a paragraph that ends it, and gets no number
