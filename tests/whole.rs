//! What a document becomes is in proportion to its text, whatever it says
//! once and uses many times.

use panir::{
    Attr, Block, Citation, CitationMode, Cite, Conversion, Figure, Header, Image, Inline, Math,
    MathType, Meta, MetaValue, Pandoc, Span, Target,
};

/// The sizes of a document in and out, as JSON.
fn sizes(mut doc: Pandoc) -> (usize, usize) {
    let before = panir::to_string(&doc).len();
    let html = Conversion::from_parts(Some("html".into()), |_| None);
    pandoc_xref::xref(&mut doc, &html).unwrap();
    (before, panir::to_string(&doc).len())
}

/// Ten times the text, and no more than some twenty times the output.
fn in_proportion(what: &str, doc: impl Fn(usize) -> Pandoc) {
    let (small, large) = (sizes(doc(300)), sizes(doc(3000)));
    assert!(large.0 > 5 * small.0, "{what}: {small:?}, {large:?}");
    assert!(large.1 < 20 * small.1, "{what}: {small:?}, {large:?}");
}

fn words(n: usize) -> String {
    "a ".repeat(n).trim_end().into()
}

fn cite(id: &str) -> Inline {
    let citation = Citation {
        id: id.into(),
        prefix: vec![],
        suffix: vec![],
        mode: CitationMode::AuthorInText,
        note_num: 0,
        hash: 0,
    };
    Cite {
        citations: vec![citation],
        content: vec![format!("@{id}").into()],
    }
    .into()
}

fn heading(id: &str, content: Vec<Inline>) -> Block {
    Header {
        level: 1,
        attr: Attr::new(id, &["unnumbered"], &[]),
        content,
    }
    .into()
}

fn map(key: &str, value: MetaValue) -> MetaValue {
    MetaValue::MetaMap([(key.into(), value)].into_iter().collect())
}

fn with(key: &str, value: MetaValue, blocks: Vec<Block>) -> Pandoc {
    let mut doc = Pandoc::new(blocks);
    doc.meta = [(key.into(), value)].into_iter().collect::<Meta>();
    doc
}

fn figure() -> Block {
    let image = Image {
        attr: Attr::default(),
        content: vec![],
        target: Target::new("a.png", ""),
    };
    let mut figure = Figure::default();
    figure.attr.identifier = "f".into();
    figure.caption.content = vec!["a".into()];
    figure.content = vec![Block::Plain(vec![image.into()])];
    figure.into()
}

fn theorems(n: usize) -> Vec<Block> {
    let div = panir::Div {
        attr: Attr::new("", &["T"], &[]),
        content: vec!["a".into()],
    };
    vec![div.into(); n]
}

/// `amsthm:` with the theorem `T`, and one thing more.
fn amsthm(key: &str, value: MetaValue) -> MetaValue {
    let plain = ("plain".into(), MetaValue::MetaString("T".into()));
    MetaValue::MetaMap([plain, (key.into(), value)].into_iter().collect())
}

#[test]
fn a_name() {
    in_proportion("in captions", |n| {
        let names = map("figure", words(n).into());
        with("xref", names, vec![figure(); n])
    });
    in_proportion("in references", |n| {
        let names = map("figure", map("reference", words(n).into()));
        with(
            "xref",
            names,
            vec![figure(), Block::Para(vec![cite("f"); n])],
        )
    });
    in_proportion("of theorems", |n| {
        let names = map("T", words(n).into());
        with("amsthm", amsthm("name_to_text", names), theorems(n))
    });
}

#[test]
fn a_tag() {
    in_proportion("a tag", |n| {
        let math = Math {
            math_type: MathType::DisplayMath,
            text: format!("x \\tag{{{}}}", words(n)).into(),
        };
        let equation = Span {
            attr: Attr::new("e", &[], &[]),
            content: vec![math.into()],
        };
        let mut content = vec![equation.into()];
        content.extend(vec![cite("e"); n]);
        Pandoc::new(vec![Block::Para(content)])
    });
}

/// Past the 10 MB that any document has: what it would be is 300 MB, and with
/// one in the other far more.
#[test]
fn titles() {
    let n = 3000;
    let long = Pandoc::new(vec![
        heading("t", panir::inlines(&words(n))),
        Block::Para(vec![cite("t"); n]),
    ]);
    let nested = Pandoc::new(vec![
        heading("a", vec!["a".into()]),
        heading("b", vec![cite("a"); n]),
        heading("c", vec![cite("b"); n]),
        Block::Para(vec![cite("c"); n]),
    ]);
    for doc in [long, nested] {
        let (_, after) = sizes(doc);
        assert!(after < 30_000_000, "{after}");
    }
    // and an ordinary one is there each time
    let title = panir::inlines("A title of some words");
    let (_, after) = sizes(Pandoc::new(vec![
        heading("t", title),
        Block::Para(vec![cite("t"); 100_000]),
    ]));
    assert!(after > 100_000 * 100, "{after}");
}

#[test]
fn a_depth() {
    let depth = MetaValue::MetaString("999999999999999999".into());
    let (_, after) = sizes(with("amsthm", amsthm("counter_depth", depth), theorems(10)));
    assert!(after < 20_000, "{after}");
}

#[test]
fn fonts() {
    in_proportion("fonts", |n| {
        let fonts = MetaValue::MetaList(vec![MetaValue::MetaString("bold".into()); n]);
        let styles = map("s", map("headfont", fonts));
        let MetaValue::MetaMap(mut map) = amsthm("styles", styles) else {
            unreachable!()
        };
        let theorem = map.remove("plain").unwrap();
        map.insert("s".into(), theorem);
        with("amsthm", MetaValue::MetaMap(map), theorems(n))
    });
}
