//! Stat › Multivariate › Principal components and Item analysis (P9).

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;

use super::analyses::{initial_columns, numeric_columns, words};
use super::association_dialogs::{field_of, read};
use super::tools::{Form, Tool, check, column_list, empty, radio};

/// The most columns either takes.
const MOST: usize = 50;

/// Principal components: columns, the matrix, how many components and whether to list the scores.
pub(crate) fn principal_components(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let matrix = tool.start("matrix", "correlation");
    let components_text = tool.start("components", String::new());
    let components = read(tool, components_text, |k| k >= 1.0 && k <= MOST as f64 && k.fract() == 0.0, dl::pcaComponentsInvalid);
    let scores = tool.start("scores", false);
    let wrong_count = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty() && !(2..=MOST).contains(&chosen.len())));
    let can_submit = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        (2..=MOST).contains(&count) && components.with(|(value, problem)| problem.is_none() && value.is_none_or(|k| k <= count as f64))
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "matrix": matrix.get_untracked(),
                "components": components.get_untracked().0,
                "scores": scores.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let list_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if wrong_count.get() { dl::pcaTwoColumns } else { dl::pcaColumnsHint })().to_owned()));
            view! {
                {column_list(tool, words(tool, dl::pcaColumns), usable.clone(), chosen, list_hint, wrong_count)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::pcaMatrix)}</legend>
                    {radio(tool, "pca-matrix", "correlation", dl::pcaCorrelation, matrix)}
                    {radio(tool, "pca-matrix", "covariance", dl::pcaCovariance, matrix)}
                </fieldset>
                {field_of(tool, dl::pcaComponents, components_text, components, Some(dl::pcaComponentsHint), false)}
                {check(tool, dl::pcaScores, scores)}
            }
            .into_any()
        }),
    }
}

/// Item analysis: the items, and whether to standardize them first.
pub(crate) fn item(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let standardize = tool.start("standardize", false);
    let wrong_count = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty() && !(2..=MOST).contains(&chosen.len())));
    let can_submit = Signal::derive(move || chosen.with(|chosen| (2..=MOST).contains(&chosen.len())));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({ "columns": chosen.get_untracked(), "standardize": standardize.get_untracked() }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let list_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if wrong_count.get() { dl::itemTwoColumns } else { dl::itemColumnsHint })().to_owned()));
            view! {
                {column_list(tool, words(tool, dl::itemColumns), usable.clone(), chosen, list_hint, wrong_count)}
                {check(tool, dl::itemStandardize, standardize)}
            }
            .into_any()
        }),
    }
}
