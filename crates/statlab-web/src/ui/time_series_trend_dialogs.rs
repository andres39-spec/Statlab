//! Stat › Time Series › Trend analysis and Decomposition (P9): a column of a series in time order,
//! with a trend model, or a season's length, a multiplicative or additive model and the components;
//! the forecasts and their origin.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{hint, initial_columns, numeric_columns, words};
use super::gage_dialogs::{number_box, number_reader};
use super::tools::{Form, Tool, column_choice, empty, radios};

fn forecasts_check(value: f64) -> Option<Localized> {
    (!((0.0..=1000.0).contains(&value) && value.fract() == 0.0)).then_some(dl::tsdForecastsBad)
}

fn origin_check(value: f64) -> Option<Localized> {
    (!((1.0..=100_000.0).contains(&value) && value.fract() == 0.0)).then_some(dl::tsdOriginBad)
}

fn length_check(value: f64) -> Option<Localized> {
    (!((2.0..=1000.0).contains(&value) && value.fract() == 0.0)).then_some(dl::dcdLengthBad)
}

fn first_check(value: f64) -> Option<Localized> {
    (!((1.0..=1000.0).contains(&value) && value.fract() == 0.0)).then_some(dl::dcdFirstBad)
}

/// The column, read from the dialog's selection when it opened.
fn series_column(tool: Tool) -> (Vec<usize>, RwSignal<i64>) {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = tool.start("column", initial_columns(&numeric, tool).first().map_or(-1, |&c| c as i64));
    (numeric, column)
}

/// Trend analysis: the series, the model, the forecasts and their origin.
pub(crate) fn trend(tool: Tool) -> Form {
    let (numeric, column) = series_column(tool);
    let model = tool.start("model", "linear");
    let forecasts_text = tool.start("forecasts", "0".to_owned());
    let origin_text = tool.start("origin", String::new());
    let forecasts = number_reader(tool, forecasts_text, forecasts_check);
    let origin = number_reader(tool, origin_text, origin_check);
    let can_submit = Signal::derive(move || {
        column.get() >= 0 && forecasts.with(|(_, error)| error.is_none()) && origin.with(|(_, error)| error.is_none())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "column": column.get_untracked(),
                "model": model.get_untracked(),
                "forecasts": forecasts.get_untracked().0.unwrap_or(0.0),
                "origin": origin.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let options = [
                ("linear", dl::tsdLinear),
                ("quadratic", dl::tsdQuadratic),
                ("exponential", dl::tsdExponential),
                ("scurve", dl::tsdScurve),
            ];
            view! {
                {column_choice(tool, words(tool, dl::tsdColumn), columns, column.into(), move |chosen| column.set(chosen), false, hint(tool, dl::tsdColumnHint))}
                {radios(tool, "trend-model", dl::tsdModel, &options, model)}
                <p class="field__hint">{move || tool.t(model_hint(model.get()))()}</p>
                {number_box(tool, dl::tsdForecasts, forecasts_text, Signal::derive(move || forecasts.with(|(_, error)| error.clone())), None)}
                {number_box(tool, dl::tsdOrigin, origin_text, Signal::derive(move || origin.with(|(_, error)| error.clone())), Some(dl::tsdOriginHint))}
            }
            .into_any()
        }),
    }
}

fn model_hint(model: &str) -> Localized {
    match model {
        "quadratic" => dl::tsdQuadraticHint,
        "exponential" => dl::tsdExponentialHint,
        "scurve" => dl::tsdScurveHint,
        _ => dl::tsdLinearHint,
    }
}

/// Decomposition: the series, the season's length, the model, the components, the first value's
/// place in the season, the forecasts and their origin.
pub(crate) fn decomposition(tool: Tool) -> Form {
    let (numeric, column) = series_column(tool);
    let model = tool.start("model", "multiplicative");
    let components = tool.start("components", "trend");
    let length_text = tool.start("length", "12".to_owned());
    let first_text = tool.start("first", "1".to_owned());
    let forecasts_text = tool.start("forecasts", "0".to_owned());
    let origin_text = tool.start("origin", String::new());
    let length = number_reader(tool, length_text, length_check);
    let first = number_reader(tool, first_text, first_check);
    let forecasts = number_reader(tool, forecasts_text, forecasts_check);
    let origin = number_reader(tool, origin_text, origin_check);
    let length_error = Signal::derive(move || {
        length.with(|(value, error)| error.clone().or_else(|| value.is_none().then(|| tool.t(dl::dcdLengthBad)().to_owned())))
    });
    let first_error = Signal::derive(move || {
        first.with(|(value, error)| {
            error.clone().or_else(|| match (value, length.get().0) {
                (Some(first), Some(length)) if *first > length => Some(tool.t(dl::dcdFirstBeyond)().to_owned()),
                _ => None,
            })
        })
    });
    let can_submit = Signal::derive(move || {
        column.get() >= 0
            && length_error.with(Option::is_none)
            && first_error.with(Option::is_none)
            && forecasts.with(|(_, error)| error.is_none())
            && origin.with(|(_, error)| error.is_none())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "column": column.get_untracked(),
                "length": length.get_untracked().0.unwrap_or(12.0),
                "model": model.get_untracked(),
                "components": components.get_untracked(),
                "first": first.get_untracked().0.unwrap_or(1.0),
                "forecasts": forecasts.get_untracked().0.unwrap_or(0.0),
                "origin": origin.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let models = [("multiplicative", dl::dcdMultiplicative), ("additive", dl::dcdAdditive)];
            let parts = [("trend", dl::dcdTrendSeasonal), ("seasonal", dl::dcdSeasonalOnly)];
            view! {
                {column_choice(tool, words(tool, dl::tsdColumn), columns, column.into(), move |chosen| column.set(chosen), false, hint(tool, dl::dcdColumnHint))}
                {number_box(tool, dl::dcdLength, length_text, length_error, Some(dl::dcdLengthHint))}
                {radios(tool, "decomposition-model", dl::dcdModel, &models, model)}
                {radios(tool, "decomposition-components", dl::dcdComponents, &parts, components)}
                {number_box(tool, dl::dcdFirst, first_text, first_error, Some(dl::dcdFirstHint))}
                {number_box(tool, dl::tsdForecasts, forecasts_text, Signal::derive(move || forecasts.with(|(_, error)| error.clone())), None)}
                {number_box(tool, dl::tsdOrigin, origin_text, Signal::derive(move || origin.with(|(_, error)| error.clone())), Some(dl::tsdOriginHint))}
            }
            .into_any()
        }),
    }
}
