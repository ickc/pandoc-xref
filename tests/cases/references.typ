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
<fig:b>

​$ a = b #h(2em)\(1\) $<eq:a>

#block[
#strong[Theorem 1.] #emph[Italic: Figure~#link(<fig:a>)[1], (Figure~#link(<fig:a>)[1]), (#link(<eq:a>)[1]), (see #emph[really] Figure~#link(<fig:a>)[1], left) and] $ c #h(2em)\(2\) $<eq:c>#emph[.]

] <thm:a>
- Figure~#link(<fig:a>)[1]
- \(Figure~#link(<fig:a>)[1])
- #link(<fig:a>)[1]
- \(#link(<eq:a>)[1])
- \(see Figure~#link(<fig:a>)[1], left)
- Figure~#link(<fig:a>)[1] (left)
- #link(<fig:a>)[1] (left), #link(<fig:a>)[1] (left\; Figure~#link(<fig:b>)[2]) and #link(<fig:a>)[1], left
- \(Figure~#link(<fig:a>)[1]\; Figure~#link(<fig:b>)[2])
- Figures #link(<fig:a>)[1], #link(<fig:b>)[2]
- Figure~#link(<fig:a>)[1] (Figure~#link(<fig:b>)[2])
- \(Figure~#link(<fig:a>)[1]\; Theorem~#link(<thm:a>)[1])
- #link(<fig:a>)[1], (#link(<eq:a>)[1]) and #link(<eq:a>)[1]
- @knuth and #cite(<knuth>, form: "prose")
- @fig:a@knuth
- Figure~#link(<fig:a>)[1]
- #cite(<fig:none>, form: "prose"), #cite(<fig:none>, form: "prose") and
- #cite(<Fig:nowhere>, form: "prose")
- A note.#footnote[In a note, Equation~\(#link(<eq:a>)[1]).]
%% [pandoc-xref] warning: a citation mixes ids of this document with other keys, and is left to citeproc: [@fig:a; @knuth]
%% [pandoc-xref] warning: @fig:none: nothing numbered in this document has this id
%% [pandoc-xref] warning: @Fig:nowhere: nothing numbered in this document has this id
