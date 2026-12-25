#set terms(hanging-indent: 1.5em)

#set table(
  inset: 6pt,
  stroke: none
)

#let horizontalRule = line(start: (25%,0%), end: (75%,0%))
// Polyfill divider to allow compiling with typst < 0.15:
#let divider = if "divider" in std { divider } else { horizontalRule }

#show figure.where(
  kind: table
): set figure.caption(position: top)

#show figure.where(
  kind: image
): set figure.caption(position: bottom)

#let content-to-string(content) = {
  if content.has("text") {
    content.text
  } else if content.has("children") {
    content.children.map(content-to-string).join("")
  } else if content.has("body") {
    content-to-string(content.body)
  } else if content == [ ] {
    " "
  }
}
#let conf(
  title: none,
  subtitle: none,
  authors: (),
  keywords: (),
  date: none,
  abstract-title: none,
  abstract: none,
  thanks: none,
  cols: 1,
  margin: (x: 1.25in, y: 1.25in),
  paper: "us-letter",
  lang: "en",
  region: "US",
  font: none,
  fontsize: 11pt,
  mathfont: none,
  codefont: none,
  linestretch: 1,
  sectionnumbering: none,
  linkcolor: none,
  citecolor: none,
  filecolor: none,
  pagenumbering: "1",
  doc,
) = {
  set document(
    title: title,
    keywords: keywords,
  )
  set document(
      author: authors.map(author => content-to-string(author.name)).join(", ", last: " & "),
  ) if authors != none and authors != ()
  set page(
    paper: paper,
    margin: margin,
    numbering: pagenumbering,
    columns: cols
  )

  set par(
    justify: true,
    leading: linestretch * 0.65em
  )
  set text(lang: lang,
           region: region,
           size: fontsize)

  set text(font: font) if font != none
  show math.equation: set text(font: mathfont) if mathfont != none
  show raw: set text(font: codefont) if codefont != none

  set heading(numbering: sectionnumbering)

  show link: set text(fill: rgb(content-to-string(linkcolor))) if linkcolor != none
  show ref: set text(fill: rgb(content-to-string(citecolor))) if citecolor != none
  show link: this => {
    if filecolor != none and type(this.dest) == label {
      text(this, fill: rgb(content-to-string(filecolor)))
    } else {
      text(this)
    }
  }

  if title != none {
    place(top, float: true, scope: "parent", clearance: 4mm, block(below: 1em, width: 100%)[
      #if title != none {
        align(center, block[
            #text(weight: "bold", size: 1.5em, hyphenate: false)[#title #if thanks != none {
                footnote(thanks, numbering: "*")
                counter(footnote).update(n => n - 1)
              }]
            #(
              if subtitle != none {
                parbreak()
                text(weight: "bold", size: 1.25em, hyphenate: false)[#subtitle]
              }
             )])
      }

      #if authors != none and authors != [] {
        let count = authors.len()
        let ncols = calc.min(count, 3)
        grid(
          columns: (1fr,) * ncols,
          row-gutter: 1.5em,
          ..authors.map(author => align(center)[
            #author.name \
            #author.affiliation \
            #author.email
          ])
        )
      }

      #if date != none {
        align(center)[#block(inset: 1em)[
            #date
          ]]
      }

      #if abstract != none {
        block(inset: 2em)[
          #text(weight: "semibold")[#abstract-title] #h(1em) #abstract
        ]
      }
    ])
  }
  doc
}
#set figure(numbering: none)

#show: doc => conf(
  title: [Within],
  abstract-title: [Abstract],
  sectionnumbering: "1.1.1.1.1",
  pagenumbering: "1",
  cols: 1,
  doc,
)


#figure(image("a.png", alt: "Before the first section"),
  caption: [
    Figure~0.1: Before the first section
  ]
)
<fig:zero>

= One
<one>
#figure(image("a.png", alt: "A"),
  caption: [
    Figure~1.1: A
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
  , caption: [Table~1.0.1: A]
  , kind: table
  )
<tbl:a>

​$ a #h(2em)\(1\) $<eq:a>

== Sub
<sub>
#figure(
  align(center)[#table(
    columns: 2,
    align: (auto,auto,),
    table.header([a], [b],),
    table.hline(),
    [1], [2],
  )]
  , caption: [Table~1.1.1: B]
  , kind: table
  )
<tbl:b>

#figure(image("a.png", alt: "B"),
  caption: [
    Figure~1.2: B
  ]
)
<fig:b>

#heading(level: 1, numbering: none)[Not numbered]
<not-numbered>
#figure(image("a.png", alt: "C"),
  caption: [
    Figure~1.3: C
  ]
)
<fig:c>

= Two
<two>
#figure(image("a.png", alt: "D"),
  caption: [
    Figure~2.1: D
  ]
)
<fig:d>

​$ b #h(2em)\(2\) $<eq:b>

#figure([+ Do this.

  ],
  caption: [
    Alg.~2.1: The caption.
  ]
)
<alg:a>

Figure~#link(<fig:zero>)[0.1], Figure~#link(<fig:a>)[1.1], Figure~#link(<fig:b>)[1.2], Figure~#link(<fig:c>)[1.3], Figure~#link(<fig:d>)[2.1], Table~#link(<tbl:a>)[1.0.1], Table~#link(<tbl:b>)[1.1.1], Equation~\(#link(<eq:a>)[1]), Equation~\(#link(<eq:b>)[2]), algorithm~#link(<alg:a>)[2.1].
