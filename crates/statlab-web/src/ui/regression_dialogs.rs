//! Stat › Regression › Fitted line plot: a response, a predictor, a linear, quadratic or cubic
//! model, the confidence level, values of X to predict at, and which bands and plots to draw.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;

use super::analyses::{hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{field_of, level_of};
use super::power_dialogs::{field, read_list};
use super::tools::{Form, Tool, check, column_choice, empty, radios};

pub(crate) fn fitted_line(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the second the predictor, as a scatterplot's Y
    // and X; with one chosen, the predictor is the next numeric column.
    let response = RwSignal::new(initial.first().map_or(-1, |&index| index as i64));
    let predictor = RwSignal::new(
        initial.get(1).or_else(|| usable.iter().find(|&&index| Some(&index) != initial.first())).map_or(-1, |&index| index as i64),
    );
    let model = RwSignal::new("linear");
    let (level_text, level) = level_of(tool);
    let predict_text = RwSignal::new(String::new());
    let predict = read_list(tool, predict_text, f64::is_finite, dl::pwListInvalid);
    let (show_ci, show_pi, residuals) = (RwSignal::new(true), RwSignal::new(true), RwSignal::new(true));
    let same = Signal::derive(move || response.get() >= 0 && response.get() == predictor.get());
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && predictor.get() >= 0
            && !same.get()
            && level.with(|(value, _)| value.is_some())
            && predict.with(|(_, error)| error.is_none())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "predictor": predictor.get_untracked(),
                "model": model.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "predict": predict.get_untracked().0.unwrap_or_default(),
                "showCi": show_ci.get_untracked(),
                "showPi": show_pi.get_untracked(),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let predictor_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::flSameColumns } else { dl::flPredictorHint })().to_owned()));
            let predict_problem = Signal::derive(move || predict.with(|(_, error)| error.clone()));
            view! {
                {column_choice(tool, words(tool, dl::flResponse), columns, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::flResponseHint))}
                {column_choice(tool, words(tool, dl::flPredictor), columns, predictor.into(), move |chosen| predictor.set(chosen), false, predictor_hint)}
                {radios(tool, "fitted-line-model", dl::flModel, &[("linear", dl::flLinear), ("quadratic", dl::flQuadratic), ("cubic", dl::flCubic)], model)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {field(tool, dl::flPredict, predict_text, predict_problem, Some(dl::flPredictHint))}
                {check(tool, dl::flShowCi, show_ci)}
                {check(tool, dl::flShowPi, show_pi)}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}
