//! Graph › Probability plot as a view (`probabilityPlotView.ts`): the fitted parameters and goodness
//! of fit, the fitted percentiles with their confidence intervals, one plot per column, a reading and
//! a glossary.

use super::descriptive::statistic;
use super::distribution_text::distribution_name;
use super::normality::{format_p, p_in_words, significant};
use super::pareto::is_integer;
use super::plain;
use super::result_strings as results;
use super::results::{ProbabilityPlotColumn, ProbabilityPlotResult};
use super::test_result::render;
use super::{
    GlossaryEntry, ResultView, Say, TableData, ViewGraph, ViewTable, chart_decimal, entry, list_format, numeric_column, text_column, tick,
};
use crate::charts::probability_plot::{FittedLine, ProbabilityPlotInput, ProbabilityScale, probability_plot_drawing};
use crate::i18n::strings as ui;
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

/// A parameter's heading, its name in sentences, what its heading means, and whether it is in the
/// data's units (else shown to 4 decimals).
struct Parameter {
    label: Localized,
    name: Localized,
    title: Option<Localized>,
    in_units: bool,
}

/// `PARAMETERS`.
fn parameters(distribution: &str) -> Vec<Parameter> {
    let p = |label: Localized, name: Localized, title: Option<Localized>, in_units: bool| Parameter { label, name, title, in_units };
    match distribution {
        "normal" => {
            vec![p(results::statMean, ui::paramMean, None, true), p(results::statStDev, ui::paramSd, Some(results::statStDevTitle), true)]
        }
        "lognormal" => vec![p(ui::paramLocation, ui::paramLocation, None, false), p(ui::paramScale, ui::paramScale, None, false)],
        "exponential" => vec![p(ui::paramScale, ui::paramScale, None, true)],
        _ => vec![p(ui::paramShape, ui::paramShape, None, false), p(ui::paramScale, ui::paramScale, None, true)],
    }
}

/// The name inside a sentence, as in “a fitted normal distribution” (`IN_SENTENCE`).
fn in_sentence(distribution: &str) -> Localized {
    match distribution {
        "normal" => results::ppNameNormal,
        "lognormal" => results::ppNameLognormal,
        "exponential" => results::ppNameExponential,
        _ => results::ppNameWeibull,
    }
}

fn glossary_of(distribution: &str) -> Localized {
    match distribution {
        "normal" => results::ppGlossaryNormal,
        "lognormal" => results::ppGlossaryLognormal,
        "exponential" => results::ppGlossaryExponential,
        _ => results::ppGlossaryWeibull,
    }
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

pub fn probability_plot_view(result: &ProbabilityPlotResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let distribution = result.distribution.as_str();
    let level = result.level;
    let parameters = parameters(distribution);
    let with_p = distribution == "normal" || distribution == "lognormal";
    let distribution_text = distribution_name(distribution).map_or_else(|| "undefined".to_owned(), |name| t.t(name));
    let lower_name = t.t(in_sentence(distribution));
    let level_text = level.map_or_else(String::new, |level| tick(level, if is_integer(level) { 0.0 } else { 1.0 }, regional));
    let value = |column: &ProbabilityPlotColumn, x: Option<f64>| statistic(x, column.decimals, regional);
    let parameter = |column: &ProbabilityPlotColumn, i: usize| match column.params.get(i) {
        None => "*".to_owned(),
        Some(&x) => {
            if parameters[i].in_units {
                value(column, Some(x))
            } else {
                tick(x, 4.0, regional)
            }
        }
    };
    let ad = |column: &ProbabilityPlotColumn| column.ad.map_or_else(|| "*".to_owned(), |ad| tick(ad, 3.0, regional));

    // The fits, one row per column.
    let mut head = vec![t.t(results::analysisVariable), t.t(results::statN), t.t(results::statNMissing)];
    head.extend(parameters.iter().map(|p| t.t(p.label)));
    head.push("AD".to_owned());
    if with_p {
        head.push(t.t(results::normalityPValue));
    }
    let rows: Vec<Vec<String>> = result
        .columns
        .iter()
        .map(|column| {
            let mut row = vec![column.name.clone(), number(column.n), number(column.missing)];
            row.extend((0..parameters.len()).map(|i| parameter(column, i)));
            row.push(ad(column));
            if with_p {
                row.push(format_p(column.p.as_ref(), regional));
            }
            row
        })
        .collect();
    let mut columns = vec![
        text_column(&head[0], result.columns.iter().map(|column| column.name.clone())),
        numeric_column(&head[1], result.columns.iter().map(|column| Some(column.n))),
        numeric_column(&head[2], result.columns.iter().map(|column| Some(column.missing))),
    ];
    for i in 0..parameters.len() {
        columns.push(numeric_column(&head[3 + i], result.columns.iter().map(|column| column.params.get(i).copied())));
    }
    columns.push(numeric_column("AD", result.columns.iter().map(|column| column.ad)));
    if with_p {
        // As shown, so a bound stays a bound.
        columns.push(text_column(&head[head.len() - 1], rows.iter().map(|row| row[row.len() - 1].clone())));
    }
    let mut titles = vec![None, Some(t.t(results::statNTitle)), Some(t.t(results::statNMissingTitle))];
    titles.extend(parameters.iter().map(|p| p.title.map(|title| t.t(title))));
    titles.push(Some(t.t(results::ppAdTitle)));
    titles.push(None);
    let fits = ViewTable {
        caption: Some(t.v(results::ppFitsCaption, &[("distribution", &lower_name)])),
        table: TableData { numeric: (0..head.len()).map(|i| i > 0).collect(), head, rows, sheet: Worksheet { columns } },
        titles: Some(titles),
    };

    let fitted: Vec<&ProbabilityPlotColumn> = result.columns.iter().filter(|column| column.problem.is_none()).collect();
    let percentiles = fitted.iter().map(|column| {
        let mut percent_head = vec![t.t(results::ppPercent), t.t(results::ppPercentile)];
        if level.is_some() {
            percent_head.push(t.t(results::ppLower));
            percent_head.push(t.t(results::ppUpper));
        }
        let entries = &column.percentiles;
        let mut sheet = vec![
            numeric_column(&percent_head[0], entries.iter().map(|entry| Some(entry.percent))),
            numeric_column(&percent_head[1], entries.iter().map(|entry| Some(entry.value))),
        ];
        if level.is_some() {
            sheet.push(numeric_column(&percent_head[2], entries.iter().map(|entry| entry.lower)));
            sheet.push(numeric_column(&percent_head[3], entries.iter().map(|entry| entry.upper)));
        }
        ViewTable {
            caption: Some(match level {
                None => t.v(results::ppPercentilesCaption, &[("name", &column.name)]),
                Some(_) => t.v(results::ppPercentilesLevelCaption, &[("name", &column.name), ("level", &level_text)]),
            }),
            table: TableData {
                rows: entries
                    .iter()
                    .map(|entry| {
                        let mut row = vec![tick(entry.percent, 0.0, regional), value(column, Some(entry.value))];
                        if level.is_some() {
                            row.push(value(column, entry.lower));
                            row.push(value(column, entry.upper));
                        }
                        row
                    })
                    .collect(),
                numeric: percent_head.iter().map(|_| true).collect(),
                sheet: Worksheet { columns: sheet },
                head: percent_head,
            },
            titles: Some(vec![Some(t.t(results::ppPercentTitle)), Some(t.t(results::ppPercentileTitle))]),
        }
    });
    let percentiles: Vec<ViewTable> = percentiles.collect();

    // “mean 410.83 and standard deviation 7.51”
    let parameters_text = |column: &ProbabilityPlotColumn| {
        let items: Vec<String> =
            parameters.iter().enumerate().map(|(i, p)| format!("{} {}", t.t(p.name).to_lowercase(), parameter(column, i))).collect();
        list_format(&items, lang)
    };
    let mut graphs: Vec<ViewGraph> = Vec::new();
    for (plot, column) in fitted.iter().enumerate() {
        let p = format_p(column.p.as_ref(), regional);
        let parameters_words = parameters_text(column);
        let ad_text = ad(column);
        let n = number(column.n);
        let vars = [
            ("name", column.name.as_str()),
            ("distribution", &lower_name),
            ("n", &n),
            ("parameters", &parameters_words),
            ("ad", &ad_text),
            ("p", &p),
        ];
        let mut subtitle = vec![
            distribution_text.clone(),
            parameters
                .iter()
                .enumerate()
                .map(|(i, q)| format!("{} {}", t.t(q.label), parameter(column, i)))
                .collect::<Vec<_>>()
                .join(" · "),
            format!("N {n}"),
            format!("AD {ad_text}"),
        ];
        if with_p {
            subtitle.push(format!("{} {p}", t.t(results::normalityPValue)));
        }
        let tip = |x: f64, percent: f64| {
            t.v(results::normalityPointTip, &[("value", &tick(x, column.decimals, regional)), ("percent", &tick(percent, 1.0, regional))])
        };
        let drawing = probability_plot_drawing(&ProbabilityPlotInput {
            title: t.v(results::normalityPlotTitle, &vars),
            subtitle: subtitle.join(" · "),
            x_title: column.name.clone(),
            y_title: t.t(results::normalityPercent),
            label: t.v(if with_p { results::ppPlotLabelP } else { results::ppPlotLabel }, &vars),
            sorted: column.sorted.clone(),
            percent: column.percent.clone(),
            scale: if with_p { ProbabilityScale::Normal } else { ProbabilityScale::Weibull },
            log_x: distribution != "normal",
            mean: None,
            stdev: None,
            line: column.line.as_ref().map(|line| FittedLine {
                percent: line.percent.clone(),
                fit: line.fit.clone(),
                lower: line.lower.clone(),
                upper: line.upper.clone(),
            }),
            band: level.is_some(),
            tip: &tip,
            decimal: chart_decimal(regional),
            width: None,
            height: None,
        });
        let key = match level {
            None => t.v(results::ppKey, &[("distribution", &lower_name)]),
            Some(_) => t.v(results::ppKeyBand, &[("distribution", &lower_name), ("level", &level_text)]),
        };
        graphs.push(ViewGraph { title: t.v(results::normalityPlotTitle, &vars), drawing, parts: Vec::new(), key: Some(key) }.as_plot(plot));
    }

    let mut explain: Vec<String> = result
        .columns
        .iter()
        .map(|column| {
            let parameters_words = parameters_text(column);
            let ad_text = ad(column);
            let n = number(column.n);
            let vars = [
                ("name", column.name.as_str()),
                ("distribution", &lower_name),
                ("n", &n),
                ("parameters", &parameters_words),
                ("ad", &ad_text),
            ];
            match column.problem.as_deref() {
                Some("nonpositive") => return t.v(results::ppExplainNonpositive, &vars),
                Some("few") => return t.v(results::ppExplainFew, &vars),
                _ => {}
            }
            let mut sentences = vec![t.v(results::ppExplainFit, &vars)];
            if let Some(p) = &column.p {
                let words = p_in_words(p, regional, lang);
                let in_words = [vars[0], vars[1], vars[2], vars[3], vars[4], ("p", words.as_str())];
                sentences.push(t.v(if significant(p) { results::ppExplainNot } else { results::ppExplainFits }, &in_words));
                if !significant(p) && column.n < 20.0 {
                    sentences.push(t.t(results::ppExplainFewValues));
                }
            } else {
                sentences.push(t.v(results::ppExplainNoP, &vars));
            }
            let at = |percent: f64| column.percentiles.iter().find(|entry| entry.percent == percent);
            if let (Some(ten), Some(half)) = (at(10.0), at(50.0)) {
                sentences.push(t.v(
                    results::ppExplainPercentiles,
                    &[("p10", &value(column, Some(ten.value))), ("p50", &value(column, Some(half.value)))],
                ));
            }
            sentences.join(" ")
        })
        .collect();
    if !fitted.is_empty() {
        explain.push(t.t(results::ppExplainCompare));
    }

    let mut glossary: Vec<GlossaryEntry> =
        vec![entry(distribution_text, t.t(glossary_of(distribution))), entry("AD".to_owned(), t.t(results::ppGlossaryAd))];
    if with_p {
        glossary.push(entry(t.t(results::normalityPValue), t.v(results::ppGlossaryP, &[("distribution", &lower_name)])));
    }
    glossary.push(entry(t.t(results::ppPercentile), t.t(results::ppGlossaryPercentile)));
    if level.is_some() {
        glossary.push(entry(t.t(results::ppConfidence), t.v(results::ppGlossaryConfidence, &[("level", &level_text)])));
    }
    glossary.push(entry(t.t(results::ppPlottingPosition), t.t(results::ppGlossaryPosition)));

    // In plain words and The details.
    let s = serde_json::Value::String;
    let shape = match distribution {
        "normal" => "plainPpShapeNormal",
        "lognormal" => "plainPpShapeLognormal",
        "exponential" => "plainPpShapeExponential",
        _ => "plainPpShapeWeibull",
    };
    let mut plain = vec![plain::m("plainPpWhat", &[("shape", plain::p(shape))])];
    for column in &result.columns {
        let name = s(column.name.clone());
        let mut said = Vec::new();
        match column.problem.as_deref() {
            Some("nonpositive") => said.push(plain::m("plainPpNonpositive", &[("name", name)])),
            Some("few") => said.push(plain::m("plainPpTooFew", &[("name", name)])),
            _ => {
                match &column.p {
                    Some(p) => {
                        said.push(plain::m("plainPpP", &[("name", name), ("p", s(p_in_words(p, regional, lang)))]));
                        if significant(p) {
                            said.push(plain::p("plainPpNot"));
                        } else {
                            said.push(plain::p("plainPpFits"));
                            if column.n < 20.0 {
                                said.push(plain::p("plainBellFew"));
                            }
                        }
                    }
                    None => said.push(plain::m("plainPpNoP", &[("name", name)])),
                }
                let at = |percent: f64| column.percentiles.iter().find(|entry| entry.percent == percent);
                if let (Some(ten), Some(half)) = (at(10.0), at(50.0)) {
                    said.push(plain::m(
                        "plainPpSpots",
                        &[("p10", s(value(column, Some(ten.value)))), ("p50", s(value(column, Some(half.value))))],
                    ));
                }
            }
        }
        plain.push(plain::join(said));
    }
    plain.push(plain::p("plainPpNext"));
    let plain = render(&plain, 0.0, regional, lang);
    let details = render(&[plain::m("detailsPp", &[("distribution", s(lower_name.clone()))])], 0.0, regional, lang);

    let mut tables = vec![fits];
    tables.extend(percentiles);
    ResultView { plain, details, tables, graphs, explain, glossary }
}
