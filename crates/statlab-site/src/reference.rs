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

    // v1's src/site/reference.test.ts.

    /// Montgomery, Introduction to Statistical Quality Control, Appendix VI, and the NIST/SEMATECH
    /// e-Handbook, section 6.3.2: A2, A3, c4, B3, B4, d2, d3, D3, D4 for n = 2 to 10, 15, 20 and 25.
    const PUBLISHED: [(usize, [f64; 9]); 12] = [
        (2, [1.88, 2.659, 0.7979, 0.0, 3.267, 1.128, 0.853, 0.0, 3.267]),
        (3, [1.023, 1.954, 0.8862, 0.0, 2.568, 1.693, 0.888, 0.0, 2.574]),
        (4, [0.729, 1.628, 0.9213, 0.0, 2.266, 2.059, 0.88, 0.0, 2.282]),
        (5, [0.577, 1.427, 0.94, 0.0, 2.089, 2.326, 0.864, 0.0, 2.114]),
        (6, [0.483, 1.287, 0.9515, 0.03, 1.97, 2.534, 0.848, 0.0, 2.004]),
        (7, [0.419, 1.182, 0.9594, 0.118, 1.882, 2.704, 0.833, 0.076, 1.924]),
        (8, [0.373, 1.099, 0.965, 0.185, 1.815, 2.847, 0.82, 0.136, 1.864]),
        (9, [0.337, 1.032, 0.9693, 0.239, 1.761, 2.97, 0.808, 0.184, 1.816]),
        (10, [0.308, 0.975, 0.9727, 0.284, 1.716, 3.078, 0.797, 0.223, 1.777]),
        (15, [0.223, 0.789, 0.9823, 0.428, 1.572, 3.472, 0.756, 0.347, 1.653]),
        (20, [0.18, 0.68, 0.9869, 0.51, 1.49, 3.735, 0.729, 0.415, 1.585]),
        (25, [0.153, 0.606, 0.9896, 0.565, 1.435, 3.931, 0.708, 0.459, 1.541]),
    ];
    const KEYS: [&str; 9] = ["A2", "A3", "c4", "B3", "B4", "d2", "d3", "D3", "D4"];

    fn values(c: &ControlConstants) -> [f64; 9] {
        [c.a2, c.a3, c.c4, c.b3, c.b4, c.d2, c.d3, c.cap_d3, c.cap_d4]
    }

    #[test]
    fn match_the_published_table() {
        for (n, published) in PUBLISHED {
            let row = control_constants(n).unwrap();
            for ((key, value), published) in KEYS.iter().zip(values(&row)).zip(published) {
                let decimals = if *key == "c4" { 4 } else { 3 };
                // Published tables round each constant, and a few derive D4 from d2 and d3 already
                // rounded: n = 3 prints 1 + 3(0.888)/1.693 = 2.574, where the exact value is 2.5746.
                // One unit in the last place covers both.
                let units = if *key == "D4" && n == 3 { 1.0 } else { 0.5 };
                assert!((value - published).abs() <= 10f64.powi(-decimals) * units + 1e-12, "{key}({n}) = {value}");
            }
            assert!((row.e2 - 3.0 / row.d2).abs() < 1e-12);
        }
    }

    #[test]
    fn derives_every_constant_from_d2_d3_and_c4_by_its_definition() {
        let ControlConstants { n, d2, d3, c4, a2, a3, b3, b4, cap_d3, cap_d4, e2 } = control_constants(12).unwrap();
        let root = (n as f64).sqrt();
        let close = |a: f64, b: f64| assert!((a - b).abs() < 5e-15, "{a} {b}");
        close(a2, 3.0 / (d2 * root));
        close(a3, 3.0 / (c4 * root));
        close(b4, 1.0 + (3.0 * (1.0 - c4 * c4).sqrt()) / c4);
        close(b3, 1.0 - (3.0 * (1.0 - c4 * c4).sqrt()) / c4);
        close(cap_d4, 1.0 + (3.0 * d3) / d2);
        close(cap_d3, 1.0 - (3.0 * d3) / d2);
        close(e2, 3.0 / d2);
        // Lower factors that would come out negative are 0: a range or standard deviation has no lower limit.
        assert_eq!(control_constants(5).unwrap().b3, 0.0);
        assert_eq!(control_constants(6).unwrap().cap_d3, 0.0);
    }

    #[test]
    fn renders_a_table_for_the_sizes_asked_for_and_refuses_others() {
        let html = render_constants(r#"{"from": 2, "to": 4}"#, Lang::En).unwrap();
        assert!(html.contains("<th scope=\"col\">A₂</th>"), "{html}");
        assert_eq!(html.matches("<tr>").count(), 4);
        assert!(html.contains("<th scope=\"row\">2</th><td>1.8800</td><td>2.6587</td><td>0.7979</td><td>0</td><td>3.2665</td>"), "{html}");
        assert!(render_constants(r#"{"from": 2, "to": 3}"#, Lang::Es).unwrap().contains("Constantes de las gráficas de control"));
        assert!(render_constants(r#"{"from": 1, "to": 3}"#, Lang::En).is_err());
        assert!(render_constants(r#"{"from": 2, "to": 200}"#, Lang::En).unwrap_err().0.contains("2 to 50"));
        assert!(render_constants(r#"{"to": 5}"#, Lang::En).is_err());
    }

    #[test]
    fn the_glossary_defines_every_term_in_both_languages_once_per_language() {
        for lang in [Lang::En, Lang::Es] {
            let mut terms: Vec<String> = GLOSSARY.iter().map(|entry| entry.term.get(lang.into()).to_lowercase()).collect();
            terms.sort();
            let repeated: Vec<&[String]> = terms.windows(2).filter(|pair| pair[0] == pair[1]).collect();
            assert!(repeated.is_empty(), "{}: {repeated:?}", lang.code());
            for entry in GLOSSARY {
                assert!(!entry.term.get(lang.into()).trim().is_empty());
                assert!(entry.text.get(lang.into()).encode_utf16().count() > 20, "{}", entry.term.en);
            }
        }
    }

    fn resolve(id: &str) -> Option<String> {
        Some(format!("/learn/{id}/"))
    }

    #[test]
    fn the_glossary_lists_the_terms_alphabetically_each_with_its_other_language_name_and_a_link_to_learn_more() {
        let html = render_glossary(Lang::Es, &resolve, &|_| None).unwrap();
        let terms: Vec<&str> = html
            .match_indices("<dt id=\"")
            .map(|(at, _)| {
                let rest = &html[at + 8..];
                let rest = &rest[rest.find("\">").unwrap() + 2..];
                &rest[..rest.find('<').unwrap()]
            })
            .collect();
        assert_eq!(terms.len(), GLOSSARY.len());
        let options = Options { numeric: false, spanish: true };
        assert!(terms.is_sorted_by(|a, b| statlab_data::collate::locale_compare(a, b, options).is_le()), "{terms:?}");
        assert!(html.contains(
            "<dt id=\"principio-de-pareto\">Principio de Pareto <span class=\"glossary__other\" lang=\"en\">Pareto principle</span></dt>"
        ));
        assert!(html.contains(
            "<dt id=\"media\">Media <span class=\"glossary__other\" lang=\"en\">Mean</span></dt>\n<dd><p>El promedio: la suma de los valores dividida entre N."
        ));
        assert!(html.contains("<a href=\"/learn/descriptive-statistics/\">"));
        // Placeholders are filled in.
        let placeholder = html.match_indices('{').any(|(at, _)| {
            let name: String = html[at + 1..].chars().take_while(char::is_ascii_lowercase).collect();
            !name.is_empty() && html[at + 1 + name.len()..].starts_with('}')
        });
        assert!(!placeholder);
    }

    #[test]
    fn the_glossary_reports_a_link_to_an_article_that_does_not_exist() {
        assert!(render_glossary(Lang::En, &|_| None, &|_| None).is_err());
    }
}
