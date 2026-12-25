//! Stat › Nonparametrics: the 1-sample sign test and Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood's
//! median test, the Friedman test and the runs test.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;

use super::analyses::{hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{field_of, read};
use super::tools::{Form, Tool, choice, column_choice, column_list, empty};

/// The confidence level of the sign, Wilcoxon and Mann-Whitney intervals: from 50 to 99.99, as the
/// engine takes it (M4 review: a level below 50 passed the dialog and failed in the engine).
fn interval_level(tool: Tool) -> (RwSignal<String>, Memo<super::association_dialogs::Read>) {
    let text = tool.start_level("level");
    (text, read(tool, text, |value| (50.0..=99.99).contains(&value), dl::rsLevelInvalid))
}

/// The alternatives of a test about a median or a difference of medians.
fn alternatives() -> Vec<(&'static str, statlab_report::i18n::Localized)> {
    vec![("not-equal", dl::meansNotEqual), ("less", dl::meansLess), ("greater", dl::meansGreater)]
}

fn any(value: f64) -> bool {
    value.is_finite()
}

/// The 1-sample sign test and the 1-sample Wilcoxon: each column's median, with its interval, and
/// against a hypothesized median when one is given.
fn one_sample(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let hypothesized_text = tool.start("hypothesized", String::new());
    let hypothesized = read(tool, hypothesized_text, any, dl::capNumberInvalid);
    let alternative = tool.start("alternative", "not-equal");
    let (level_text, level) = interval_level(tool);
    let can_submit = Signal::derive(move || {
        chosen.with(|chosen| !chosen.is_empty())
            && hypothesized.with(|(_, error)| error.is_none())
            && level.with(|(value, _)| value.is_some())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "hypothesized": hypothesized.get_untracked().0,
                "alternative": alternative.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_list(tool, words(tool, dl::meansSamples), usable.clone(), chosen, hint(tool, dl::meansSamplesHint), Signal::stored(false))}
                {field_of(tool, dl::npHypothesizedMedian, hypothesized_text, hypothesized, Some(dl::meansHypothesizedHint), false)}
                {choice(tool, dl::meansAlternative, alternatives, alternative.into(), move |chosen| alternative.set(chosen), || None)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn sign(tool: Tool) -> Form {
    one_sample(tool)
}

pub(crate) fn wilcoxon(tool: Tool) -> Form {
    one_sample(tool)
}

/// Mann-Whitney: two columns' difference of medians, its interval and its test.
pub(crate) fn mann_whitney(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    let first = tool.start("first", initial.first().or(usable.first()).map_or(-1, |&index| index as i64));
    let second = tool.start(
        "second",
        initial
            .get(1)
            .copied()
            .or_else(|| usable.iter().copied().find(|&index| index as i64 != first.get_untracked()))
            .map_or(-1, |index| index as i64),
    );
    let hypothesized_text = tool.start("hypothesized", "0".to_owned());
    let hypothesized = read(tool, hypothesized_text, any, dl::capNumberInvalid);
    let alternative = tool.start("alternative", "not-equal");
    let (level_text, level) = interval_level(tool);
    let same = Signal::derive(move || first.get() >= 0 && first.get() == second.get());
    let can_submit = Signal::derive(move || {
        first.get() >= 0
            && second.get() >= 0
            && !same.get()
            && hypothesized.with(|(value, error)| error.is_none() && value.is_some())
            && level.with(|(value, _)| value.is_some())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "first": first.get_untracked(),
                "second": second.get_untracked(),
                "hypothesized": hypothesized.get_untracked().0.unwrap_or(0.0),
                "alternative": alternative.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let second_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::meansSameColumns } else { dl::npMannWhitneyHint })().to_owned()));
            view! {
                {column_choice(tool, words(tool, dl::meansSample1), columns, first.into(), move |chosen| first.set(chosen), false, None)}
                {column_choice(tool, words(tool, dl::meansSample2), columns, second.into(), move |chosen| second.set(chosen), false, second_hint)}
                {field_of(tool, dl::meansHypothesizedDifference, hypothesized_text, hypothesized, None, true)}
                {choice(tool, dl::meansAlternative, alternatives, alternative.into(), move |chosen| alternative.set(chosen), || None)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}

/// The first column in use that is not `taken`, or -1.
fn other(used: &[usize], taken: &[i64]) -> i64 {
    used.iter().map(|&index| index as i64).find(|index| !taken.contains(index)).unwrap_or(-1)
}

/// Kruskal-Wallis and Mood's median test: a response by the levels of a factor.
fn by_factor(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let used = tool.used_columns();
    let initial = initial_columns(&usable, tool);
    let response = tool.start("column", initial.first().or(usable.first()).map_or(-1, |&index| index as i64));
    let factor = tool.start("factor", other(&used, &[response.get_untracked()]));
    let same = Signal::derive(move || response.get() >= 0 && response.get() == factor.get());
    let can_submit = Signal::derive(move || response.get() >= 0 && factor.get() >= 0 && !same.get());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({ "column": response.get_untracked(), "factor": factor.get_untracked() }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() || used.len() < 2 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let factor_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::meansSameColumns } else { dl::npFactorHint })().to_owned()));
            view! {
                {column_choice(tool, words(tool, dl::npResponse), Signal::stored(usable.clone()), response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::npResponseHint))}
                {column_choice(tool, words(tool, dl::npFactor), Signal::stored(used.clone()), factor.into(), move |chosen| factor.set(chosen), false, factor_hint)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn kruskal_wallis(tool: Tool) -> Form {
    by_factor(tool)
}

pub(crate) fn mood_median(tool: Tool) -> Form {
    by_factor(tool)
}

/// The Friedman test: a response by treatments, in blocks.
pub(crate) fn friedman(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let used = tool.used_columns();
    let initial = initial_columns(&usable, tool);
    let response = tool.start("column", initial.first().or(usable.first()).map_or(-1, |&index| index as i64));
    let treatment = tool.start("treatment", other(&used, &[response.get_untracked()]));
    let block = tool.start("block", other(&used, &[response.get_untracked(), treatment.get_untracked()]));
    let same = Signal::derive(move || {
        let (response, treatment, block) = (response.get(), treatment.get(), block.get());
        response == treatment || response == block || treatment == block
    });
    let can_submit = Signal::derive(move || response.get() >= 0 && treatment.get() >= 0 && block.get() >= 0 && !same.get());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "column": response.get_untracked(),
                "treatment": treatment.get_untracked(),
                "block": block.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() || used.len() < 3 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let all = Signal::stored(used.clone());
            let block_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::tablesSame } else { dl::npBlockHint })().to_owned()));
            view! {
                {column_choice(tool, words(tool, dl::npResponse), Signal::stored(usable.clone()), response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::npResponseHint))}
                {column_choice(tool, words(tool, dl::npTreatment), all, treatment.into(), move |chosen| treatment.set(chosen), false, hint(tool, dl::npTreatmentHint))}
                {column_choice(tool, words(tool, dl::npBlock), all, block.into(), move |chosen| block.set(chosen), false, block_hint)}
            }
            .into_any()
        }),
    }
}

/// The runs test: whether each column's values above and below a value, in their order, come in
/// runs as chance would arrange them.
pub(crate) fn runs(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let above_text = tool.start("above", String::new());
    let above = read(tool, above_text, any, dl::capNumberInvalid);
    let can_submit = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()) && above.with(|(_, error)| error.is_none()));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let value = if above_text.with_untracked(|text| trim(text).is_empty()) { None } else { above.get_untracked().0 };
            tool.run(json!({ "columns": chosen.get_untracked(), "above": value }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_list(tool, words(tool, dl::meansSamples), usable.clone(), chosen, hint(tool, dl::meansSamplesHint), Signal::stored(false))}
                {field_of(tool, dl::npAbove, above_text, above, Some(dl::npAboveHint), false)}
            }
            .into_any()
        }),
    }
}
