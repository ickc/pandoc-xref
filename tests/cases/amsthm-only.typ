= One
<sec:one>
#figure(image("a.png", alt: "Not ours: the metadata has only amsthm"),
  caption: [
    Not ours: the metadata has only `amsthm`
  ]
)
<fig:a>

​$ a $<eq:a>

#block[
#strong[Theorem 1.] #emph[A theorem.]

] <thm:a>
Theorem~#link(<thm:a>)[1], but #cite(<fig:a>, form: "prose"), #cite(<eq:a>, form: "prose") and #cite(<sec:one>, form: "prose").
