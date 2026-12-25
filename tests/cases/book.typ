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
  title: [A book],
  abstract-title: [Abstract],
  sectionnumbering: "1.1.1.1.1",
  pagenumbering: "1",
  cols: 1,
  doc,
)


#figure(image("a.png", alt: "Before the first chapter"),
  caption: [
    Fig.~1: Before the first chapter
  ]
)
<fig:zero>

= One
<ch:one>
#figure(image("a.png", alt: "A"),
  caption: [
    Fig.~1.1: A
  ]
)
<fig:a>

​$ a #h(2em)\(1.1\) $<eq:a>

#figure(
  align(center)[#table(
    columns: 2,
    align: (auto,auto,),
    table.header([a], [b],),
    table.hline(),
    [1], [2],
  )]
  , caption: [Table~1: A]
  , kind: table
  )
<tbl:a>

== A section
<sec:a>
= Two
<two>
#figure(image("a.png", alt: "B"),
  caption: [
    Fig.~2.1: B
  ]
)
<fig:b>

#figure(
  align(center)[#table(
    columns: 2,
    align: (auto,auto,),
    table.header([a], [b],),
    table.hline(),
    [1], [2],
  )]
  , caption: [Table~2: B]
  , kind: table
  )
<tbl:b>

#figure([```
  code
  ```

  ],
  caption: [
    Listing~2.1: A listing.
  ]
)
<lst:a>

Fig.~#link(<fig:zero>)[1], Fig.~#link(<fig:a>)[1.1], Fig.~#link(<fig:b>)[2.1], Equation~\(#link(<eq:a>)[1.1]), Table~#link(<tbl:b>)[2], Listing~#link(<lst:a>)[2.1], Chapter~#link(<ch:one>)[1], Section~#link(<sec:a>)[1.1].
