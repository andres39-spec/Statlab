//! Stat › Control Charts › Rare event charts and Multivariate charts (P8c). The G chart takes a
//! column of opportunities between events and p if known; the T chart a column of times with its
//! distribution (Weibull or exponential) and its parameters if known; both take how many of the
//! first points set the lines, the limits' width and tests 1 and 2. The T², generalized variance and
//! MEWMA charts take 2 to 10 columns, a subgroup size, a baseline, and a mean vector and covariance
//! matrix if known, with each chart's own settings.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{initial_columns, number, numeric_columns, whole_number, words};
use super::gage_dialogs::{number_box, number_reader};
use super::tools::{Form, Tool, check, choice, column_list, empty, text_box};

fn positive(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value.is_finite())).then_some(dl::twdPositive)
}

fn chance(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value < 1.0)).then_some(dl::ccKnownRange)
}

fn width(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value <= 10.0)).then_some(dl::redWidthRange)
}

/// A whole number field that may be left blank: the number, or None and whether what is typed is wrong.
fn optional_whole(text: RwSignal<String>, min: f64) -> Memo<(Option<f64>, bool)> {
    Memo::new(move |_| {
        text.with(|text| {
            if statlab_data::js::trim(text).is_empty() {
                (None, false)
            } else {
                match whole_number(text, min) {
                    Some(value) => (Some(value), false),
                    None => (None, true),
                }
            }
        })
    })
}

fn whole_box(
    tool: Tool,
    label: Localized,
    text: RwSignal<String>,
    read: Memo<(Option<f64>, bool)>,
    hint: Localized,
    bad_hint: Localized,
) -> AnyView {
    let bad = Signal::derive(move || read.get().1);
    let shown = move || Some(tool.t(if read.get().1 { bad_hint } else { hint })().to_owned());
    text_box(tool, words(tool, label), text, shown, bad, String::new, Some("numeric")).into_any()
}

/// The G chart or the T chart.
fn rare(tool: Tool, chart: &'static str) -> Form {
    let g = chart == "g";
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let baseline_text = tool.start("baseline", String::new());
    let distribution = tool.start("distribution", "weibull");
    let p_text = tool.start("p", String::new());
    let scale_text = tool.start("scale", String::new());
    let shape_text = tool.start("shape", String::new());
    let k_text = tool.start("k", "3".to_owned());
    let test1 = tool.start_from(true, |saved| Some(saved.get("tests")?.as_array()?.iter().any(|test| test == 1)));
    let test2 = tool.start_from(true, |saved| Some(saved.get("tests")?.as_array()?.iter().any(|test| test == 2)));
    let run_text = tool.start("run", "9".to_owned());
    let baseline = optional_whole(baseline_text, 2.0);
    let given_p = number_reader(tool, p_text, chance);
    let scale = number_reader(tool, scale_text, positive);
    let shape = number_reader(tool, shape_text, positive);
    let k = number_reader(tool, k_text, width);
    let run = Memo::new(move |_| run_text.with(|text| whole_number(text, 2.0).filter(|v| *v <= 100.0)));
    let can_submit = Signal::derive(move || {
        let weibull_ok = distribution.get() != "weibull" || scale.with(|r| r.0.is_some()) == shape.with(|r| r.0.is_some());
        chosen.with(Vec::len) == 1
            && !baseline.get().1
            && given_p.with(|r| r.1.is_none())
            && scale.with(|r| r.1.is_none())
            && shape.with(|r| r.1.is_none())
            && k.with(|r| r.0.is_some())
            && (!test2.get() || run.get().is_some())
            && weibull_ok
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let mut tests = Vec::new();
            if test1.get_untracked() {
                tests.push(1);
            }
            if test2.get_untracked() {
                tests.push(2);
            }
            let weibull = distribution.get_untracked() == "weibull";
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "baseline": baseline.get_untracked().0,
                "distribution": distribution.get_untracked(),
                "p": if g { given_p.get_untracked().0 } else { None },
                "scale": if g { None } else { scale.get_untracked().0 },
                "shape": if !g && weibull { shape.get_untracked().0 } else { None },
                "k": k.get_untracked().0.unwrap_or(3.0),
                "tests": tests,
                "run": run.get_untracked().unwrap_or(9.0),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let known = move || {
                if g {
                    number_box(tool, dl::redChance, p_text, Signal::derive(move || given_p.with(|r| r.1.clone())), Some(dl::redKnownHint))
                } else {
                    let options = || vec![("weibull", dl::redWeibull), ("exponential", dl::redExponential)];
                    let pair_hint = move || {
                        (distribution.get() == "weibull" && scale.with(|r| r.0.is_some()) != shape.with(|r| r.0.is_some()))
                            .then(|| tool.t(dl::redBothShapeScale)().to_owned())
                    };
                    let shape_field = move || {
                        (distribution.get() == "weibull").then(|| {
                            number_box(
                                tool,
                                dl::redShape,
                                shape_text,
                                Signal::derive(move || shape.with(|r| r.1.clone())),
                                Some(dl::redKnownHint),
                            )
                        })
                    };
                    let scale_label = move || if distribution.get() == "weibull" { dl::redScale } else { dl::redMeanTime };
                    view! {
                        {choice(tool, dl::redDistribution, options, distribution.into(), move |chosen| distribution.set(chosen), pair_hint)}
                        {move || number_box(tool, scale_label(), scale_text, Signal::derive(move || scale.with(|r| r.1.clone())), Some(dl::redKnownHint))}
                        {shape_field}
                    }
                    .into_any()
                }
            };
            let run_bad = Signal::derive(move || test2.get() && run.get().is_none());
            let run_hint = move || Some(tool.t(if run_bad.get() { dl::redRunInvalid } else { dl::redRunHint })().to_owned());
            view! {
                {column_list(tool, words(tool, if g { dl::redGapsColumn } else { dl::redTimesColumn }), numeric.clone(), chosen, None, Signal::stored(false))}
                {whole_box(tool, dl::redBaseline, baseline_text, baseline, dl::redBaselineHint, dl::redBaselineInvalid)}
                {known}
                {number_box(tool, dl::redWidth, k_text, Signal::derive(move || k.with(|r| r.1.clone())), Some(dl::redWidthHint))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccTestsLegend)}</legend>
                    {check(tool, dl::redTest1, test1)}
                    {check(tool, dl::redTest2, test2)}
                    {text_box(tool, words(tool, dl::redRun), run_text, run_hint, run_bad, || "field--nested".to_owned(), Some("numeric"))}
                </fieldset>
            }
            .into_any()
        }),
    }
}

pub(crate) fn g_chart(tool: Tool) -> Form {
    rare(tool, "g")
}

pub(crate) fn t_chart(tool: Tool) -> Form {
    rare(tool, "t")
}

/// Numbers separated by semicolons; None if a part is not a number.
fn number_list(tool: Tool, text: &str) -> Option<Vec<f64>> {
    text.split(';').map(str::trim).filter(|part| !part.is_empty()).map(|part| number(tool, part)).collect()
}

/// The T², generalized variance or MEWMA chart.
fn multivariate(tool: Tool, chart: &'static str) -> Form {
    let gv = chart == "generalized-variance";
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    // The columns selected when two or more are, else every numeric column when there are 2 to 10.
    let selected = initial_columns(&numeric, tool);
    let initial = if selected.len() >= 2 {
        selected.into_iter().take(10).collect()
    } else if (2..=10).contains(&numeric.len()) {
        numeric.clone()
    } else {
        Vec::new()
    };
    let chosen = tool.start("columns", initial);
    let size_text = tool.start("size", if gv { "5".to_owned() } else { "1".to_owned() });
    let baseline_text = tool.start("baseline", String::new());
    let mean_text = tool.start("mean", String::new());
    let cov_text = tool.start("covariance", String::new());
    let from_text = tool.start("estimatedFrom", String::new());
    let det_text = tool.start("determinant", String::new());
    let alpha_text = tool.start("alpha", "0.00135".to_owned());
    let k_text = tool.start("k", "3".to_owned());
    let lambda_text = tool.start("lambda", "0.1".to_owned());
    let h_text = tool.start("h", String::new());
    let arl_text = tool.start("arl", "200".to_owned());
    let min_size = if gv { 3.0 } else { 1.0 };
    let size = Memo::new(move |_| size_text.with(|text| whole_number(text, min_size)));
    let baseline = optional_whole(baseline_text, 1.0);
    let from = optional_whole(from_text, 2.0);
    let det = number_reader(tool, det_text, positive);
    let alpha = number_reader(tool, alpha_text, |a| (!(a > 0.0 && a < 0.5)).then_some(dl::mvdAlphaRange));
    let k = number_reader(tool, k_text, width);
    let lambda = number_reader(tool, lambda_text, |l| (!(l > 0.0 && l <= 1.0)).then_some(dl::mvdLambdaRange));
    let h = number_reader(tool, h_text, positive);
    let arl = number_reader(tool, arl_text, |a| (!(2.0..=1e5).contains(&a)).then_some(dl::mvdArlRange));
    // The given mean and covariance: both or neither, p and p² numbers.
    let given = Memo::new(move |_| {
        let p = chosen.with(Vec::len);
        let mean = mean_text.with(|t| (!statlab_data::js::trim(t).is_empty()).then(|| number_list(tool, t)));
        let cov = cov_text.with(|t| (!statlab_data::js::trim(t).is_empty()).then(|| number_list(tool, t)));
        match (mean, cov) {
            (None, None) => Ok(None),
            (Some(Some(mean)), Some(Some(cov))) if mean.len() == p && cov.len() == p * p => Ok(Some((mean, cov))),
            _ => Err(()),
        }
    });
    let can_submit = Signal::derive(move || {
        let p = chosen.with(Vec::len);
        let size_ok = size.get().is_some_and(|n| !gv || n >= p as f64 + 1.0);
        let own = match chart {
            "t-squared" => alpha.with(|r| r.0.is_some()) && !from.get().1,
            "generalized-variance" => k.with(|r| r.0.is_some()) && det.with(|r| r.1.is_none()),
            _ => lambda.with(|r| r.0.is_some()) && h.with(|r| r.1.is_none()) && (h.with(|r| r.0.is_some()) || arl.with(|r| r.0.is_some())),
        };
        (2..=10).contains(&p) && size_ok && !baseline.get().1 && given.get().is_ok() && own
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let (mean, cov) = match given.get_untracked() {
                Ok(Some((mean, cov))) => (Some(mean), Some(cov)),
                _ => (None, None),
            };
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "size": size.get_untracked().unwrap_or(min_size),
                "baseline": baseline.get_untracked().0,
                "mean": mean,
                "covariance": cov,
                "estimatedFrom": if chart == "t-squared" { from.get_untracked().0 } else { None },
                "determinant": if gv { det.get_untracked().0 } else { None },
                "alpha": alpha.get_untracked().0.unwrap_or(0.00135),
                "k": k.get_untracked().0.unwrap_or(3.0),
                "lambda": lambda.get_untracked().0.unwrap_or(0.1),
                "h": h.get_untracked().0,
                "arl": arl.get_untracked().0.unwrap_or(200.0),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.len() < 2 {
                return empty(tool, dl::mvdNeedTwo);
            }
            let size_bad = Signal::derive(move || size.get().is_none_or(|n| gv && n < chosen.with(Vec::len) as f64 + 1.0));
            let size_hint = move || Some(tool.t(if gv { dl::mvdSizeHintGv } else { dl::mvdSizeHint })().to_owned());
            let given_bad = Signal::derive(move || given.get().is_err());
            let given_hint = move || Some(tool.t(if given.get().is_err() { dl::mvdGivenInvalid } else { dl::mvdGivenHint })().to_owned());
            let own = match chart {
                "t-squared" => view! {
                    {whole_box(tool, dl::mvdEstimatedFrom, from_text, from, dl::mvdEstimatedFromHint, dl::redBaselineInvalid)}
                    {number_box(tool, dl::mvdAlpha, alpha_text, Signal::derive(move || alpha.with(|r| r.1.clone())), Some(dl::mvdAlphaHint))}
                }
                .into_any(),
                "generalized-variance" => view! {
                    {number_box(tool, dl::mvdDeterminant, det_text, Signal::derive(move || det.with(|r| r.1.clone())), Some(dl::mvdDeterminantHint))}
                    {number_box(tool, dl::redWidth, k_text, Signal::derive(move || k.with(|r| r.1.clone())), Some(dl::mvdWidthHint))}
                }
                .into_any(),
                _ => view! {
                    {number_box(tool, dl::mvdLambda, lambda_text, Signal::derive(move || lambda.with(|r| r.1.clone())), Some(dl::mvdLambdaHint))}
                    {number_box(tool, dl::mvdH, h_text, Signal::derive(move || h.with(|r| r.1.clone())), Some(dl::mvdHHint))}
                    {number_box(tool, dl::mvdArl, arl_text, Signal::derive(move || arl.with(|r| r.1.clone())), Some(dl::mvdArlHint))}
                }
                .into_any(),
            };
            view! {
                {column_list(tool, words(tool, dl::mvdVariables), numeric.clone(), chosen, None, Signal::stored(false))}
                {text_box(tool, words(tool, dl::ccSubgroupSize), size_text, size_hint, size_bad, String::new, Some("numeric"))}
                {whole_box(tool, dl::mvdBaseline, baseline_text, baseline, dl::mvdBaselineHint, dl::redBaselineInvalid)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccKnown)}</legend>
                    {text_box(tool, words(tool, dl::mvdMeans), mean_text, given_hint, given_bad, String::new, Some("decimal"))}
                    {text_box(tool, words(tool, dl::mvdCovariance), cov_text, || Some(String::new()), given_bad, String::new, Some("decimal"))}
                </fieldset>
                {own}
            }
            .into_any()
        }),
    }
}

pub(crate) fn t_squared(tool: Tool) -> Form {
    multivariate(tool, "t-squared")
}

pub(crate) fn generalized_variance(tool: Tool) -> Form {
    multivariate(tool, "generalized-variance")
}

pub(crate) fn mewma(tool: Tool) -> Form {
    multivariate(tool, "mewma")
}
