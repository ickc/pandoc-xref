#heading(level: 1, numbering: none)[Thanks to #emph[all], and $x$]
<sec:thanks>
= Numbered, with a stop.#footnote[A note.]
<sec:one>
#heading(level: 1, numbering: none)[See #link("https://example.org")[a link], a span<in>, fig.~#link(<fig:a>)[1] and #link(<sec:thanks>)[Thanks to #emph[all], and $x$]]
<sec:see>
#heading(level: 1, numbering: none)[After #link(<sec:before>)[Before After \@sec:before]]
<sec:after>
#heading(level: 1, numbering: none)[Before #link(<sec:after>)[After Before \@sec:after]]
<sec:before>
#figure(image("a.png", alt: "Its caption. Two sentences."),
  caption: [
    Figure~1: Its #emph[caption]. Two sentences.
  ]
)
<fig:a>

#figure(image("a.png", alt: "Not counted"),
  caption: [
    Not counted
  ]
)
<fig:none>

#figure([#grid(columns: (48%, 48%), align: bottom, [
  #figure(image("a.png", alt: "Left"),
    caption: [
      \(a) Left
    ]
  )
  <fig:l>

  ], [
  #figure(image("b.png", alt: "Right"),
    caption: [
      \(b) Right
    ]
  )

  ])],
  caption: [
    Figure~2: Both.
  ]
)
<fig:rows>

#figure(
  align(center)[#table(
    columns: 2,
    align: (auto,auto,),
    table.header([a], [b],),
    table.hline(),
    [1], [2],
  )]
  , caption: [Table~1: Of a table]
  , kind: table
  )
<tbl:a>

#figure([Do it.

  ],
  caption: [
    Algorithm~1: Of an algorithm.
  ]
)
<alg:a>

​$ a = b #h(2em)\(1\) $<eq:a>

#block[
#strong[Theorem 1] (Of #emph[Lagrange])#strong[.] #emph[See #link(<sec:one>)[Numbered, with a stop].]

] <thm:a>
#block[
#strong[Fact] (Known)#strong[.] #emph[It is.]

] <fact>
#block[
#strong[Theorem 2.] #emph[No note.]

] <thm:none>
#block[
#emph[Of it]#emph[.] So.$quad square.stroked$

] <prf>
- #link(<sec:thanks>)[Thanks to #emph[all], and $x$], (#link(<sec:thanks>)[Thanks to #emph[all], and $x$]), #link(<sec:thanks>)[Thanks to #emph[all], and $x$], (see #link(<sec:thanks>)[Thanks to #emph[all], and $x$], end)
- #link(<sec:see>)[See a link, a span, fig.~1 and Thanks to #emph[all], and $x$]
- #link(<sec:after>)[After Before \@sec:after] and #link(<sec:before>)[Before After \@sec:before]
- #link(<sec:thanks>)[Thanks to #emph[all], and $x$] and Section~#link(<sec:one>)[1]
-
- #link(<sec:thanks>)[Thanks to #emph[all], and $x$], #link(<sec:one>)[Numbered, with a stop]
- #link(<fig:a>)[Its #emph[caption]. Two sentences], #link(<fig:none>)[Not counted], #link(<fig:rows>)[Both], #link(<fig:l>)[Left]
- #link(<tbl:a>)[Of a table], #link(<alg:a>)[Of an algorithm]
- #link(<thm:a>)[Of #emph[Lagrange]], #link(<fact>)[Known]
- None: , , ,

#figure(image("a.png", alt: "In a description: Thanks to all, and x, Its caption. Two sentences"),
  caption: [
    Figure~3: In a description: #link(<sec:thanks>)[Thanks to #emph[all], and $x$], #link(<fig:a>)[Its #emph[caption]. Two sentences]
  ]
)
%% [pandoc-xref] warning: a reference to sec:before, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to sec:after, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to sec:thanks, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a \nameref to eq:a, which has no title that the filter knows; other output than LaTeX leaves it out
%% [pandoc-xref] warning: a \nameref to thm:none, which has no title that the filter knows; other output than LaTeX leaves it out
%% [pandoc-xref] warning: a \nameref to prf, which has no title that the filter knows; other output than LaTeX leaves it out
