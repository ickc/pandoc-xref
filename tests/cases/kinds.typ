= One
<sec:one>
#figure(image("a.png", width: 30.0%, alt: "A caption"),
  caption: [
    Figure~1: A caption
  ]
)
<fig:a>

#figure(image("a.png", alt: "No id, but a caption, and so a number"),
  caption: [
    Figure~2: No id, but a caption, and so a number
  ]
)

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

​$ a = b #h(2em)\(1\) $<eq:a>

$ c = d $

#figure([```
  sorted(x)
  ```

  ],
  caption: [
    Listing~1: Sorting, with #emph[markup] and Figure~#link(<fig:a>)[1].
  ]
)
<lst:a>

== Two
<sec:two>
By Figure~#link(<fig:a>)[1], Table~#link(<tbl:a>)[1], Equation~\(#link(<eq:a>)[1]), Listing~#link(<lst:a>)[1], Section~#link(<sec:one>)[1] and Section~#link(<sec:two>)[1.1].
