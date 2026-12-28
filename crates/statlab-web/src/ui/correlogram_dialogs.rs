//! Stat › Time Series › Autocorrelation, Partial autocorrelation and Cross correlation (P9): a
//! column in time order (two for cross correlation), the number of lags (blank for the default)
//! and the lag of differences to take first (0 for none).

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{initial_columns, numeric_columns, words};
use super::gage_dialogs::{number_box, number_reader};
use super::tools::{Form, Tool, column_choice, empty};

fn whole_one(value: f64) -> Option<Localized> {
    (!(value >= 1.0 && value.fract() == 0.0 && value <= 1000.0)).then_some(dl::cgdWholeOne)
}

fn whole_zero(value: f64) -> Option<Localized> {
    (!(value >= 0.0 && value.fract() == 0.0 && value <= 100_000.0)).then_some(dl::cgdWholeZero)
}

/// The lags and differences fields, shared by the three dialogs.
#[derive(Clone, Copy)]
struct Lags {
    lags_text: RwSignal<String>,
    lags: Memo<(Option<f64>, Option<String>)>,
    difference_text: RwSignal<String>,
    difference: Memo<(Option<f64>, Option<String>)>,
}

impl Lags {
    fn new(tool: Tool) -> Lags {
        let lags_text = tool.start("lags", String::new());
        let difference_text = tool.start("difference", "0".to_owned());
        Lags {
            lags_text,
            lags: number_reader(tool, lags_text, whole_one),
            difference_text,
            difference: number_reader(tool, difference_text, whole_zero),
        }
    }

    fn ok(&self) -> bool {
        self.lags.with(|(_, error)| error.is_none()) && self.difference.with(|(_, error)| error.is_none())
    }

    fn settings(&self) -> (Option<f64>, f64) {
        (self.lags.get_untracked().0, self.difference.get_untracked().0.unwrap_or(0.0))
    }

    fn view(&self, tool: Tool, lags_hint: Localized) -> AnyView {
        let (lags, difference) = (self.lags, self.difference);
        view! {
            {number_box(tool, dl::cgdLags, self.lags_text, Signal::derive(move || lags.with(|(_, error)| error.clone())), Some(lags_hint))}
            {number_box(
                tool,
                dl::cgdDifference,
                self.difference_text,
                Signal::derive(move || difference.with(|(_, error)| error.clone())),
                Some(dl::cgdDifferenceHint),
            )}
        }
        .into_any()
    }
}

fn single(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = tool.start("column", initial_columns(&numeric, tool).first().map_or(-1, |&c| c as i64));
    let lags = Lags::new(tool);
    let can_submit = Signal::derive(move || column.get() >= 0 && lags.ok());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let (lags, difference) = lags.settings();
            tool.run(json!({ "column": column.get_untracked(), "lags": lags, "difference": difference }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let hint: super::tools::Hint = Some(Box::new(move || tool.t(dl::cgdColumnHint)().to_owned()));
            view! {
                {column_choice(tool, words(tool, dl::cgdColumn), columns, column.into(), move |chosen| column.set(chosen), false, hint)}
                {lags.view(tool, dl::cgdLagsHint)}
            }
            .into_any()
        }),
    }
}

/// Autocorrelation: the correlation of a series with itself at each lag, Bartlett's limits and
/// Ljung and Box's test.
pub(crate) fn autocorrelation(tool: Tool) -> Form {
    single(tool)
}

/// Partial autocorrelation: the direct correlation at each lag, by the Durbin-Levinson recursion.
pub(crate) fn partial_autocorrelation(tool: Tool) -> Form {
    single(tool)
}

/// Cross correlation: two series of one length, the correlation at each shift either way.
pub(crate) fn cross_correlation(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&numeric, tool);
    let first = tool.start("x", initial.first().map_or(-1, |&c| c as i64));
    let second = tool.start("y", initial.get(1).map_or_else(|| numeric.get(1).map_or(-1, |&c| c as i64), |&c| c as i64));
    let lags = Lags::new(tool);
    let same = Memo::new(move |_| first.get() >= 0 && first.get() == second.get());
    let can_submit = Signal::derive(move || first.get() >= 0 && second.get() >= 0 && !same.get() && lags.ok());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let (lags, difference) = lags.settings();
            tool.run(json!({ "x": first.get_untracked(), "y": second.get_untracked(), "lags": lags, "difference": difference }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.len() < 2 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let first_hint: super::tools::Hint = Some(Box::new(move || tool.t(dl::cgdXHint)().to_owned()));
            let second_hint: super::tools::Hint =
                Some(Box::new(move || if same.get() { tool.t(dl::cgdSame)().to_owned() } else { String::new() }));
            view! {
                {column_choice(tool, words(tool, dl::cgdX), columns, first.into(), move |chosen| first.set(chosen), false, first_hint)}
                {column_choice(tool, words(tool, dl::cgdY), columns, second.into(), move |chosen| second.set(chosen), false, second_hint)}
                {lags.view(tool, dl::cgdCrossLagsHint)}
            }
            .into_any()
        }),
    }
}
