---
title: Options
documentclass: report
xref:
  within: chapter
  equation:
    reference: equation
  figure:
    name: Abbildung
    reference: fig.
---

@fig:a, @Fig:a, figs. [-@fig:a; -@fig:b], Figs. [-@Fig:a; -@Fig:b], equations [-@eq:a; -@eq:b], @tbl:a.
%% [pandoc-xref-port] warning: figureTemplate has nothing in its place, and is dropped
%% [pandoc-xref-port] ported [@fig:a; @fig:b]: figs. [-@fig:a; -@fig:b]
%% [pandoc-xref-port] ported [@Fig:a; @Fig:b]: Figs. [-@Fig:a; -@Fig:b]
%% [pandoc-xref-port] ported [@eq:a; @eq:b]: equations [-@eq:a; -@eq:b]
