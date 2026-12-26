#figure(image("a.png", alt: "A"),
  caption: [
    Figure~1: A
  ]
)
<fig:a>

#figure(image("a.png", alt: "B"),
  caption: [
    Figure~2: B
  ]
)
<Fig:b>

#figure(image("a.png", alt: "C"),
  caption: [
    Figure~3: C
  ]
)
<fig:b>

​$ a = b #h(2em)\(1\) $<eq:a>

- Fig.~#link(<fig:a>)[1], fig.~#link(<fig:a>)[1]
- \(Fig.~#link(<fig:a>)[1]), #link(<fig:a>)[1], (see Fig.~#link(<fig:a>)[1], left)
- Fig.~#link(<fig:a>)[1] (and fig.~#link(<fig:a>)[1])
- Élément~\(#link(<eq:a>)[1])
- there as it is written: fig.~#link(<Fig:b>)[2], fig.~#link(<fig:b>)[3]
- #cite(<Fig:none>, form: "prose"), #cite(<Knuth>, form: "prose")
%% [pandoc-xref] warning: @Fig:none: nothing numbered in this document has this id
