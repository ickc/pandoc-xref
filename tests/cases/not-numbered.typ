= One
<one>
#block[
#strong[Theorem 0.1.] #emph[First.]

] <thm:a>
= Two
<two>
#block[
#strong[Theorem 0.2.] #emph[Second.]

] <thm:b>
Theorem~#link(<thm:a>)[0.1] and Theorem~#link(<thm:b>)[0.2].
%% [pandoc-xref] warning: theorems are numbered within sections that are not numbered, so their numbers start with 0 as in LaTeX; number the sections (--number-sections)
