![[Figure 1:]{.xref-label} A](a.png){#fig:a alt="A"}

![[Figure 2:]{.xref-label} B](a.png){#fig:b alt="B"}

[$$a = b\qquad(1)$$]{#eq:a}

::: {#thm:a .Theorem .amsthm .amsthm-plain}
[**Theorem 1.**]{.amsthm-title} *Italic: Figure [1](#fig:a), (Figure [1](#fig:a)), ([1](#eq:a)), (see *really* Figure [1](#fig:a), left) and* [$$c\qquad(2)$$]{#eq:c}*.*
:::

- Figure [1](#fig:a)
- (Figure [1](#fig:a))
- [1](#fig:a)
- ([1](#eq:a))
- (see Figure [1](#fig:a), left)
- Figure [1](#fig:a) (left)
- [1](#fig:a) (left), [1](#fig:a) (left; Figure [2](#fig:b)) and [1](#fig:a), left
- (Figure [1](#fig:a); Figure [2](#fig:b))
- Figures [1](#fig:a), [2](#fig:b)
- Figure [1](#fig:a) (Figure [2](#fig:b))
- (Figure [1](#fig:a); Theorem [1](#thm:a))
- [1](#fig:a), ([1](#eq:a)) and [1](#eq:a)
- [@knuth] and @knuth
- [@fig:a; @knuth]
- Figure [1](#fig:a)
- @fig:none, @fig:none and `\ref{fig:none}`{=tex}
- @Fig:nowhere
- A note.[^1]

[^1]: In a note, Equation ([1](#eq:a)).
%% [pandoc-xref] warning: a citation mixes ids of this document with other keys, and is left to citeproc: [@fig:a; @knuth]
%% [pandoc-xref] warning: @fig:none: nothing numbered in this document has this id
%% [pandoc-xref] warning: @Fig:nowhere: nothing numbered in this document has this id
