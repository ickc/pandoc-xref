//! The walk that numbers: every numbered thing gets its number, or in LaTeX
//! the commands that make LaTeX number it, and is put in the index.

use panir::{
    Attr, Block, Caption, Ctx, Div, Figure, Filter, Image, Inline, Math, MathType, Order, Span,
    Text,
};

use crate::kinds::Kinds;
use crate::refs::{Entry, Index};
use crate::theorems::Theorems;
use crate::warn;
use crate::writer::Sections;

/// How the output is written.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Output {
    /// LaTeX counts, and we write what a person would.
    Latex,
    Html,
    Typst,
    /// HTML for a page that counts (page.rs).
    Page,
    /// Text, whose writer in pandoc shows no caption of a figure but an
    /// image's: as pandoc has it.
    Plain,
    /// The same, but for the image, whose caption is written.
    Markup,
    Other,
}

/// Displays that amsmath numbers row by row in LaTeX, and nothing else does.
const NUMBERED_ENVIRONMENTS: [&str; 7] = [
    "equation", "align", "gather", "multline", "eqnarray", "alignat", "flalign",
];

pub(crate) struct Numberer {
    pub output: Output,
    /// What is numbered besides theorems, if anything is.
    pub kinds: Option<Kinds>,
    pub theorems: Option<Theorems>,
    pub sections: Sections,
    pub index: Index,
    /// Not in the metadata.
    pub in_body: bool,
    /// Within a figure: the figure's number (none: it has none), and how
    /// many subfigures there were.
    pub inside: Option<(Option<String>, usize)>,
    /// What the header must have.
    pub captions: bool,
    pub subfigures: bool,
    pub styled: bool,
}

/// A notebook's output in all its forms (`--ipynb-output=all`): one thing
/// written several ways, of which whoever asked for them all takes one.
fn is_choice(d: &Div) -> bool {
    d.content.len() > 1
        && d.attr.has_class("output")
        && (d.attr.has_class("execute_result") || d.attr.has_class("display_data"))
}

impl Filter for Numberer {
    fn order(&self) -> Order {
        Order::Topdown
    }

    fn block(&mut self, x: &mut Block, ctx: &mut Ctx) -> Option<Vec<Block>> {
        match x {
            Block::Header(h) if self.output == Output::Page => {
                if self.kinds.is_some() {
                    h.content = vec![crate::page::title(std::mem::take(&mut h.content))];
                }
                if h.attr.has_class("unnumbered") {
                    if self.kinds.is_some() {
                        h.attr.set("data-xref-title", "cited");
                    }
                    return None;
                }
                // (the level too: HTML has a paragraph for a heading of level
                // 7, and may put a heading's attributes on a section)
                h.attr.set("data-xref", format!("section {}", h.level));
                if let Some(kinds) = &self.kinds {
                    h.attr.set("data-xref-name", kinds.heading_name(h.level));
                }
                if let Some(how) = self.theorems.as_ref().and_then(|t| t.heading_as(h)) {
                    h.attr.set("data-xref-theorems", how);
                }
                None
            }
            Block::Header(h) if self.in_body => {
                if let Some(theorems) = &mut self.theorems {
                    theorems.heading(h);
                }
                let kinds = self.kinds.as_ref()?;
                let name = kinds.heading_name(h.level);
                self.index.insert_title(&h.attr.identifier, &h.content);
                if h.attr.has_class("unnumbered") {
                    self.index
                        .insert_unnumbered_heading(&h.attr.identifier, name);
                } else {
                    let number = self.sections.step(h.level);
                    self.index.insert(
                        &h.attr.identifier,
                        Entry {
                            name: name.into(),
                            number: vec![number.into()],
                            parentheses: false,
                        },
                    );
                }
                None
            }
            Block::Div(d) if is_choice(d) => {
                ctx.skip_children();
                None
            }
            Block::Div(d) => self.div(d, ctx),
            Block::RawBlock(r) => {
                if let Some(equation) = self.raw_equation(&r.format, &r.text) {
                    ctx.skip_children();
                    return Some(vec![Block::Para(vec![equation])]);
                }
                self.raw_labels(&r.format, &r.text);
                None
            }
            Block::Figure(f) if self.kinds.is_some() => {
                let figure = std::mem::take(f.as_mut());
                self.float("figure", figure, vec![], ctx)
            }
            Block::Table(t) if self.kinds.is_some() => {
                if is_blank(&t.caption) {
                    return None;
                }
                let class = "table";
                let unnumbered = take_unnumbered(&mut t.attr);
                self.title(&t.attr.identifier, &mut t.caption);
                let number = self.number(class, &t.attr.identifier, unnumbered);
                if self.output != Output::Latex {
                    if number.is_none() {
                        self.mark_title(&mut t.attr);
                    }
                    if let Some(n) = number {
                        self.mark(&mut t.attr, class);
                        self.label(&mut t.caption, class, &n);
                    }
                    return None;
                }
                unnumbered.then(|| {
                    ctx.skip_children();
                    let table = std::mem::replace(x, Block::HorizontalRule);
                    self.uncounted(class, table)
                })
            }
            _ => None,
        }
    }

    fn inline(&mut self, x: &mut Inline, ctx: &mut Ctx) -> Option<Vec<Inline>> {
        self.kinds.as_ref()?;
        match x {
            Inline::Span(span) if !span.attr.identifier.is_empty() => {
                let math = only_display(&span.content)?.to_string();
                let equation = self.equation(&mut span.attr, &math)?;
                ctx.skip_children();
                Some(vec![equation])
            }
            Inline::Math(m) if m.math_type == MathType::DisplayMath => {
                if m.text.contains("\\label") {
                    let math = m.text.to_string();
                    let equation = self.labelled(&math, false)?;
                    ctx.skip_children();
                    return Some(vec![equation]);
                }
                if matches!(self.output, Output::Latex | Output::Page) {
                    m.text = unnumbered_display(&m.text)?.into();
                }
                None
            }
            Inline::RawInline(r) => {
                if let Some(equation) = self.raw_equation(&r.format, &r.text) {
                    ctx.skip_children();
                    return Some(vec![equation]);
                }
                self.raw_labels(&r.format, &r.text);
                None
            }
            _ => None,
        }
    }
}

impl Numberer {
    fn div(&mut self, d: &mut Div, ctx: &mut Ctx) -> Option<Vec<Block>> {
        let latex = self.output == Output::Latex;
        if let Some(theorems) = &mut self.theorems
            && theorems.has(d)
        {
            if self.output == Output::Page
                && let Some((counter, levels)) = theorems.counter(d)
            {
                let ((_, name, ..), _) = theorems.block(d, latex, ctx)?;
                d.attr.set("data-xref", counter);
                d.attr.set("data-xref-name", name);
                if !levels.is_empty() {
                    d.attr.set("data-xref-in", levels);
                }
                return None;
            }
            let ((id, name, number, note), block) = theorems.block(d, latex, ctx)?;
            self.index.insert_title(&id, &note);
            if number.is_none() {
                self.mark_title(&mut d.attr);
            }
            match number {
                Some(n) => self.index.insert(
                    &id,
                    Entry {
                        name,
                        number: vec![n.into()],
                        parentheses: false,
                    },
                ),
                None => self.index.insert_unnumbered(&id, &name),
            }
            return block.map(|b| vec![b]);
        }
        let class = self.kinds.as_ref()?.of_div(&d.attr.classes)?;
        if d.content.len() < 2 || !matches!(d.content.last(), Some(Block::Para(xs)) if !is_row(xs))
        {
            if !d.attr.identifier.is_empty() {
                warn(format!(
                    "the {class} {} has no caption, a paragraph that ends it, and gets no number",
                    d.attr.identifier
                ));
            }
            return None;
        }
        let Some(Block::Para(caption)) = d.content.pop() else {
            return None;
        };
        let mut attr = std::mem::take(&mut d.attr);
        if class == "figure" {
            attr.classes.retain(|c| c.as_str() != "figure");
        }
        let figure = Figure {
            attr,
            caption: Caption {
                short: None,
                content: vec![Block::Plain(caption)],
            },
            content: vec![],
        };
        self.float(&class, figure, std::mem::take(&mut d.content), ctx)
    }

    /// A number for a thing of a kind, and its place in the index; none if it
    /// is to have none. (In LaTeX it is empty.)
    fn number(&mut self, class: &str, id: &str, unnumbered: bool) -> Option<String> {
        let kinds = self.kinds.as_mut()?;
        let name = kinds.names(class).1.to_string();
        if unnumbered {
            self.index.insert_unnumbered(id, &name);
            return None;
        }
        let number = kinds.next(class, &self.sections);
        self.index.insert(
            id,
            Entry {
                name,
                number: vec![number.as_str().into()],
                parentheses: false,
            },
        );
        Some(number)
    }

    /// What `\nameref` gives of a caption: the short one, if there is one.
    fn title(&mut self, id: &str, caption: &mut Caption) {
        match &caption.short {
            Some(short) => self.index.insert_title(id, short),
            None => self
                .index
                .insert_title(id, &flatten(caption.content.clone())),
        }
        if self.output == Output::Page
            && let Some(first) = caption.content.first_mut().and_then(Block::inlines_mut)
            && !first.is_empty()
        {
            *first = vec![crate::page::title(std::mem::take(first))];
        }
    }

    /// For a page that counts, something with a title and no number.
    fn mark_title(&self, attr: &mut Attr) {
        if self.output == Output::Page && !attr.identifier.is_empty() {
            attr.set("data-xref-title", "");
        }
    }

    /// For a page that counts, what it counts.
    fn mark(&self, attr: &mut Attr, class: &str) {
        let Some(kinds) = self.kinds.as_ref().filter(|_| self.output == Output::Page) else {
            return;
        };
        attr.set("data-xref", class);
        attr.set("data-xref-name", kinds.names(class).1);
        let levels = kinds.levels(class);
        if !levels.is_empty() {
            attr.set("data-xref-in", levels);
        }
    }

    /// For a page that counts, an equation in LaTeX, and an element for each
    /// of its ids.
    fn page_equation(&self, mut attr: Attr, label: &str, ids: &[String], math: String) -> Inline {
        let mut inner = display(math);
        for id in ids.iter().filter(|id| *id != attr.identifier.as_str()) {
            let mut attr = Attr::new(id, &[], &[]);
            self.mark(&mut attr, "equation");
            if id != label && !label.is_empty() {
                attr.set("data-xref-label", label);
            }
            inner = Span {
                attr,
                content: vec![inner],
            }
            .into();
        }
        if attr.identifier.is_empty() && !ids.is_empty() {
            return inner;
        }
        self.mark(&mut attr, "equation");
        Span {
            attr,
            content: vec![inner],
        }
        .into()
    }

    /// `Figure 1: ` before a caption.
    fn label(&self, caption: &mut Caption, class: &str, number: &str) {
        let name = self.kinds.as_ref().map_or("", |k| k.names(class).0);
        let mut label = panir::inlines(name);
        if !label.is_empty() {
            label.push("\u{a0}".into());
        }
        match self.output {
            Output::Page => label.extend([crate::page::number(), ":".into()]),
            _ => label.push(format!("{number}:").into()),
        }
        lead(caption, label);
    }

    /// Something with a caption that floats in LaTeX. What a div held is in
    /// `content`, not in the figure.
    fn float(
        &mut self,
        class: &str,
        mut figure: Figure,
        content: Vec<Block>,
        ctx: &mut Ctx,
    ) -> Option<Vec<Block>> {
        ctx.skip_children();
        let mut unnumbered = take_unnumbered(&mut figure.attr);
        if let [Block::Plain(xs) | Block::Para(xs)] = figure.content.as_mut_slice()
            && let [Inline::Image(image)] = xs.as_mut_slice()
        {
            // (where `![...](...){.unnumbered}` has it)
            unnumbered |= take_unnumbered(&mut image.attr);
        }
        if let Some((parent, n)) = &mut self.inside
            && class == "figure"
        {
            // a figure in a figure
            *n += 1;
            let letter = letters(*n);
            let number = parent.as_ref().map(|p| format!("{p}{letter}"));
            self.subfigure(&mut figure, number, &letter);
            ctx.apply(&mut figure.content, self)?;
            return Some(vec![figure.into()]);
        }
        let number = if is_blank(&figure.caption) {
            None
        } else {
            self.title(&figure.attr.identifier, &mut figure.caption);
            self.number(class, &figure.attr.identifier, unnumbered)
        };

        match number {
            Some(_) => self.mark(&mut figure.attr, class),
            None => self.mark_title(&mut figure.attr),
        }

        // what is in it, its images as subfigures
        let nested = figure.content.iter().any(|b| matches!(b, Block::Figure(_)));
        let outside = self.inside.replace((number.clone(), 0));
        if class == "figure" && (nested || !content.is_empty()) {
            let mut blocks = std::mem::take(&mut figure.content);
            blocks.extend(content);
            figure.content = self.rows(blocks, ctx)?;
        } else {
            figure.content.extend(content);
            ctx.apply(&mut figure.content, self)?;
        }
        self.inside = outside;

        if self.output == Output::Latex {
            if class != "figure" {
                return Some(vec![latex_float(class, figure)]);
            }
            return Some(if unnumbered {
                self.uncounted(class, figure.into())
            } else {
                vec![figure.into()]
            });
        }
        let alone = matches!(
            figure.content.as_slice(),
            [Block::Plain(xs) | Block::Para(xs)] if matches!(xs.as_slice(), [Inline::Image(_)])
        );
        if let Some(n) = number {
            self.label(&mut figure.caption, class, &n);
        }
        if self.output == Output::Plain {
            describe(&mut figure);
        }
        if matches!(self.output, Output::Plain | Output::Markup) && !alone {
            figure
                .content
                .push(Block::Para(flatten(figure.caption.content)));
            return Some(vec![
                Div {
                    attr: figure.attr,
                    content: figure.content,
                }
                .into(),
            ]);
        }
        Some(vec![figure.into()])
    }

    /// In LaTeX, a figure or table that is not to be counted, as pandoc
    /// writes it.
    fn uncounted(&mut self, class: &str, block: Block) -> Vec<Block> {
        self.captions = true;
        vec![
            Block::raw("latex", "\\begingroup\\captionsetup{labelformat=empty}"),
            block,
            Block::raw(
                "latex",
                format!("\\addtocounter{{{class}}}{{-1}}\\endgroup"),
            ),
        ]
    }

    /// `(a) ` before a subfigure's caption, and its place in the index.
    fn subfigure(&mut self, figure: &mut Figure, number: Option<String>, letter: &str) {
        let Some(kinds) = &self.kinds else { return };
        let name = kinds.names("figure").1.to_string();
        let id = figure.attr.identifier.to_string();
        self.title(&id, &mut figure.caption);
        if number.is_none() {
            self.mark_title(&mut figure.attr);
        } else if self.output == Output::Page {
            figure.attr.set("data-xref", "figure");
            figure.attr.set("data-xref-name", name.as_str());
            figure.attr.set("data-xref-sub", letter);
        }
        match number {
            Some(n) => self.index.insert(
                &id,
                Entry {
                    name,
                    number: vec![n.into()],
                    parentheses: false,
                },
            ),
            None => self.index.insert_unnumbered(&id, &name),
        }
        if self.output != Output::Latex {
            lead(&mut figure.caption, vec![format!("({letter})").into()]);
        }
        if self.output == Output::Plain {
            describe(figure);
        }
    }

    /// A figure's blocks, each paragraph of images only a row of
    /// subfigures.
    fn rows(&mut self, blocks: Vec<Block>, ctx: &mut Ctx) -> Option<Vec<Block>> {
        let mut parts: Vec<Result<Vec<Panel>, Block>> = vec![];
        for block in blocks {
            parts.push(match block {
                Block::Para(xs) | Block::Plain(xs) if is_row(&xs) => Ok(xs
                    .into_iter()
                    .filter_map(|x| match x {
                        Inline::Image(image) => Some(Panel::of_image(*image)),
                        _ => None,
                    })
                    .collect()),
                Block::Figure(f) => Ok(vec![Panel::of_figure(*f)]),
                other => Err(other),
            });
        }
        // an only image is the figure, and its description no caption
        let mut panels = parts.iter_mut().flatten().flatten();
        if let (Some(only), None) = (panels.next(), panels.next())
            && only.figure.attr.identifier.is_empty()
        {
            only.figure.caption = Caption::default();
        }
        let mut out = vec![];
        for part in parts {
            match part {
                Err(mut block) => {
                    let mut one = vec![std::mem::replace(&mut block, Block::HorizontalRule)];
                    ctx.apply(&mut one, self)?;
                    out.append(&mut one);
                }
                Ok(row) => {
                    let row: Vec<Panel> = row
                        .into_iter()
                        .map(|p| self.panel(p, ctx))
                        .collect::<Option<_>>()?;
                    out.extend(self.row(row));
                }
            }
        }
        if self.output == Output::Latex && out.len() > 1 {
            // (pandoc sets a figure's blocks side by side, but a div's not)
            out = vec![
                Div {
                    attr: Attr::default(),
                    content: out,
                }
                .into(),
            ];
        }
        Some(out)
    }

    fn panel(&mut self, mut panel: Panel, ctx: &mut Ctx) -> Option<Panel> {
        ctx.apply(&mut panel.figure.content, self)?;
        let figure = &mut panel.figure;
        panel.numbered = !figure.attr.identifier.is_empty() || !is_blank(&figure.caption);
        if panel.numbered
            && let Some((parent, n)) = &mut self.inside
        {
            *n += 1;
            let letter = letters(*n);
            let number = parent.as_ref().map(|p| format!("{p}{letter}"));
            self.subfigure(&mut panel.figure, number, &letter);
        }
        Some(panel)
    }

    /// Subfigures side by side, each as wide as its image says it is, the
    /// image then as wide as the subfigure.
    fn row(&mut self, mut row: Vec<Panel>) -> Vec<Block> {
        let count = row.len();
        let share = (96 / count.max(1)) as f64;
        let widths: Vec<Option<f64>> = row.iter_mut().map(Panel::take_width).collect();
        let width = |i: usize| widths[i].or((count > 1).then_some(share));
        match self.output {
            Output::Latex if count > 1 || row.iter().any(|p| p.numbered) => {
                self.subfigures = true;
                let mut xs: Vec<Inline> = vec![];
                for (i, panel) in row.into_iter().enumerate() {
                    let raw = |s: String| Inline::raw("latex", s);
                    let part = width(i).unwrap_or(100.0) / 100.0;
                    if i > 0 {
                        xs.push(raw("%\n".into()));
                    }
                    xs.push(raw(format!(
                        "\\begin{{subfigure}}[t]{{{part}\\linewidth}}\\centering\n"
                    )));
                    let id = panel.figure.attr.identifier.to_string();
                    xs.extend(flatten(panel.figure.content));
                    if panel.numbered {
                        xs.push(raw("\n\\caption{".into()));
                        xs.extend(flatten(panel.figure.caption.content));
                        xs.push(raw("}".into()));
                        if !id.is_empty() {
                            xs.push(raw(format!("\\label{{{id}}}")));
                        }
                    }
                    xs.push(raw("\n\\end{subfigure}".into()));
                }
                vec![Block::Para(xs)]
            }
            Output::Html | Output::Page if count > 1 || row.iter().any(|p| p.numbered) => {
                self.styled = true;
                let figures = row
                    .into_iter()
                    .enumerate()
                    .map(|(i, mut panel)| {
                        if let Some(w) = width(i) {
                            let style = match panel.figure.attr.get("style") {
                                Some(s) => format!("width:{w}%;{s}"),
                                None => format!("width:{w}%"),
                            };
                            panel.figure.attr.set("style", style);
                        }
                        panel.figure.into()
                    })
                    .collect();
                vec![
                    Div {
                        attr: Attr::new("", &["xref-row"], &[]),
                        content: figures,
                    }
                    .into(),
                ]
            }
            Output::Typst if count > 1 => {
                let columns: Vec<String> = (0..count)
                    .map(|i| format!("{}%", width(i).unwrap_or(share)))
                    .collect();
                let mut out = vec![Block::raw(
                    "typst",
                    format!("#grid(columns: ({}), align: bottom, [", columns.join(", ")),
                )];
                for (i, panel) in row.into_iter().enumerate() {
                    if i > 0 {
                        out.push(Block::raw("typst", "], ["));
                    }
                    out.push(panel.into_block());
                }
                out.push(Block::raw("typst", "])"));
                out
            }
            // one below another, each image as wide as it said
            _ => row
                .into_iter()
                .zip(&widths)
                .map(|(mut panel, w)| {
                    if let (Some(w), Some(image)) = (w, panel.image()) {
                        image.attr.set("width", format!("{w}%"));
                    }
                    panel.into_block()
                })
                .collect(),
        }
    }

    /// An equation written as raw TeX, `\begin{align}...`, as the display it
    /// is: LaTeX counts it, so every other format does, with a label or not.
    fn raw_equation(&mut self, format: &str, text: &str) -> Option<Inline> {
        self.kinds.as_ref()?;
        if !self.in_body
            || self.output == Output::Latex
            || !matches!(format, "tex" | "latex")
            || environment(text)?.0.ends_with('*')
        {
            return None;
        }
        if take_labels(text).1.is_empty() && self.output == Output::Page {
            return Some(self.page_equation(Attr::default(), "", &[], text.trim().into()));
        }
        self.labelled(text, true)
    }

    /// Labels in LaTeX of the document's own, which only LaTeX has: what
    /// they are of is by how they start.
    fn raw_labels(&mut self, format: &str, text: &str) {
        let Some(kinds) = &self.kinds else { return };
        if self.output != Output::Latex || !matches!(format, "tex" | "latex") {
            return;
        }
        for id in take_labels(text).1 {
            // (a theorem's is ours)
            if self.index.entries.contains_key(&id) || self.index.unnumbered.contains_key(&id) {
                continue;
            }
            let class = match id.split_once(':') {
                Some(("fig", _)) => "figure",
                Some(("tbl" | "tab", _)) => "table",
                Some(("eq", _)) => "equation",
                Some(("lst", _)) => "listing",
                Some(("sec", _)) => "section",
                _ => continue,
            };
            let entry = Entry {
                name: kinds.names(class).1.into(),
                number: vec![],
                parentheses: class == "equation",
            };
            self.index.insert(&id, entry);
        }
    }

    /// A display with `\label`s in it, which are ids: numbered as LaTeX does
    /// it, each row of an `align`, anything else once.
    fn labelled(&mut self, math: &str, raw: bool) -> Option<Inline> {
        let labels = take_labels(math).1;
        if labels.is_empty() && !raw {
            return None;
        }
        let first = labels.first().cloned().unwrap_or_default();
        let (name, inner) = match environment(math) {
            Some((name, _)) if name.ends_with('*') => return None,
            Some((name, inner)) if !matches!(name, "equation" | "multline") => (name, inner),
            _ => return self.equation(&mut Attr::new(&first, &[], &[]), math),
        };
        let latex = self.output == Output::Latex;
        let called = self.kinds.as_ref()?.names("equation").1.to_string();
        let mut rows = split_rows(inner);
        if rows.len() > 1 && rows.last().is_some_and(|r| r.trim().is_empty()) {
            // (LaTeX would number the nothing after a last \\)
            rows.pop();
        }
        let mut out: Vec<String> = vec![];
        for row in &rows {
            let (body, labels) = take_labels(row);
            let (body, tag) = take_tag(&body);
            let without = body.replace("\\notag", "").replace("\\nonumber", "");
            let counted = tag.is_some() || without == body;
            for id in &labels {
                if !latex && *id != first {
                    self.index.part_of.insert(id.clone(), first.clone());
                }
                if !counted {
                    self.index.insert_unnumbered(id, &called);
                }
            }
            if !counted {
                out.push(without);
                continue;
            }
            let (number, text) = self.equation_number(tag.as_deref())?;
            for id in &labels {
                let entry = Entry {
                    name: called.clone(),
                    number: number.clone(),
                    parentheses: true,
                };
                self.index.insert(id, entry);
            }
            out.push(format!("{}\\qquad({text})", without.trim_end()));
        }
        if latex || self.output == Output::Page {
            let rows = rows.join("\\\\");
            let math = format!("\\begin{{{name}}}{rows}\\end{{{name}}}");
            return Some(match latex {
                true => display(math),
                false => {
                    // (the rows with a number)
                    let mut ids = labels;
                    ids.retain(|id| !self.index.unnumbered.contains_key(id));
                    self.page_equation(Attr::default(), "", &ids, math)
                }
            });
        }
        let rows = out.join(" \\\\");
        let math = one_number(&format!("\\begin{{{name}}}{rows}\\end{{{name}}}"));
        Some(
            Span {
                attr: Attr::new(&first, &[], &[]),
                content: vec![display(math)],
            }
            .into(),
        )
    }

    /// An equation's number, the next or its tag, as text and in TeX.
    fn equation_number(&mut self, tag: Option<&str>) -> Option<(Vec<Inline>, String)> {
        Some(match tag {
            None => {
                let n = self.kinds.as_mut()?.next("equation", &self.sections);
                (vec![n.as_str().into()], n)
            }
            Some(t) if t.contains(['$', '\\']) => {
                let math = Math {
                    math_type: MathType::InlineMath,
                    text: t.replace('$', "").into(),
                };
                let tex = match t.contains('$') {
                    true => t.replace('$', ""),
                    false => format!("\\text{{{t}}}"),
                };
                (vec![math.into()], tex)
            }
            Some(t) => (panir::inlines(t), format!("\\text{{{t}}}")),
        })
    }

    /// A display equation with an id.
    fn equation(&mut self, attr: &mut Attr, math: &str) -> Option<Inline> {
        let class = "equation";
        let name = self.kinds.as_ref()?.names(class).1.to_string();
        let given = attr;
        let mut attr = std::mem::take(given);
        // (how pandoc's commonmark reader says that the span is not written)
        attr.attributes
            .retain(|(k, v)| (k.as_str(), v.as_str()) != ("wrapper", "1"));
        if take_unnumbered(&mut attr) {
            self.index.insert_unnumbered(&attr.identifier, &name);
            attr.classes.push("unnumbered".into());
            *given = attr;
            return None;
        }
        let id = attr.identifier.to_string();
        let (math, mut ids) = take_labels(math);
        let (body, tag) = take_tag(&math);
        let (number, tex) = self.equation_number(tag.as_deref())?;
        ids.retain(|label| *label != id);
        for label in &ids {
            self.index.part_of.insert(label.clone(), id.clone());
        }
        for id in std::iter::once(&id).chain(&ids) {
            let entry = Entry {
                name: name.clone(),
                number: number.clone(),
                parentheses: true,
            };
            self.index.insert(id, entry);
        }
        Some(match self.output {
            Output::Page => {
                let math = format!(
                    "\\begin{{equation}}\\label{{{id}}}\n{}\n\\end{{equation}}",
                    one_number(&math).trim()
                );
                self.page_equation(attr, &id, &ids, math)
            }
            Output::Latex => {
                let math = one_number(&math);
                Inline::raw(
                    "latex",
                    format!(
                        "\\begin{{equation}}\\label{{{id}}}\n{}\n\\end{{equation}}",
                        math.trim()
                    ),
                )
            }
            Output::Html => {
                self.styled = true;
                attr.classes.push("xref-equation".into());
                let mut label: Vec<Inline> = vec!["(".into()];
                label.extend(number);
                label.push(")".into());
                Span {
                    attr,
                    content: vec![
                        display(one_number(&body)),
                        Span {
                            attr: Attr::new("", &["xref-number"], &[]),
                            content: label,
                        }
                        .into(),
                    ],
                }
                .into()
            }
            _ => Span {
                attr,
                content: vec![display(format!(
                    "{}\\qquad({tex})",
                    one_number(&body).trim_end()
                ))],
            }
            .into(),
        })
    }
}

/// An image or a figure in a row.
struct Panel {
    figure: Figure,
    numbered: bool,
}

impl Panel {
    fn of_image(mut image: Image) -> Self {
        let id = std::mem::replace(&mut image.attr.identifier, Text::new());
        let caption = match image.content.is_empty() {
            true => vec![],
            false => vec![Block::Plain(image.content.clone())],
        };
        Panel {
            figure: Figure {
                attr: Attr {
                    identifier: id,
                    ..Attr::default()
                },
                caption: Caption {
                    short: None,
                    content: caption,
                },
                content: vec![Block::Plain(vec![image.into()])],
            },
            numbered: false,
        }
    }

    fn of_figure(figure: Figure) -> Self {
        Panel {
            figure,
            numbered: false,
        }
    }

    fn image(&mut self) -> Option<&mut Image> {
        match self.figure.content.as_mut_slice() {
            [Block::Plain(xs) | Block::Para(xs)] => match xs.as_mut_slice() {
                [Inline::Image(image)] => Some(image),
                _ => None,
            },
            _ => None,
        }
    }

    /// The image's width as a percentage, no longer the image's.
    fn take_width(&mut self) -> Option<f64> {
        let image = self.image()?;
        let width = image.attr.get("width")?;
        let percent: f64 = width.strip_suffix('%')?.trim().parse().ok()?;
        image.attr.set("width", "100%");
        Some(percent)
    }

    /// The figure; the image alone, if there is nothing to say of it.
    fn into_block(self) -> Block {
        if self.numbered {
            return self.figure.into();
        }
        match <[Block; 1]>::try_from(self.figure.content) {
            Ok([one]) => one,
            Err(more) => Div {
                attr: Attr::default(),
                content: more,
            }
            .into(),
        }
    }
}

/// A float of a kind that LaTeX has no environment for, but the one the
/// header defines.
fn latex_float(class: &str, figure: Figure) -> Block {
    let mut content = vec![Block::raw("latex", format!("\\begin{{{class}}}"))];
    content.extend(figure.content);
    let mut caption = vec![Inline::raw("latex", "\\caption{")];
    caption.extend(flatten(figure.caption.content));
    caption.push(Inline::raw("latex", "}"));
    if !figure.attr.identifier.is_empty() {
        let label = format!("\\label{{{}}}", figure.attr.identifier);
        caption.push(Inline::raw("latex", label));
    }
    content.push(Block::Plain(caption));
    content.push(Block::raw("latex", format!("\\end{{{class}}}")));
    Div {
        attr: Attr::default(),
        content,
    }
    .into()
}

/// The inlines of paragraphs, for a place that takes no blocks.
fn flatten(blocks: Vec<Block>) -> Vec<Inline> {
    let mut out = vec![];
    for mut b in blocks {
        if let Some(xs) = b.inlines_mut() {
            if !out.is_empty() {
                out.push(Inline::Space);
            }
            out.append(xs);
        }
    }
    out
}

/// Gives an image its figure's caption for its description, which is what
/// plain text shows.
fn describe(figure: &mut Figure) {
    if let [Block::Plain(xs) | Block::Para(xs)] = figure.content.as_mut_slice()
        && let [Inline::Image(image)] = xs.as_mut_slice()
    {
        image.content = flatten(figure.caption.content.clone());
    }
}

/// Whether a paragraph is images and nothing else.
fn is_row(xs: &[Inline]) -> bool {
    xs.iter().any(|x| matches!(x, Inline::Image(_)))
        && xs.iter().all(|x| {
            matches!(
                x,
                Inline::Image(_) | Inline::Space | Inline::SoftBreak | Inline::LineBreak
            )
        })
}

fn is_blank(caption: &Caption) -> bool {
    caption
        .content
        .iter()
        .all(|b| b.inlines().is_some_and(Vec::is_empty))
}

/// Starts a caption with a label.
fn lead(caption: &mut Caption, label: Vec<Inline>) {
    let label: Inline = Span {
        attr: Attr::new("", &["xref-label"], &[]),
        content: label,
    }
    .into();
    match caption.content.first_mut().and_then(Block::inlines_mut) {
        Some(first) if first.is_empty() => first.push(label),
        Some(first) => {
            first.splice(0..0, [label, Inline::Space]);
        }
        None => caption.content.insert(0, Block::Plain(vec![label])),
    }
}

fn take_unnumbered(attr: &mut Attr) -> bool {
    let has = attr.has_class("unnumbered");
    if has {
        attr.classes.retain(|c| c.as_str() != "unnumbered");
    }
    has
}

/// The display that is all a span has.
fn only_display(content: &[Inline]) -> Option<&str> {
    let mut found = None;
    for x in content {
        match x {
            Inline::Math(m) if m.math_type == MathType::DisplayMath && found.is_none() => {
                found = Some(m.text.as_str());
            }
            Inline::Space | Inline::SoftBreak => {}
            _ => return None,
        }
    }
    found
}

/// 1 is a, 26 z, 27 aa.
fn letters(mut n: usize) -> String {
    let mut out = vec![];
    while n > 0 {
        n -= 1;
        out.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
    }
    out.iter().rev().collect()
}

/// The argument of a TeX command, from after its opening brace, and what
/// follows it.
fn braced(text: &str) -> Option<(&str, &str)> {
    let mut depth = 1;
    let mut escaped = false;
    for (i, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&text[..i], &text[i + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

/// Takes the `\tag{...}` out of an equation, if it has one and only one.
fn take_tag(math: &str) -> (String, Option<String>) {
    let none = || (math.to_string(), None);
    let mut found = None;
    for command in ["\\tag{", "\\tag*{"] {
        for (i, _) in math.match_indices(command) {
            if found.replace((i, command)).is_some() {
                return none();
            }
        }
    }
    let Some((i, command)) = found else {
        return none();
    };
    let Some((tag, after)) = braced(&math[i + command.len()..]) else {
        return none();
    };
    let body = format!("{}{}", math[..i].trim_end(), after);
    (body, Some(tag.to_string()))
}

/// Takes the `\label{...}`s out of an equation.
fn take_labels(math: &str) -> (String, Vec<String>) {
    let (mut out, mut labels) = (String::new(), vec![]);
    let mut rest = math;
    while let Some(i) = rest.find("\\label{") {
        let Some((id, after)) = braced(&rest[i + 7..]) else {
            break;
        };
        // (not a macro's, `\label{#1}`)
        if !id.contains('#') {
            labels.push(id.trim().to_string());
        }
        out.push_str(rest[..i].trim_end());
        rest = after;
    }
    out.push_str(rest);
    (out, labels)
}

/// What `\\\\` parts, but not in braces or in an environment.
fn split_rows(inner: &str) -> Vec<&str> {
    let (mut rows, mut start, mut depth) = (vec![], 0, 0i64);
    let mut i = 0;
    let bytes = inner.as_bytes();
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                let rest = &inner[i..];
                if rest.starts_with("\\\\") && depth == 0 {
                    rows.push(&inner[start..i]);
                    start = i + 2;
                } else if rest.starts_with("\\begin{") {
                    depth += 1;
                } else if rest.starts_with("\\end{") {
                    depth -= 1;
                }
                // (and whatever it escapes, a brace too)
                i += 1;
            }
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    rows.push(&inner[start..]);
    rows
}

fn display(text: String) -> Inline {
    Math {
        math_type: MathType::DisplayMath,
        text: text.into(),
    }
    .into()
}

/// The environment that a display is, if amsmath numbers its rows: its name,
/// and what is in it, arguments first.
fn environment(math: &str) -> Option<(&str, &str)> {
    let rest = math.trim().strip_prefix("\\begin{")?;
    let (name, rest) = rest.split_once('}')?;
    if !NUMBERED_ENVIRONMENTS.contains(&name.trim_end_matches('*')) {
        return None;
    }
    let inner = rest.strip_suffix(&format!("\\end{{{name}}}"))?;
    Some((name, inner))
}

/// An equation with one number for all its rows: `align` is `aligned`.
fn one_number(math: &str) -> String {
    match environment(math) {
        Some((name, inner)) => match name.trim_end_matches('*') {
            "equation" => inner.trim().into(),
            "gather" => format!("\\begin{{gathered}}{inner}\\end{{gathered}}"),
            "alignat" => format!("\\begin{{alignedat}}{inner}\\end{{alignedat}}"),
            _ => format!("\\begin{{aligned}}{inner}\\end{{aligned}}"),
        },
        None => math.into(),
    }
}

/// An equation with no id has no number, so `align` is `align*`: but not
/// where the author wrote a label or a tag in it.
fn unnumbered_display(math: &str) -> Option<String> {
    let (name, inner) = environment(math)?;
    if name.ends_with('*') || inner.contains("\\label") || inner.contains("\\tag") {
        return None;
    }
    Some(format!("\\begin{{{name}*}}{inner}\\end{{{name}*}}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_go_on_after_z() {
        let of = |n| letters(n);
        assert_eq!([of(1), of(26), of(27), of(53)], ["a", "z", "aa", "ba"]);
    }

    #[test]
    fn a_tag_is_taken_out() {
        let t = |s| take_tag(s);
        assert_eq!(t("a = b \\tag{A}"), ("a = b".into(), Some("A".into())));
        assert_eq!(
            t("a \\tag*{$\\text{x}$} \\\\ b"),
            ("a \\\\ b".into(), Some("$\\text{x}$".into()))
        );
        // two, or none
        assert_eq!(t("a \\tag{1} b \\tag{2}").1, None);
        assert_eq!(t("a \\tagged{1}").1, None);
        assert_eq!(t("a \\tag{1").1, None);
    }

    #[test]
    fn labels_are_taken_out() {
        assert_eq!(
            take_labels("a \\label{x} \\\\ b\\label{ y_{1} }"),
            ("a \\\\ b".into(), vec!["x".into(), "y_{1}".into()])
        );
        assert_eq!(take_labels("\\label{#1}").1.len(), 0);
        assert_eq!(take_labels("a \\label{x").0, "a \\label{x");
    }

    #[test]
    fn rows_are_parted_outside_of_everything() {
        let nested = "a \\begin{cases} 1 \\\\ 2 \\end{cases} \\\\ \\{ {b \\\\ c} \\\\[2pt] é";
        let rows = split_rows(nested);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2], "[2pt] é");
    }

    #[test]
    fn rows_share_a_number_or_have_none() {
        assert_eq!(
            one_number("\\begin{align} a &= b \\end{align}"),
            "\\begin{aligned} a &= b \\end{aligned}"
        );
        assert_eq!(one_number("\\begin{equation}a\\end{equation}"), "a");
        assert_eq!(
            one_number("\\begin{cases}a\\end{cases}"),
            "\\begin{cases}a\\end{cases}"
        );
        let star = |s| unnumbered_display(s);
        assert_eq!(
            star("\\begin{align} a \\end{align}").as_deref(),
            Some("\\begin{align*} a \\end{align*}")
        );
        assert_eq!(star("\\begin{align} a \\label{x} \\end{align}"), None);
        assert_eq!(star("\\begin{align*} a \\end{align*}"), None);
        assert_eq!(star("a = b"), None);
    }
}
