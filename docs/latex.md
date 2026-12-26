---
title: For LaTeX users
name: pandoc-xref
description: Write figures, tables, equations, listings, sections and theorems with numbers and cross-references in pandoc's Markdown, for the filter pandoc-xref (or pandoc-amsthm, for theorems alone). Each LaTeX construct with the Markdown that replaces it.
---

If you know LaTeX, you know this filter: what it numbers, and what a reference
is, are LaTeX's `\label` and `\ref`. Below, each LaTeX construct is followed by
the Markdown to write instead. In LaTeX that becomes the same commands again. In
HTML, Word, EPUB and every other format, you get the same numbers.

So do not write LaTeX's environments for these: pandoc drops raw LaTeX from
other formats. Formulas are the exception, and `\ref`, `\eqref` and `\nameref`.

```sh
pandoc --filter pandoc-xref --citeproc --number-sections paper.md -o paper.pdf
```

(This page is short on purpose. Its
[source](https://raw.githubusercontent.com/ickc/pandoc-xref/main/docs/latex.md)
works as it is as a `SKILL.md`, to teach the syntax to an agent.)

# The preamble

LaTeX:

```latex
\usepackage{amsthm}
\theoremstyle{plain}
\newtheorem{Theorem}{Theorem}
\newtheorem{Lemma}[Theorem]{Lemma}
\newtheorem{Corollary}[Theorem]{Corollary}
\newtheorem{Proposition}{Proposition}
\newtheorem{Conjecture}[Proposition]{Conjecture}
\theoremstyle{definition}
\newtheorem{Definition}{Definition}
\theoremstyle{remark}
\newtheorem{Case}{Case}
```

Markdown, in the metadata at the top of the document. These are the recommended
settings, to copy as they are:

```yaml
xref: true
amsthm:
  plain:
    - Theorem:
        - Lemma
        - Corollary
    - Proposition:
        - Conjecture
  definition:
    - Definition
  remark:
    - Case
```

`amsthm` declares the theorems: a style, the names in it, and under a name those
that share its counter. `xref: true` is for the rest, which needs no
declaring. For settings, a map takes the place of `true`.

# Sections

```latex
\section{Method}\label{sec:method}
\section*{Thanks}\label{sec:thanks}
```

```markdown
# Method {#sec:method}

# Thanks {#sec:thanks .unnumbered}
```

# Figures

```latex
\begin{figure}
  \centering
  \includegraphics[width=0.5\linewidth]{fit.png}
  \caption{The fit}\label{fig:fit}
\end{figure}
```

An image alone in its paragraph:

```markdown
![The fit](fit.png){#fig:fit width=50%}
```

Subfigures:

```latex
\begin{figure}
  \begin{subfigure}[t]{0.45\linewidth}
    \includegraphics{a.png}
    \caption{Before}\label{fig:before}
  \end{subfigure}
  \begin{subfigure}[t]{0.45\linewidth}
    \includegraphics{b.png}
    \caption{After}\label{fig:after}
  \end{subfigure}
  \caption{The two of them.}\label{fig:both}
\end{figure}
```

A div that ends with its caption. Images in one paragraph are a row:

```markdown
::: {#fig:both .figure}
![Before](a.png){#fig:before width=45%}
![After](b.png){#fig:after width=45%}

The two of them.
:::
```

For `\caption*`, give the class `unnumbered`: `![No number](a.png){.unnumbered}`.

# Tables

```latex
\begin{table}
  \caption{The results}\label{tbl:results}
  \begin{tabular}{lr}
    Parameter & Value \\
    $a$ & 0.5 \\
  \end{tabular}
\end{table}
```

```markdown
| Parameter | Value |
| --------- | ----: |
| $a$       |   0.5 |

: The results {#tbl:results}
```

# Equations

```latex
\begin{equation}\label{eq:energy}
E = mc^2
\end{equation}
```

The brackets hold the formula, and the braces its label:

```markdown
[$$E = mc^2$$]{#eq:energy}
```

With no label it has no number, as `\[ … \]`:

```latex
\[x = y\]
```

```markdown
$$x = y$$
```

Several rows are LaTeX's own, labels and all:

```latex
\begin{align}
a &= b \label{eq:first} \\
c &= d \notag \\
e &= f \tag{A} \label{eq:last}
\end{align}
```

```markdown
$$\begin{align}
a &= b \label{eq:first} \\
c &= d \notag \\
e &= f \tag{A} \label{eq:last}
\end{align}$$
```

# Listings, algorithms and other floats

```latex
\begin{listing}
  …
  \caption{Sorting}\label{lst:sort}
\end{listing}
```

A div, as for subfigures, with its caption at the end:

````markdown
::: {#lst:sort .listing}
```python
sorted(x)
```

Sorting
:::
````

A float of another kind takes a line in the metadata, `algorithm: Algorithm`
under `xref`, where newfloat has
`\DeclareFloatingEnvironment[name=Algorithm]{algorithm}`. It is then a div with
the class `algorithm`.

# Theorems and proofs

```latex
\begin{Theorem}[Euler]\label{thm:euler}
For real $x$, $e^{ix} = \cos x + i \sin x$.
\end{Theorem}

\begin{proof}
Compare the series.
\end{proof}

\begin{proof}[Another proof]
Differentiate:
\[f'(x) = 0. \qedhere\]
\end{proof}
```

The environment is the class, the label is the id, and the note is a span with
the class `info`:

```markdown
::: {#thm:euler .Theorem}
[Euler]{.info} For real $x$, $e^{ix} = \cos x + i \sin x$.
:::

::: proof
Compare the series.
:::

::: proof
[Another proof]{.info} Differentiate:
$$f'(x) = 0. \qedhere$$
:::
```

| In LaTeX's preamble | Under `amsthm` in the metadata |
| ------------------- | ------------------------------ |
| `\newtheorem*{Remark}{Remark}` | `Remark\*` in the list of names |
| `\newtheorem{KL}{Klein's Lemma}` | `KL` in the list, and `name_to_text: {KL: Klein's Lemma}` |
| `\newtheorem{Theorem}{Theorem}[section]` | `parent_counter: section` |
| `\swapnumbers` | `swapnumbers: true` |
| `\renewcommand{\qedsymbol}{$\blacksquare$}` | `qed_symbol: $\blacksquare$` |
| `\newtheoremstyle` | `styles`: see [pandoc-amsthm](https://ickc.github.io/pandoc-amsthm/#styles) |

# References

A reference is written as a citation of the label. `@` is the name and the
number, brackets are parentheses, and `-` leaves the name out:

| LaTeX | Markdown | Gives |
| ----- | -------- | ----- |
| `Figure~\ref{fig:fit}`, `\autoref{fig:fit}` | `@fig:fit` | Figure 1 |
| `(Figure~\ref{fig:fit})` | `[@fig:fit]` | (Figure 1) |
| `(see Figure~\ref{fig:fit}, left)` | `[see @fig:fit, left]` | (see Figure 1, left) |
| `Figure~\ref{fig:before}` | `@fig:before` | Figure 2a |
| `Figures~\ref{fig:fit} and~\ref{fig:both}` | `Figures [-@fig:fit] and [-@fig:both]` | Figures 1 and 2 |
| `\ref{fig:fit}` | `\ref{fig:fit}` | 1 |
| `Equation~\eqref{eq:energy}` | `@eq:energy` | Equation (1) |
| `\eqref{eq:energy}` | `\eqref{eq:energy}` | (1) |
| `Theorem~\ref{thm:euler}` | `@thm:euler` | Theorem 1 |
| `Section~\ref{sec:method}` | `@sec:method` | Section 1 |
| `\nameref{sec:method}` | `\nameref{sec:method}` | Method |
| `\nameref{sec:thanks}` | `@sec:thanks` | Thanks |

The name comes from what the label is on, not from the `fig:` in it. A theorem's
is as it was declared. `@knuth` and `[@knuth]`, of a bibliography, are
`\textcite` and `\parencite`, and are pandoc's, not this filter's.

For lower case in the middle of a sentence, as cleveref's `\cref` has it, say so of
each kind in the metadata, in place of `xref: true`:

```yaml
xref:
  figure: {reference: figure}
  table: {reference: table}
  equation: {reference: equation}
  listing: {reference: listing}
  section: {reference: section}
  chapter: {reference: chapter}
```

`@fig:fit` is then `\cref{fig:fit}`, "figure 1", and `@Fig:fit` is
`\Cref{fig:fit}`, "Figure 1".

# Counters and names

| In LaTeX's preamble | Under `xref` in the metadata |
| ------------------- | ---------------------------- |
| `\counterwithin{equation}{section}` | `equation: {within: section}` |
| the same for every counter | `within: section` |
| `\counterwithout{figure}{chapter}` | `figure: {within: none}` |
| `\renewcommand{\figurename}{Fig.}` | `figure: {name: Fig.}` |

# What has no counterpart

- `\pageref`, and ranges of references: write "Figures 1 to 3" as
  `Figures [-@fig:a] to [-@fig:c]`.
- `\listoffigures` and `\listoftables`: pandoc's `lof: true` and `lot: true`, in
  LaTeX alone.
- `\appendix`: in LaTeX alone.
- `[htbp]`, `\centering` and the like. Where a float goes is LaTeX's business,
  and other formats have no floats.
