#figure([#grid(columns: (50%, 50%), align: bottom, [
  #figure(image("a.png", width: 100.0%, alt: "Left, by Equation (1)"),
    caption: [
      \(a) Left, by Equation~\(#link(<eq:a>)[1])
    ]
  )
  <fig:l>

  ], [
  #figure(image("b.png", width: 100.0%),
    caption: [
      \(b)
    ]
  )
  <fig:r>

  ])
  #figure(image("c.png", width: 30.0%, alt: "Below"),
    caption: [
      \(c) Below
    ]
  )
  <below>

  ],
  caption: [
    Figure~1: Two rows, #emph[of three].
  ]
)
<fig:rows>

#figure([#grid(columns: (32%, 32%, 32%), align: bottom, [
  #box(image("a.png"))
  ], [
  #box(image("b.png"))
  ], [
  #box(image("c.png"))
  ])],
  caption: [
    Figure~2: Images with no captions and no ids are no subfigures.
  ]
)
<fig:shared>

#figure(image("a.png", width: 20.0%, alt: "What it shows, for who cannot see it"),
  caption: [
    Figure~3: A long caption of one image.
  ]
)
<fig:one>

#figure([Some text is a figure too, $ a #h(2em)\(1\) $<eq:a> included.

  - a list

  ],
  caption: [
    Figure~4: Its caption.
  ]
)
<fig:text>

#block[
#figure(image("a.png", alt: "No caption paragraph"),
  caption: [
    Figure~5: No caption paragraph
  ]
)

] <fig:none>
Figure~#link(<fig:rows>)[1], Figure~#link(<fig:l>)[1a], Figure~#link(<fig:r>)[1b], Figure~#link(<below>)[1c], Figure~#link(<fig:shared>)[2], Figure~#link(<fig:one>)[3], Figure~#link(<fig:text>)[4].
%% [pandoc-xref] warning: the figure fig:none has no caption, a paragraph that ends it, and gets no number
