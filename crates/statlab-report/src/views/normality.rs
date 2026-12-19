//! The normality test as a view (`normalityView.ts`): one table row, the probability plot, the
//! reading and a glossary.

use super::descriptive::statistic as stat_text;
use super::result_strings as results;
use super::results::{NormalityResult, PValue};
use super::{ResultView, Say, TableData, ViewGraph, ViewTable, chart_decimal, entry, numeric_column, text_column, tick};
use crate::charts::probability_plot::{ProbabilityPlotInput, ProbabilityScale, probability_plot_drawing};
use crate::i18n::strings as ui;
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

/// The statistic's short name, as the table heads it (`TEST_SYMBOL`).
pub fn test_symbol(test: &str) -> &'static str {
    match test {
        "ad" => "AD",
        "rj" => "RJ",
        _ => "KS",
    }
}

/// `TEST_NAME`.
pub fn test_name(test: &str) -> Localized {
    match test {
        "ad" => results::normalityAd,
        "rj" => results::normalityRj,
        _ => results::normalityKs,
    }
}

fn glossary_of(test: &str) -> Localized {
    match test {
        "ad" => results::glossaryAd,
        "rj" => results::glossaryRj,
        _ => results::glossaryKs,
    }
}

/// A p-value to three decimals, or its bound: 0.313, <0.005, >0.100.
pub fn format_p(p: Option<&PValue>, regional: Regional) -> String {
    match p {
        None => "*".to_owned(),
        Some(p) => format!("{}{}", p.bound.as_deref().unwrap_or(""), tick(p.value, 3.0, regional)),
    }
}

/// A p-value for a sentence: 0.313, or "less than 0.005" for a bound.
pub fn p_in_words(p: &PValue, regional: Regional, lang: Lang) -> String {
    let value = tick(p.value, 3.0, regional);
    match p.bound.as_deref() {
        // `p.bound ? …`: an empty bound is no bound.
        Some(bound) if !bound.is_empty() => {
            Say(lang).v(if bound == "<" { results::pLessThan } else { results::pMoreThan }, &[("p", &value)])
        }
        _ => value,
    }
}

/// Whether a p-value is below 0.05: the usual sign the data are not normal.
pub fn significant(p: &PValue) -> bool {
    match p.bound.as_deref() {
        Some("<") => p.value <= 0.05,
        Some(">") => false,
        _ => p.value < 0.05,
    }
}

/// `test.replace(/ \(.*\)$/, '')`: the name without a closing parenthesis, as " (like Shapiro-Wilk)".
fn without_aside(text: &str) -> String {
    // `.` does not match a line break; the test names have none.
    match text.find(" (") {
        Some(at) if text.ends_with(')') && !text[at..].contains(['\n', '\r', '\u{2028}', '\u{2029}']) => text[..at].to_owned(),
        _ => text.to_owned(),
    }
}

pub fn normality_view(result: &NormalityResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let stat = |value: Option<f64>| stat_text(value, result.decimals, regional);
    let symbol = test_symbol(&result.test);
    let statistic = result.statistic.map_or("*".to_owned(), |value| tick(value, 3.0, regional));
    let p = format_p(result.p.as_ref(), regional);
    let head = vec![
        t.t(ui::normalityVariable),
        t.t(results::statN),
        t.t(results::statNMissing),
        t.t(results::statMean),
        t.t(results::statStDev),
        symbol.to_owned(),
        t.t(results::normalityPValue),
    ];
    let (n, missing) = (js::number_to_string(result.n), js::number_to_string(result.missing));
    let (mean, stdev) = (stat(result.mean), stat(result.stdev));
    let table = TableData {
        rows: vec![vec![result.name.clone(), n.clone(), missing.clone(), mean.clone(), stdev.clone(), statistic.clone(), p.clone()]],
        numeric: (0..head.len()).map(|i| i > 0).collect(),
        sheet: Worksheet {
            columns: vec![
                text_column(&head[0], [result.name.clone()]),
                numeric_column(&head[1], [Some(result.n)]),
                numeric_column(&head[2], [Some(result.missing)]),
                numeric_column(&head[3], [result.mean]),
                numeric_column(&head[4], [result.stdev]),
                numeric_column(&head[5], [result.statistic]),
                // As shown, so a bound stays a bound.
                text_column(&head[6], [p.clone()]),
            ],
        },
        head,
    };

    let test = t.t(test_name(&result.test));
    let vars = |test: &str| -> Vec<(&'static str, String)> {
        vec![
            ("name", result.name.clone()),
            ("n", n.clone()),
            ("mean", mean.clone()),
            ("stdev", stdev.clone()),
            ("test", test.to_owned()),
            ("statistic", statistic.clone()),
            ("p", p.clone()),
        ]
    };
    let with = |text: Localized, vars: &[(&'static str, String)]| {
        let vars: Vec<(&str, &str)> = vars.iter().map(|(name, value)| (*name, value.as_str())).collect();
        t.v(text, &vars)
    };
    let all = vars(&test);
    let label = with(results::normalityPlotLabel, &vars(symbol));
    let title = with(results::normalityPlotTitle, &all);
    let tip = |value: f64, percent: f64| {
        t.v(results::normalityPointTip, &[("value", &tick(value, result.decimals, regional)), ("percent", &tick(percent, 1.0, regional))])
    };
    let drawing = probability_plot_drawing(&ProbabilityPlotInput {
        title: title.clone(),
        subtitle: format!("{} · {symbol} {statistic} · {} {p}", with(results::normalityPlotSubtitle, &all), t.t(results::normalityPValue)),
        x_title: result.name.clone(),
        y_title: t.t(results::normalityPercent),
        label,
        sorted: result.sorted.clone(),
        percent: result.percent.clone(),
        scale: ProbabilityScale::Normal,
        log_x: false,
        mean: result.mean,
        stdev: result.stdev,
        line: None,
        band: false,
        tip: &tip,
        decimal: chart_decimal(regional),
        width: None,
        height: None,
    });

    let mut sentences: Vec<String> = Vec::new();
    match (&result.p, result.statistic) {
        _ if result.n < 3.0 => sentences.push(with(results::normalityExplainTooFew, &all)),
        (Some(pv), Some(_)) => {
            sentences.push(with(results::normalityExplainWhat, &vars(&without_aside(&test))));
            let in_words = p_in_words(pv, regional, lang);
            if significant(pv) {
                sentences.push(t.v(results::normalityExplainNot, &[("p", &in_words)]));
                if result.n > 500.0 {
                    sentences.push(t.t(results::normalityExplainLarge));
                }
            } else {
                sentences.push(t.v(results::normalityExplainFits, &[("p", &in_words)]));
                if result.n < 20.0 {
                    sentences.push(t.t(results::normalityExplainFew));
                }
            }
            sentences.push(t.t(results::normalityExplainCapability));
        }
        _ => sentences.push(with(results::normalityExplainSame, &all)),
    }

    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable {
            table,
            titles: Some(vec![
                None,
                Some(t.t(results::statNTitle)),
                Some(t.t(results::statNMissingTitle)),
                None,
                Some(t.t(results::statStDevTitle)),
                Some(test.clone()),
                None,
            ]),
            caption: None,
        }],
        graphs: vec![ViewGraph { title, drawing, parts: Vec::new(), key: Some(t.t(results::normalityPlotKey)) }],
        explain: vec![sentences.join(" ")],
        glossary: vec![
            entry(symbol.to_owned(), t.t(glossary_of(&result.test))),
            entry(t.t(results::normalityPValue), t.t(results::glossaryPValue)),
        ],
    }
}
