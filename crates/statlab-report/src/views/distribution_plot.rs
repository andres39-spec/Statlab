//! Graph › Distribution plot as a view (`distributionPlotView.ts`): a table of the distributions'
//! means and standard deviations, the shaded area's probability, the graph, a reading in words and a
//! glossary.

use super::distribution_text::describe_distribution;
use super::plain;
use super::result_strings as results;
use super::results::{DistributionCurve, DistributionPlotResult, DistributionShade};
use super::test_result::render;
use super::{
    GlossaryEntry, ResultView, Say, TableData, ViewGraph, ViewTable, chart_decimal, entry, numeric_column, text_column, with_mark,
};
use crate::charts::distribution_plot::{DistributionPlotInput, PlottedCurve, Shade, ShadedArea, distribution_plot_drawing};
use crate::i18n::{Lang, Localized};
use statlab_core::distribution_catalog::DistributionId;
use statlab_data::format::format_number;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

/// A value for labels and sentences, to 5 significant digits.
pub fn short_number(value: f64, regional: Regional) -> String {
    format_number(js::number(&js::to_precision(value, 5)), regional)
}

/// A probability: 4 decimals, or 3 significant digits below 0.001.
pub fn format_probability(p: f64, regional: Regional) -> String {
    let text = if p == 0.0 || p == 1.0 {
        js::number_to_string(p)
    } else if p > 0.99995 {
        format!(">{}", js::to_fixed(0.9999, 4))
    } else if p >= 0.001 {
        js::to_fixed(p, 4)
    } else {
        js::to_precision(p, 3)
    };
    with_mark(text, regional)
}

fn describe_curve(curve: &DistributionCurve, regional: Regional, lang: Lang) -> String {
    let params: Vec<&str> =
        DistributionId::parse(&curve.id).map(|id| id.spec().params.iter().map(|param| param.id).collect()).unwrap_or_default();
    describe_distribution(&curve.id, &params, &curve.values, lang, &|value| format_number(value, regional))
}

fn area_of(area: &str) -> ShadedArea {
    match area {
        "right" => ShadedArea::Right,
        "left" => ShadedArea::Left,
        "middle" => ShadedArea::Middle,
        _ => ShadedArea::Both,
    }
}

/// The shaded pieces as P(…) expressions with their probabilities: one row each, and the total for both tails.
fn shade_rows(shade: &DistributionShade, regional: Regional, lang: Lang) -> Vec<(String, f64)> {
    let t = Say(lang);
    let cut = |k: usize| shade.cuts.get(k).map_or_else(|| "undefined".to_owned(), |&cut| short_number(cut, regional));
    let piece = |k: usize| shade.pieces.get(k).copied().unwrap_or(f64::NAN);
    let (a, b) = (cut(0), cut(1));
    match area_of(&shade.area) {
        ShadedArea::Right => vec![(format!("P(X ≥ {a})"), shade.probability)],
        ShadedArea::Left => vec![(format!("P(X ≤ {a})"), shade.probability)],
        ShadedArea::Middle => vec![(format!("P({a} ≤ X ≤ {b})"), shade.probability)],
        ShadedArea::Both => {
            vec![(format!("P(X ≤ {a})"), piece(0)), (format!("P(X ≥ {b})"), piece(1)), (t.t(results::dpBothTails), shade.probability)]
        }
    }
}

pub fn distribution_plot_view(result: &DistributionPlotResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let names: Vec<String> = result.curves.iter().map(|curve| describe_curve(curve, regional, lang)).collect();
    let moment =
        |value: Option<f64>| value.map_or_else(|| "*".to_owned(), |value| format_number(js::number(&js::to_precision(value, 6)), regional));
    let head = vec![t.t(results::dpDistribution), t.t(results::statMean), t.t(results::statStDev)];
    let mut tables: Vec<ViewTable> = vec![ViewTable {
        table: TableData {
            rows: result.curves.iter().enumerate().map(|(i, curve)| vec![names[i].clone(), moment(curve.mean), moment(curve.sd)]).collect(),
            numeric: vec![false, true, true],
            sheet: Worksheet {
                columns: vec![
                    text_column(&head[0], names.iter().cloned()),
                    numeric_column(&head[1], result.curves.iter().map(|curve| curve.mean)),
                    numeric_column(&head[2], result.curves.iter().map(|curve| curve.sd)),
                ],
            },
            head,
        },
        titles: Some(vec![None, None, Some(t.t(results::statStDevTitle))]),
        caption: None,
    }];

    let shade = result.shade.as_ref();
    let first = result.curves.first();
    let rows = shade.map_or_else(Vec::new, |shade| shade_rows(shade, regional, lang));
    if shade.is_some() {
        let shade_head = vec![t.t(results::dpArea), t.t(results::dpProbability)];
        tables.push(ViewTable {
            caption: Some(t.t(results::dpShadedCaption)),
            table: TableData {
                rows: rows.iter().map(|(area, p)| vec![area.clone(), format_probability(*p, regional)]).collect(),
                numeric: vec![false, true],
                sheet: Worksheet {
                    columns: vec![
                        text_column(&shade_head[0], rows.iter().map(|(area, _)| area.clone())),
                        numeric_column(&shade_head[1], rows.iter().map(|(_, p)| Some(*p))),
                    ],
                },
                head: shade_head,
            },
            titles: None,
        });
    }

    let all_discrete = result.curves.iter().all(|curve| curve.discrete);
    let none_discrete = result.curves.iter().all(|curve| !curve.discrete);
    let y_title = t.t(if all_discrete {
        results::dpProbability
    } else if none_discrete {
        results::dpDensity
    } else {
        results::dpDensityOrProbability
    });
    let shade_text: Vec<String> = match shade {
        Some(shade) => rows
            .iter()
            .enumerate()
            .filter(|(i, _)| shade.area != "both" || *i < 2)
            .map(|(_, (area, p))| format!("{area} = {}", format_probability(*p, regional)))
            .collect(),
        None => Vec::new(),
    };
    let label =
        std::iter::once(t.v(results::dpPlotLabel, &[("names", &names.join("; "))])).chain(shade_text).collect::<Vec<_>>().join(". ");
    let tips: Vec<Box<dyn Fn(f64, f64) -> String + '_>> = result
        .curves
        .iter()
        .enumerate()
        .map(|(i, curve)| {
            let name = &names[i];
            Box::new(move |x: f64, y: f64| {
                if curve.discrete {
                    format!("P(X = {}) = {}", format_number(x, regional), format_probability(y, regional))
                } else {
                    name.clone()
                }
            }) as Box<dyn Fn(f64, f64) -> String + '_>
        })
        .collect();
    let drawing = distribution_plot_drawing(&DistributionPlotInput {
        title: t.t(results::dpPlotTitle),
        subtitle: if result.curves.len() == 1 { names.first().cloned() } else { None },
        label,
        x_title: "X".to_owned(),
        y_title,
        curves: result
            .curves
            .iter()
            .enumerate()
            .map(|(i, curve)| PlottedCurve {
                name: names[i].clone(),
                discrete: curve.discrete,
                x: curve.x.clone(),
                y: curve.y.clone(),
                tip: tips[i].as_ref(),
            })
            .collect(),
        shade: shade.map(|shade| Shade {
            area: area_of(&shade.area),
            cuts: shade.cuts.clone(),
            pieces: if shade.area == "both" {
                shade.pieces.iter().map(|&p| format_probability(p, regional)).collect()
            } else {
                vec![format_probability(shade.probability, regional)]
            },
            cut_labels: shade.cuts.iter().map(|&cut| short_number(cut, regional)).collect(),
        }),
        decimal: chart_decimal(regional),
        width: None,
        height: None,
    });

    let mut sentences: Vec<String> = Vec::new();
    if result.curves.len() > 1 {
        sentences.push(t.v(results::dpExplainMany, &[("n", &result.curves.len().to_string())]));
    }
    for (i, curve) in result.curves.iter().enumerate() {
        if curve.id != "normal" && curve.mean.is_some() && curve.sd.is_some() {
            sentences
                .push(t.v(results::dpExplainMoments, &[("name", &names[i]), ("mean", &moment(curve.mean)), ("sd", &moment(curve.sd))]));
        }
    }
    if result.curves.iter().any(|curve| curve.mean.is_none() || curve.sd.is_none()) {
        sentences.push(t.t(results::dpExplainNoMoments));
    }
    if let (1, Some(first)) = (result.curves.len(), first) {
        sentences.push(t.t(if first.discrete { results::dpExplainBars } else { results::dpExplainCurve }));
    }
    let mut paragraphs = vec![sentences.join(" ")];

    if let Some(shade) = shade {
        let a = shade.cuts.first().map_or_else(|| "undefined".to_owned(), |&cut| short_number(cut, regional));
        let b = shade.cuts.get(1).map_or_else(|| a.clone(), |&cut| short_number(cut, regional));
        let target = if shade.by == "probability" {
            format_probability(shade.values.first().copied().unwrap_or(f64::NAN), regional)
        } else {
            String::new()
        };
        let text: Localized = match (shade.by == "x", area_of(&shade.area)) {
            (true, ShadedArea::Right) => results::dpShadeRight,
            (true, ShadedArea::Left) => results::dpShadeLeft,
            (true, ShadedArea::Both) => results::dpShadeBoth,
            (true, ShadedArea::Middle) => results::dpShadeMiddle,
            (false, ShadedArea::Right) => results::dpCutRight,
            (false, ShadedArea::Left) => results::dpCutLeft,
            (false, ShadedArea::Both) => results::dpCutBoth,
            (false, ShadedArea::Middle) => results::dpCutMiddle,
        };
        let mut words = vec![t.v(
            text,
            &[
                ("a", &a),
                ("b", &b),
                ("p", &format_probability(shade.probability, regional)),
                ("p1", &format_probability(shade.pieces.first().copied().unwrap_or(0.0), regional)),
                ("p2", &format_probability(shade.pieces.get(1).copied().unwrap_or(0.0), regional)),
                ("target", &target),
            ],
        )];
        if shade.by == "probability" && first.is_some_and(|first| first.discrete) {
            words.push(t.v(results::dpCutDiscrete, &[("target", &target)]));
        }
        paragraphs.push(words.join(" "));
    }

    let mut glossary: Vec<GlossaryEntry> = Vec::new();
    if !none_discrete {
        glossary.push(entry(t.t(results::dpProbability), t.t(results::dpGlossaryProbability)));
    }
    if !all_discrete {
        glossary.push(entry(t.t(results::dpDensity), t.t(results::dpGlossaryDensity)));
    }
    if shade.is_some() {
        glossary.push(entry(t.t(results::dpTail), t.t(results::dpGlossaryTail)));
    }

    let mut key = vec![t.t(if all_discrete {
        results::dpKeyBars
    } else if none_discrete {
        results::dpKeyCurve
    } else {
        results::dpKeyMixed
    })];
    if shade.is_some() {
        key.push(t.t(results::dpKeyShade));
    }
    // In plain words and The details.
    let s = serde_json::Value::String;
    let mut plain = vec![plain::p("plainDpWhat")];
    if result.curves.len() > 1 {
        plain.push(plain::m("plainDpMany", &[("count", s(result.curves.len().to_string()))]));
    }
    if let Some(shade) = shade {
        let chance = plain::chance(shade.probability);
        let mut said = vec![if shade.probability > 0.99995 && shade.probability < 1.0 {
            plain::m("plainDpShadeAll", &[("chance", chance)])
        } else {
            plain::m("plainDpShade", &[("p", s(format_probability(shade.probability, regional))), ("chance", chance)])
        }];
        if shade.by == "probability" {
            let cuts: Vec<serde_json::Value> = shade.cuts.iter().map(|&cut| s(short_number(cut, regional))).collect();
            said.push(plain::m("plainDpCut", &[("cuts", plain::list(cuts))]));
        }
        plain.push(plain::join(said));
    }
    plain.push(plain::p("plainDpNext"));
    let plain = render(&plain, 0.0, regional, lang);
    let details = render(&[plain::p("detailsDp")], 0.0, regional, lang);
    ResultView {
        plain,
        details,
        tables,
        graphs: vec![ViewGraph { title: t.t(results::dpPlotTitle), drawing, parts: Vec::new(), key: Some(key.join(" ")) }],
        explain: paragraphs,
        glossary,
    }
}
