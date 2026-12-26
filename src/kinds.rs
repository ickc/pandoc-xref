//! The metadata's `xref:` map: what is numbered, what it is called, and
//! within which sections.

use std::collections::{BTreeSet, HashMap};

use panir::{Block, Meta, MetaValue, stringify};

use crate::warn;
use crate::writer::{Sections, Writer, depth_of};

/// The kinds that need no declaring, with their names.
const BUILT_IN: [(&str, &str); 7] = [
    ("figure", "Figure"),
    ("table", "Table"),
    ("equation", "Equation"),
    ("listing", "Listing"),
    ("part", "Part"),
    ("chapter", "Chapter"),
    ("section", "Section"),
];
/// Keys of the map that are options, not kinds.
const OPTION_KEYS: [&str; 3] = ["within", "css", "top-level-division"];

/// The sections a kind is numbered within.
#[derive(Clone, PartialEq)]
enum Within {
    /// What the document class does: the chapter, where there are chapters.
    Class,
    Nothing,
    /// A LaTeX unit, and the heading level it is.
    Unit(String, usize),
}

struct Kind {
    /// In captions.
    name: String,
    /// In references.
    reference: String,
    /// Whether the name is the document's own, to be told to LaTeX.
    named: bool,
    within: Within,
    /// The number of the last one, and the section it is in.
    last: (String, i64),
}

pub(crate) struct Kinds {
    kinds: HashMap<String, Kind>,
    /// The LaTeX unit of level-1 headings.
    top: String,
    /// The level of the headings that LaTeX's class numbers within, as they
    /// are chapters.
    chapters: Option<usize>,
    /// Whether the class was told to have none.
    article: bool,
    pub css: bool,
    /// The kinds met in the document.
    used: BTreeSet<String>,
}

impl Kinds {
    /// `None` where the filter is only to do theorems: `xref: false`, or an
    /// `amsthm:` map and no `xref:`.
    pub fn new(meta: &Meta, writer: &Writer, latex: bool) -> Option<Kinds> {
        let empty = Meta::new();
        let map = match meta.get("xref") {
            Some(MetaValue::MetaBool(false)) => return None,
            None if meta.contains_key("amsthm") => return None,
            Some(MetaValue::MetaMap(map)) => map,
            _ => &empty,
        };
        let mut kinds: HashMap<String, Kind> = BUILT_IN
            .iter()
            .map(|(class, name)| (class.to_string(), Kind::new(name)))
            .collect();
        // what each says of the sections, before knowing what they are
        let mut units: Vec<(String, String)> = vec![];
        for (class, value) in map.iter() {
            if OPTION_KEYS.contains(&class.as_str()) {
                continue;
            }
            let kind = kinds
                .entry(class.to_string())
                .or_insert_with(|| Kind::new(&capitalised(class)));
            let MetaValue::MetaMap(settings) = value else {
                kind.call(&stringify(value));
                continue;
            };
            for (key, value) in settings.iter() {
                let text = stringify(value);
                match key.as_str() {
                    "name" => kind.call(&text),
                    "reference" => {}
                    "within" => units.push((class.to_string(), unit_text(value))),
                    _ => warn(format!("xref: {class} has no setting {key}; ignoring it")),
                }
            }
            if let Some(value) = settings.get("reference") {
                kind.reference = stringify(value);
            }
        }
        let every = map.get("within").map(unit_text);
        // (plain pandoc does not tell a JSON filter of --top-level-division)
        let told = map
            .get("top-level-division")
            .map(stringify)
            .filter(|unit| {
                let known = matches!(unit.as_str(), "part" | "chapter" | "section");
                if !known {
                    warn(format!(
                        "xref: top-level-division: {unit} is not part, chapter or section; ignoring it"
                    ));
                }
                known
            })
            .or_else(|| writer.told_division(meta));
        let says =
            |unit: &str| every.as_deref() == Some(unit) || units.iter().any(|(_, u)| u == unit);
        let class_known = meta.contains_key("documentclass");
        // (numbering within chapters says that there are chapters, but in
        // LaTeX pandoc's own class has none)
        let top = told.clone().unwrap_or_else(|| {
            if says("chapter") && (!latex || class_known) {
                "chapter".into()
            } else {
                "section".into()
            }
        });
        let within = |unit: &str| {
            if matches!(unit, "none" | "false" | "") {
                return Within::Nothing;
            }
            let Some(depth) = depth_of(unit) else {
                warn(format!(
                    "xref: within: {unit} is not a sectioning unit of LaTeX (chapter, section, ...); ignoring it"
                ));
                return Within::Class;
            };
            let level = depth - depth_of(&top).unwrap_or(0) + 1;
            if level < 1 {
                warn(format!(
                    "xref: within: {unit}, but the first headings are {top}s; numbering within those"
                ));
                return Within::Unit(top.clone(), 1);
            }
            Within::Unit(unit.into(), level as usize)
        };
        if let Some(unit) = &every {
            let w = within(unit);
            for (class, kind) in &mut kinds {
                if depth_of(class).is_none() {
                    kind.within = w.clone();
                }
            }
        }
        for (class, unit) in &units {
            if let Some(kind) = kinds.get_mut(class) {
                kind.within = within(unit);
            }
        }
        // (memoir's option to look like article)
        let article = panir::items(meta.get("classoption"))
            .iter()
            .any(|o| stringify(o) == "article");
        Some(Kinds {
            kinds,
            chapters: match top.as_str() {
                _ if article => None,
                "chapter" => Some(1),
                "part" if writer.class_has_chapters(meta) => Some(2),
                _ => None,
            },
            top,
            article,
            css: map.get("css").is_none_or(|v| stringify(v) != "false"),
            used: BTreeSet::new(),
        })
    }

    /// The kind of a div, by its classes: any but those pandoc has elements
    /// for.
    pub fn of_div(&self, classes: &[panir::Text]) -> Option<String> {
        classes
            .iter()
            .map(|c| c.as_str())
            .find(|c| {
                self.kinds.contains_key(*c)
                    && depth_of(c).is_none()
                    && !matches!(*c, "table" | "equation")
            })
            .map(String::from)
    }

    /// The name in captions, and in references.
    pub fn names(&self, class: &str) -> (&str, &str) {
        let kind = &self.kinds[class];
        (&kind.name, &kind.reference)
    }

    /// What a heading is called in a reference: a section, below chapters.
    pub fn heading_name(&self, level: i64) -> &str {
        let class = match depth_of(&self.top).unwrap_or(2) + level - 1 {
            0 => "part",
            1 => "chapter",
            _ => "section",
        };
        &self.kinds[class].reference
    }

    /// The heading levels that come before a kind's number, for a page that
    /// counts (page.rs).
    pub fn levels(&self, class: &str) -> String {
        let to = |level: usize| {
            let levels: Vec<String> = (1..=level).map(|l| l.to_string()).collect();
            levels.join(" ")
        };
        match (&self.kinds[class].within, self.chapters) {
            (Within::Unit(_, level), _) => to(*level),
            (Within::Class, Some(level)) => to(level) + "?",
            _ => String::new(),
        }
    }

    pub fn use_kind(&mut self, class: &str) {
        if !self.used.contains(class) {
            self.used.insert(class.into());
        }
    }

    /// The next number of a kind.
    pub fn next(&mut self, class: &str, sections: &Sections) -> String {
        self.use_kind(class);
        let chapters = self.chapters;
        let kind = self.kinds.get_mut(class).expect("a known kind");
        let prefix = match &kind.within {
            Within::Nothing => String::new(),
            Within::Unit(_, level) => sections.prefix(*level),
            // LaTeX's classes with chapters leave out the 0 before the first
            Within::Class => chapters
                .map(|level| sections.prefix(level))
                .filter(|p| p != "0" && !p.ends_with(".0"))
                .unwrap_or_default(),
        };
        if prefix != kind.last.0 {
            kind.last = (prefix, 0);
        }
        kind.last.1 += 1;
        match &kind.last {
            (prefix, n) if prefix.is_empty() => n.to_string(),
            (prefix, n) => format!("{prefix}.{n}"),
        }
    }

    /// LaTeX's definitions for the kinds in the document.
    pub fn latex(&self) -> Option<Block> {
        let mut lines = vec![];
        for class in &self.used {
            let kind = &self.kinds[class];
            let name = escape(&kind.name);
            if matches!(class.as_str(), "figure" | "table" | "equation") {
                match &kind.within {
                    Within::Class => {}
                    Within::Nothing if self.chapters.is_some() => {
                        lines.push(format!("\\counterwithout{{{class}}}{{chapter}}"))
                    }
                    Within::Nothing => {}
                    Within::Unit(unit, _) => {
                        lines.push(format!("\\counterwithin{{{class}}}{{{unit}}}"))
                    }
                }
                if kind.named && class != "equation" {
                    // (at the start of the document, after babel's)
                    lines.push(format!(
                        "\\AtBeginDocument{{\\renewcommand{{\\{class}name}}{{{name}}}}}"
                    ));
                }
                continue;
            }
            let within = match &kind.within {
                Within::Unit(unit, _) => unit.as_str(),
                Within::Class if self.chapters.is_some() => "chapter",
                _ => "none",
            };
            // (of a class that is not known here, LaTeX knows)
            let ask = match &kind.within {
                Within::Class if within == "none" && !self.article => format!(
                    "\\@ifundefined{{c@chapter}}{{}}{{\\SetupFloatingEnvironment{{{class}}}{{within=chapter}}}}"
                ),
                _ => String::new(),
            };
            // (a package may have made it already, as minted does listing)
            lines.push(format!(
                "\\usepackage{{newfloat}}\n\\makeatletter\\@ifundefined{{{class}}}{{\\DeclareFloatingEnvironment[name={{{name}}},within={within}]{{{class}}}{ask}}}{{}}\\makeatother"
            ));
        }
        (!lines.is_empty()).then(|| Block::raw("latex", lines.join("\n")))
    }
}

impl Kind {
    fn new(name: &str) -> Self {
        Kind {
            name: name.into(),
            reference: name.into(),
            named: false,
            within: Within::Class,
            last: (String::new(), 0),
        }
    }

    fn call(&mut self, name: &str) {
        self.name = name.into();
        self.reference = name.into();
        self.named = true;
    }
}

fn unit_text(value: &MetaValue) -> String {
    match value {
        MetaValue::MetaBool(false) => "none".into(),
        other => stringify(other),
    }
}

pub(crate) fn capitalised(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Text as LaTeX source.
fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            '#' | '$' | '%' | '&' | '_' | '{' | '}' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}
