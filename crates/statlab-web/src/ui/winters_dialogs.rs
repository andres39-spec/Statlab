//! Stat › Time Series › Winters' method (P9): a column in time order, its seasonal length, the
//! multiplicative or additive model, the level, trend and seasonal weights (or the weights that make
//! the one-step errors smallest), and forecasts from an origin with their confidence level.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;

use super::analyses::{initial_columns, numeric_columns, whole_number, words};
use super::power_dialogs::{field, read_one};
use super::tools::{Form, Tool, column_choice, empty, radios, text_box};

type One = Memo<(Option<f64>, Option<String>)>;

fn problem(memo: One) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

fn weight_ok(value: f64) -> bool {
    (0.0..=1.0).contains(&value)
}

fn level_ok(value: f64) -> bool {
    (50.0..=99.99).contains(&value)
}

/// Winters' method.
pub(crate) fn winters(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = tool.start("column", initial_columns(&numeric, tool).first().map_or(-1, |&c| c as i64));
    let length_text = tool.start("length", "12".to_owned());
    let model = tool.start("model", "multiplicative");
    let level_text = tool.start("level", "0.2".to_owned());
    let trend_text = tool.start("trend", "0.2".to_owned());
    let seasonal_text = tool.start("seasonal", "0.2".to_owned());
    let optimize = tool.start("optimize", false);
    let forecasts_text = tool.start("forecasts", "0".to_owned());
    let origin_text = tool.start("origin", String::new());
    let confidence_text = tool.start_level("confidence");
    let level = read_one(tool, level_text, weight_ok, dl::windWeightInvalid);
    let trend = read_one(tool, trend_text, weight_ok, dl::windWeightInvalid);
    let seasonal = read_one(tool, seasonal_text, weight_ok, dl::windWeightInvalid);
    let confidence = read_one(tool, confidence_text, level_ok, dl::windLevelInvalid);
    let length = Memo::new(move |_| length_text.with(|text| whole_number(text, 2.0).filter(|&n| n <= 50_000.0)));
    let forecasts = Memo::new(move |_| forecasts_text.with(|text| whole_number(text, 0.0).filter(|&n| n <= 10_000.0)));
    // The origin: none when empty, else a whole number of 1 or more.
    let origin = Memo::new(move |_| -> Result<Option<f64>, ()> {
        origin_text.with(|text| {
            if trim(text).is_empty() { Ok(None) } else { whole_number(text, 1.0).filter(|&n| n <= 100_000.0).map(Some).ok_or(()) }
        })
    });
    let can_submit = Signal::derive(move || {
        let weights = optimize.get() || [level, trend, seasonal].iter().all(|w| w.with(|(value, _)| value.is_some()));
        column.get() >= 0
            && length.get().is_some()
            && weights
            && forecasts.get().is_some()
            && origin.get().is_ok()
            && confidence.with(|(value, _)| value.is_some())
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let weight = |w: One| w.get_untracked().0.unwrap_or(0.2);
            tool.run(json!({
                "column": column.get_untracked(),
                "length": length.get_untracked().unwrap_or(12.0),
                "model": model.get_untracked(),
                "level": weight(level),
                "trend": weight(trend),
                "seasonal": weight(seasonal),
                "optimize": optimize.get_untracked(),
                "forecasts": forecasts.get_untracked().unwrap_or(0.0),
                "origin": origin.get_untracked().ok().flatten().map_or(Value::Null, |n| json!(n)),
                "confidence": confidence.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let hint: super::tools::Hint = Some(Box::new(move || tool.t(dl::windColumnHint)().to_owned()));
            let count_box = move |label, text: RwSignal<String>, read: Memo<Option<f64>>, note, invalid| {
                let bad = Signal::derive(move || read.get().is_none());
                let hint = move || Some(tool.t(if read.get().is_none() { invalid } else { note })().to_owned());
                text_box(tool, words(tool, label), text, hint, bad, String::new, Some("numeric"))
            };
            let origin_bad = Signal::derive(move || origin.get().is_err());
            let origin_hint =
                move || Some(tool.t(if origin.get().is_err() { dl::windOriginInvalid } else { dl::windOriginHint })().to_owned());
            let weights = move || {
                (!optimize.get()).then(|| {
                    view! {
                        {field(tool, dl::windLevel, level_text, problem(level), Some(dl::windWeightHint))}
                        {field(tool, dl::windTrend, trend_text, problem(trend), None)}
                        {field(tool, dl::windSeasonal, seasonal_text, problem(seasonal), None)}
                    }
                })
            };
            view! {
                {column_choice(tool, words(tool, dl::windColumn), columns, column.into(), move |chosen| column.set(chosen), false, hint)}
                {count_box(dl::windLength, length_text, length, dl::windLengthHint, dl::windLengthInvalid)}
                {radios(tool, "win-model", dl::windModel, &[("multiplicative", dl::windMultiplicative), ("additive", dl::windAdditive)], model)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::windWeights)}</legend>
                    <label>
                        <input type="checkbox" prop:checked=move || optimize.get() on:change=move |event| optimize.set(event_target_checked(&event)) />
                        {tool.t(dl::windOptimize)}
                    </label>
                    <p class="field__hint">{tool.t(dl::windOptimizeHint)}</p>
                    {weights}
                </fieldset>
                {count_box(dl::windForecasts, forecasts_text, forecasts, dl::windForecastsHint, dl::windForecastsInvalid)}
                {text_box(tool, words(tool, dl::windOrigin), origin_text, origin_hint, origin_bad, String::new, Some("numeric"))}
                {field(tool, dl::meansLevelField, confidence_text, problem(confidence), None)}
            }
            .into_any()
        }),
    }
}
