//! Stat › Time Series › Moving average, Single exponential smoothing and Double exponential
//! smoothing (P9): a column in time order, the moving average's length or the smoothing weights
//! (chosen or given), and how many forecasts from which period.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{initial_columns, numeric_columns, words};
use super::gage_dialogs::{number_box, number_reader, required};
use super::remember::either;
use super::tools::{Form, Tool, check, column_choice, empty, radios};

fn length_ok(value: f64) -> Option<Localized> {
    (!(value >= 1.0 && value.fract() == 0.0 && value <= 100_000.0)).then_some(dl::smdWhole)
}

fn forecasts_ok(value: f64) -> Option<Localized> {
    (!(value >= 0.0 && value.fract() == 0.0 && value <= 1000.0)).then_some(dl::smdForecastsRange)
}

fn origin_ok(value: f64) -> Option<Localized> {
    (!(value >= 1.0 && value.fract() == 0.0 && value <= 100_000.0)).then_some(dl::smdWhole)
}

fn weight_ok(value: f64) -> Option<Localized> {
    (!(0.0..=1.0).contains(&value)).then_some(dl::smdWeightRange)
}

/// Moving average.
pub(crate) fn moving_average(tool: Tool) -> Form {
    smoothing(tool, "moving-average")
}

/// Single exponential smoothing.
pub(crate) fn single_exponential(tool: Tool) -> Form {
    smoothing(tool, "single")
}

/// Double exponential smoothing.
pub(crate) fn double_exponential(tool: Tool) -> Form {
    smoothing(tool, "double")
}

fn smoothing(tool: Tool, method: &'static str) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = tool.start("column", initial_columns(&numeric, tool).first().map_or(-1, |&c| c as i64));
    let moving = method == "moving-average";
    let length_text = tool.start("length", "3".to_owned());
    let length = number_reader(tool, length_text, length_ok);
    let length_error = required(tool, length, length_text);
    let centered = tool.start("centered", false);
    let weights = tool.start_from("optimal", |saved| either(saved.get("optimal")?.as_bool()?, "optimal", "given"));
    let alpha_text = tool.start("alpha", "0.2".to_owned());
    let gamma_text = tool.start("gamma", "0.2".to_owned());
    let alpha = number_reader(tool, alpha_text, weight_ok);
    let gamma = number_reader(tool, gamma_text, weight_ok);
    let alpha_error = required(tool, alpha, alpha_text);
    let gamma_error = required(tool, gamma, gamma_text);
    let forecasts_text = tool.start("forecasts", String::new());
    let forecasts = number_reader(tool, forecasts_text, forecasts_ok);
    let origin_text = tool.start("origin", String::new());
    let origin = number_reader(tool, origin_text, origin_ok);
    let given = move || weights.get() == "given";
    let can_submit = Signal::derive(move || {
        column.get() >= 0
            && (!moving || length_error.with(Option::is_none))
            && (moving || !given() || alpha_error.with(Option::is_none))
            && (method != "double" || !given() || gamma_error.with(Option::is_none))
            && forecasts.with(|(_, error)| error.is_none())
            && origin.with(|(_, error)| error.is_none())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let mut settings = json!({
                "column": column.get_untracked(),
                "forecasts": forecasts.get_untracked().0.unwrap_or(0.0),
                "origin": origin.get_untracked().0,
            });
            if moving {
                settings["length"] = json!(length.get_untracked().0.unwrap_or(3.0));
                settings["centered"] = json!(centered.get_untracked());
            } else {
                settings["optimal"] = json!(weights.get_untracked() == "optimal");
                settings["alpha"] = json!(alpha.get_untracked().0.unwrap_or(0.2));
                if method == "double" {
                    settings["gamma"] = json!(gamma.get_untracked().0.unwrap_or(0.2));
                }
            }
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let hint: super::tools::Hint = Some(Box::new(move || tool.t(dl::smdSeriesHint)().to_owned()));
            let settings = move || {
                if moving {
                    view! {
                        {number_box(tool, dl::smdLength, length_text, length_error, Some(dl::smdLengthHint))}
                        {check(tool, dl::smdCentered, centered)}
                    }
                    .into_any()
                } else {
                    let boxes = move || {
                        given().then(|| {
                            view! {
                                {number_box(tool, dl::smdAlpha, alpha_text, alpha_error, None)}
                                {(method == "double").then(|| number_box(tool, dl::smdGamma, gamma_text, gamma_error, None))}
                            }
                        })
                    };
                    view! {
                        {radios(tool, "smoothing-weights", dl::smdWeights, &[("optimal", dl::smdOptimal), ("given", dl::smdGiven)], weights)}
                        {boxes}
                    }
                    .into_any()
                }
            };
            view! {
                {column_choice(tool, words(tool, dl::smdSeries), columns, column.into(), move |chosen| column.set(chosen), false, hint)}
                {settings}
                {number_box(tool, dl::smdForecasts, forecasts_text, Signal::derive(move || forecasts.with(|(_, error)| error.clone())), Some(dl::smdForecastsHint))}
                {number_box(tool, dl::smdOrigin, origin_text, Signal::derive(move || origin.with(|(_, error)| error.clone())), Some(dl::smdOriginHint))}
            }
            .into_any()
        }),
    }
}
