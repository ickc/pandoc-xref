//! What the filter knows of the writer, and the sections' numbers.

use panir::{Conversion, Meta, MetaValue, stringify};

/// LaTeX's sectioning units, by depth.
const UNITS: [&str; 7] = [
    "part",
    "chapter",
    "section",
    "subsection",
    "subsubsection",
    "paragraph",
    "subparagraph",
];

/// Document classes whose level-1 headings pandoc's LaTeX writer makes
/// chapters.
const CHAPTER_CLASSES: [&str; 9] = [
    "memoir",
    "book",
    "report",
    "scrreprt",
    "scrreport",
    "scrbook",
    "extreport",
    "extbook",
    "tufte-book",
];

pub(crate) fn depth_of(unit: &str) -> Option<i64> {
    UNITS.iter().position(|u| *u == unit).map(|d| d as i64)
}

/// The writer's options: the conversion's options (defaults-file keys) where
/// a host running the filter in process knows them, else its
/// `writer_options`, which libpandoc gives every filter it runs. Plain pandoc
/// gives a JSON filter neither: then the document's metadata can say
/// `number-sections`.
#[derive(Default)]
pub(crate) struct Writer {
    /// `None`: not told.
    pub number_sections: Option<bool>,
    top_level_division: String,
    pub number_offset: Vec<i64>,
    /// A variable (-V).
    pub secnumdepth: Option<String>,
    /// The same.
    documentclass: Option<String>,
}

impl Writer {
    pub fn of(conversion: &Conversion, meta: &Meta) -> Self {
        let Some(o) = conversion
            .options
            .as_ref()
            .or(conversion.writer_options.as_ref())
        else {
            return Writer {
                number_sections: match meta.get("number-sections").map(stringify).as_deref() {
                    Some("true") => Some(true),
                    Some("false") => Some(false),
                    _ => None,
                },
                ..Writer::default()
            };
        };
        let variable = |name: &str| {
            Some(&o["variables"][name])
                .filter(|v| !v.is_null())
                .map(|v| v.as_str().map_or_else(|| v.to_string(), String::from))
        };
        let division = o["top-level-division"].as_str().unwrap_or("default");
        Writer {
            number_sections: Some(o["number-sections"].as_bool().unwrap_or(false)),
            top_level_division: division
                .strip_prefix("top-level-")
                .unwrap_or(division)
                .into(),
            number_offset: o["number-offset"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| n.as_i64())
                .collect(),
            secnumdepth: variable("secnumdepth"),
            documentclass: variable("documentclass"),
        }
    }

    /// The LaTeX unit that level-1 headings are, where the options or the
    /// document class say.
    pub fn told_division(&self, meta: &Meta) -> Option<String> {
        if depth_of(&self.top_level_division).is_some() {
            return Some(self.top_level_division.clone());
        }
        self.class_has_chapters(meta).then(|| "chapter".into())
    }

    /// Whether the document class is one that pandoc knows to have chapters.
    pub fn class_has_chapters(&self, meta: &Meta) -> bool {
        let class = match meta.get("documentclass") {
            // (pandoc 3.15 goes by the document's YAML and by -V, but not by
            // -M, which gives a string)
            Some(MetaValue::MetaString(_)) | None => self.documentclass.clone(),
            value => panir::given(value).map(stringify),
        };
        class.is_some_and(|class| CHAPTER_CLASSES.contains(&class.as_str()))
    }

    /// The same, as pandoc decides it: sections if nothing says.
    pub fn top_level_division(&self, meta: &Meta) -> String {
        self.told_division(meta).unwrap_or_else(|| "section".into())
    }
}

/// The headings' numbers, as `--number-sections` gives them.
pub(crate) struct Sections(Vec<i64>);

impl Sections {
    pub fn new(offset: &[i64]) -> Self {
        let mut n = offset.to_vec();
        n.resize(n.len().max(6), 0);
        Sections(n)
    }

    /// A numbered heading's number: `1.2` at level 2.
    pub fn step(&mut self, level: i64) -> String {
        let level = level.clamp(1, 100) as usize;
        if self.0.len() < level {
            self.0.resize(level, 0);
        }
        self.0[level - 1] += 1;
        self.0[level..].fill(0);
        self.prefix(level)
    }

    /// The numbers down to a level, joined.
    pub fn prefix(&self, level: usize) -> String {
        let parts: Vec<String> = self.0[..level.min(self.0.len())]
            .iter()
            .map(i64::to_string)
            .collect();
        parts.join(".")
    }
}

#[cfg(test)]
mod tests {
    use super::{Sections, Writer};
    use panir::{Conversion, Meta, MetaValue};

    /// What the host does, else what the document says, else nothing.
    #[test]
    fn who_says_that_sections_are_numbered() {
        let said = |host: Option<bool>, meta: Option<MetaValue>| {
            let host = host.map(|n| format!("{{\"number-sections\": {n}}}"));
            let conversion = Conversion::from_parts(None, |k| {
                host.clone().filter(|_| k == "PANDOC_WRITER_OPTIONS")
            });
            let meta = meta.map(|v| ("number-sections".into(), v));
            Writer::of(&conversion, &meta.into_iter().collect::<Meta>()).number_sections
        };
        let yes = Some(MetaValue::MetaBool(true));
        let no = Some(MetaValue::MetaBool(false));
        assert_eq!(said(None, None), None);
        assert_eq!(said(None, yes.clone()), Some(true));
        assert_eq!(said(None, no.clone()), Some(false));
        assert_eq!(
            said(None, Some(MetaValue::MetaString("false".into()))),
            Some(false)
        );
        assert_eq!(said(None, Some(MetaValue::MetaString("2".into()))), None);
        assert_eq!(said(Some(true), no), Some(true));
        assert_eq!(said(Some(false), yes), Some(false));
    }

    #[test]
    fn as_pandoc_numbers_sections() {
        // (pandoc -N, 3.15)
        let mut s = Sections::new(&[]);
        assert_eq!(s.step(2), "0.1");
        assert_eq!(s.step(1), "1");
        assert_eq!(s.step(3), "1.0.1");
        assert_eq!(s.step(2), "1.1");
        assert_eq!(s.step(7), "1.1.0.0.0.0.1");
        // --number-offset=1,4
        let mut s = Sections::new(&[1, 4]);
        assert_eq!(s.step(2), "1.5");
        assert_eq!(s.step(1), "2");
        assert_eq!(s.step(2), "2.1");
    }
}
