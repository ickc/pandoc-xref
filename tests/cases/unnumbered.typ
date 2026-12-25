#heading(level: 1, numbering: none)[Not counted]
<sec:none>
= Counted
<sec:one>
#figure(image("a.png", alt: "Not counted"),
  caption: [
    Not counted
  ]
)
<fig:none>

#figure(image("a.png", alt: "Counted"),
  caption: [
    Figure~1: Counted
  ]
)
<fig:a>

#figure(
  align(center)[#table(
    columns: 2,
    align: (auto,auto,),
    table.header([a], [b],),
    table.hline(),
    [1], [2],
  )]
  , caption: [Not counted]
  , kind: table
  )
<tbl:none>

#figure(
  align(center)[#table(
    columns: 2,
    align: (auto,auto,),
    table.header([a], [b],),
    table.hline(),
    [1], [2],
  )]
  , caption: [Table~1: Counted]
  , kind: table
  )
<tbl:a>

​$ a $<eq:none>

​$ b #h(2em)\(1\) $<eq:b>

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
    Not counted.
  ]
)
<fig:rows>

Section~#link(<sec:one>)[1], Figure~#link(<fig:a>)[1], Table~#link(<tbl:a>)[1], Equation~\(#link(<eq:b>)[1])\; #cite(<sec:none>, form: "prose"), #cite(<fig:none>, form: "prose"), #cite(<fig:l>, form: "prose").
%% [pandoc-xref] warning: a reference to sec:none, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to fig:none, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
%% [pandoc-xref] warning: a reference to fig:l, which has no number; LaTeX prints the last number before it, other output leaves it unresolved
