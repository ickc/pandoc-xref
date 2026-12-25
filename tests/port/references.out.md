By @fig:a, @fig:a, [-@fig:a], @fig:a, @fig:a, Panel [-@fig:a], @fig:a, left, @fig:a left, Figures [-@fig:a; -@fig:b], Figures [-@fig:a; -@fig:b], [-@fig:a; -@fig:b], @fig:a, @eq:a, [@fig:a; @knuth], [@knuth], @knuth, @eq:thm, [@eq:thm] and [-@eq:a].

[$$a = b$$]{#eq:a}

[$$c$$]{#eq:c}, in the text.

[$$d \tag{D}$$]{#eq:d}

![A](a.png){#fig:a}

![B](a.png){#fig:b}

::: {#eq:thm .Theorem}
A theorem with an equation's id is no equation.
:::
%% [pandoc-xref-port] ported [@fig:a]: @fig:a
%% [pandoc-xref-port] ported @Fig:a: @fig:a
%% [pandoc-xref-port] ported [@Fig:a]: @fig:a
%% [pandoc-xref-port] ported [Panel @fig:a]: Panel [-@fig:a]
%% [pandoc-xref-port] ported [@fig:a, left]: @fig:a, left
%% [pandoc-xref-port] ported @fig:a [left]: @fig:a left
%% [pandoc-xref-port] ported [@fig:a; @fig:b]: Figures [-@fig:a; -@fig:b]
%% [pandoc-xref-port] ported [@Fig:a; @Fig:b]: Figures [-@fig:a; -@fig:b]
%% [pandoc-xref-port] ported [@fig:a; @eq:a]: @fig:a, @eq:a
%% [pandoc-xref-port] warning: [@fig:a; @knuth] mixes references and other keys, and is left as it is
%% [pandoc-xref-port] ported @eq:a: [-@eq:a]
