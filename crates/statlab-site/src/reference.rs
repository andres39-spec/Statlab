//! The Learn reference pages' generated parts: the table of control chart constants (```constants
//! blocks) and the bilingual glossary (```glossary blocks), both built from data rather than typed,
//! so they always match what StatLab computes and says. A translation of v1's `src/site/reference.ts`.

use statlab_data::collate::{Options, compare_base};
use statlab_data::js;
use statlab_data::json::{self, Js};
use statlab_report::i18n::{Localized, translate};

use crate::glossary::GLOSSARY;
use crate::markdown::anchor_for;
use crate::{Lang, escape_html as esc};

/// What is wrong with a ```constants or ```glossary block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceBlockError(pub String);

/// The exact d2, d3 and c4 for n = 2 to 50 (mpmath, scripts/references/controlCharts.py).
const REFERENCES: &str = include_str!("../../../src/analyses/references/control-charts.json");

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlConstants {
    pub n: usize,
    pub a2: f64,
    pub a3: f64,
    pub c4: f64,
    pub b3: f64,
    pub b4: f64,
    pub d2: f64,
    pub d3: f64,
    pub cap_d3: f64,
    pub cap_d4: f64,
    pub e2: f64,
}

/// The sizes with exact d2, d3 and c4 that the table offers.
const MIN_N: usize = 2;
const MAX_N: usize = 50;

/// The constants for subgroups of n values, from the exact d2 (the mean of the range of n standard
/// normal values), d3 (its standard deviation) and c4 (the mean of the sample standard deviation).
pub fn control_constants(n: usize) -> Result<ControlConstants, ReferenceBlockError> {
    let references = json::parse(REFERENCES).expect("the control chart references are JSON");
    let exact = references.get("constants").and_then(|c| c.get(&n.to_string()));
    let value = |key: &str| match exact.and_then(|e| e.get(key)) {
        Some(Js::Number(v)) => Some(*v),
        _ => None,
    };
    let (Some(d2), Some(d3), Some(c4)) = (value("d2"), value("d3"), value("c4")) else {
        return Err(ReferenceBlockError(format!("no constants for n = {n}")));
    };
    let root = (n as f64).sqrt();
    let s = (3.0 * (1.0 - c4 * c4).sqrt()) / c4;
    Ok(ControlConstants {
        n,
        a2: 3.0 / (d2 * root),
        a3: 3.0 / (c4 * root),
        c4,
        b3: js::max(0.0, 1.0 - s),
        b4: 1.0 + s,
        d2,
        d3,
        cap_d3: js::max(0.0, 1.0 - (3.0 * d3) / d2),
        cap_d4: 1.0 + (3.0 * d3) / d2,
        e2: 3.0 / d2,
    })
}

/// A column of the table: its heading and how to read it.
type Column = (&'static str, fn(&ControlConstants) -> f64);

const COLUMNS: [Column; 10] = [
    ("A₂", |c| c.a2),
    ("A₃", |c| c.a3),
    ("c₄", |c| c.c4),
    ("B₃", |c| c.b3),
    ("B₄", |c| c.b4),
    ("d₂", |c| c.d2),
    ("d₃", |c| c.d3),
    ("D₃", |c| c.cap_d3),
    ("D₄", |c| c.cap_d4),
    ("E₂", |c| c.e2),
];

const CAPTION: Localized = Localized {
    en: "Control chart constants for subgroups of n values",
    es: "Constantes de las gráficas de control para subgrupos de n valores",
};

/// A ```constants block: {"from": 2, "to": 25} gives a row for each n from 2 to 25.
pub fn render_constants(json_text: &str, lang: Lang) -> Result<String, ReferenceBlockError> {
    let options = json::parse(json_text).map_err(|_| ReferenceBlockError("constants: not valid JSON".to_owned()))?;
    let size = |value: Option<&Js>| match value {
        Some(Js::Number(v)) if v.trunc() == *v && *v >= MIN_N as f64 && *v <= MAX_N as f64 => Some(*v as usize),
        _ => None,
    };
    let (Some(from), Some(to)) = (size(options.get("from")), size(options.get("to"))) else {
        return Err(too_wide());
    };
    if from > to {
        return Err(too_wide());
    }
    let mut rows = Vec::new();
    for n in from..=to {
        let row = control_constants(n)?;
        // Four decimals, and 0 for a lower factor that is 0 by definition.
        let cells: String = COLUMNS
            .iter()
            .map(|(_, get)| {
                let v = get(&row);
                format!("<td>{}</td>", if v == 0.0 { "0".to_owned() } else { js::to_fixed(v, 4) })
            })
            .collect();
        rows.push(format!("<tr><th scope=\"row\">{n}</th>{cells}</tr>"));
    }
    let head: String = COLUMNS.iter().map(|(head, _)| format!("<th scope=\"col\">{head}</th>")).collect();
    Ok(format!(
        "<div class=\"table-wrap\"><table class=\"constants\">\n<caption>{}</caption>\n<thead><tr><th scope=\"col\">n</th>{head}</tr></thead>\n<tbody>\n{}\n</tbody>\n</table></div>\n",
        esc(CAPTION.get(lang.into())),
        rows.join("\n")
    ))
}

fn too_wide() -> ReferenceBlockError {
    ReferenceBlockError(format!("constants: \"from\" and \"to\" must be whole numbers from {MIN_N} to {MAX_N}, \"from\" first"))
}

const MORE: Localized = Localized { en: "More: {title}", es: "Más: {title}" };

/// `text.charAt(0).toLocaleUpperCase() + text.slice(1)`.
fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A ```glossary block: every term of the glossary in alphabetical order, with its name in the
/// other language and a link to the article that explains it. `resolve` gives an article's address
/// in this language, and `title_of` its title.
pub fn render_glossary(
    lang: Lang,
    resolve: &dyn Fn(&str) -> Option<String>,
    title_of: &dyn Fn(&str) -> Option<String>,
) -> Result<String, ReferenceBlockError> {
    let other = lang.other();
    let options = Options { numeric: true, spanish: lang == Lang::Es };
    let mut entries: Vec<_> = GLOSSARY.iter().collect();
    entries.sort_by(|a, b| compare_base(a.term.get(lang.into()), b.term.get(lang.into()), options));
    let mut anchors = std::collections::HashSet::new();
    let mut items = Vec::new();
    for entry in entries {
        let term = capitalize(entry.term.get(lang.into()));
        let mut id = anchor_for(&term);
        while anchors.contains(&id) {
            id = format!("{id}-2");
        }
        anchors.insert(id.clone());
        let Some(path) = resolve(entry.article) else {
            return Err(ReferenceBlockError(format!("glossary: \"{term}\" links to unknown article \"{}\"", entry.article)));
        };
        let title = title_of(entry.article);
        let text = capitalize(&translate(&entry.text, lang.into(), entry.vars));
        let other_term = capitalize(entry.term.get(other.into()));
        let alias = if other_term == term {
            String::new()
        } else {
            format!(" <span class=\"glossary__other\" lang=\"{}\">{}</span>", other.code(), esc(&other_term))
        };
        let more = match &title {
            Some(title) => translate(&MORE, lang.into(), &[("title", title)]),
            None => entry.article.to_owned(),
        };
        let link = format!("<a href=\"{}\">{}</a>", esc(&path), esc(&more));
        items.push(format!("<dt id=\"{id}\">{}{alias}</dt>\n<dd><p>{} {link}</p></dd>", esc(&term), esc(&text)));
    }
    Ok(format!("<dl class=\"glossary\">\n{}\n</dl>\n", items.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_the_published_constants() {
        // Montgomery, Introduction to Statistical Quality Control, Appendix VI: n = 5.
        let c = control_constants(5).unwrap();
        let four = |v: f64| js::to_fixed(v, 4);
        assert_eq!([four(c.a2), four(c.d2), four(c.cap_d4), four(c.c4)], ["0.5768", "2.3259", "2.1145", "0.9400"]);
        assert_eq!(c.cap_d3, 0.0);
    }

    #[test]
    fn refuses_sizes_outside_the_table() {
        assert!(render_constants(r#"{"from": 1, "to": 5}"#, Lang::En).is_err());
        assert!(render_constants(r#"{"from": 6, "to": 5}"#, Lang::En).is_err());
        assert!(render_constants("{", Lang::En).is_err());
        assert!(render_constants(r#"{"from": 2, "to": 3}"#, Lang::Es).unwrap().contains("<td>1.8800</td>"));
    }
}
