::: {#fig:rows .figure}
![Left, by @eq:a](a.png){#fig:l width=50%}
![](b.png){#fig:r width=50%}

![Below](c.png){#below width=30%}

Two rows, *of three*.
:::

::: {#fig:shared .figure}
![](a.png) ![](b.png) ![](c.png)

Images with no captions and no ids are no subfigures.
:::

::: {#fig:one .figure}
![What it shows, for who cannot see it](a.png){width=20%}

A long caption of one image.
:::

::: {#fig:text .figure}
Some text is a figure too, [$$a$$]{#eq:a} included.

- a list

Its caption.
:::

::: {.figure #fig:none}
![No caption paragraph](a.png)
:::

@fig:rows, @fig:l, @fig:r, @below, @fig:shared, @fig:one, @fig:text.
