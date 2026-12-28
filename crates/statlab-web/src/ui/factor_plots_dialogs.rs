//! Stat › ANOVA › Main effects plot and Interaction plot: responses and the factor columns whose
//! levels they are averaged over, a plot for each response.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::factor_plots::{MOST_FACTORS, MOST_LEVELS};

use super::analyses::{group_count, initial_columns, numeric_columns, words};
use super::tools::{Form, Tool, column_list, column_picks, empty};

pub(crate) fn main_effects(tool: Tool) -> Form {
    factor_plots(tool, false)
}

pub(crate) fn interaction(tool: Tool) -> Form {
    factor_plots(tool, true)
}

fn factor_plots(tool: Tool, pairs: bool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let chosen = tool.start("columns", initial_columns(&usable, tool).into_iter().take(1).collect::<Vec<_>>());
    let factors = tool.start("factors", Vec::<usize>::new());
    let full = tool.start("full", false);
    let least = if pairs { 2 } else { 1 };
    // A factor with too many levels: its name and how many it has.
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        factors.with(|factors| {
            factors.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let factors_problem = Memo::new(move |_| {
        let count = factors.with(Vec::len);
        if count > MOST_FACTORS {
            Some(tool.say(dl::fpTooManyFactors, &[("max", &MOST_FACTORS.to_string())]))
        } else if pairs && count == 1 {
            Some(tool.t(dl::fpTwoFactors)().to_owned())
        } else {
            too_many.get().map(|(name, count)| {
                tool.say(dl::fpTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
            })
        }
    });
    let can_submit = Signal::derive(move || {
        chosen.with(|chosen| !chosen.is_empty()) && factors.with(Vec::len) >= least && factors_problem.get().is_none()
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let mut settings = json!({ "columns": chosen.get_untracked(), "factors": factors.get_untracked() });
            if pairs {
                settings["full"] = json!(full.get_untracked());
            }
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = usable.clone();
            let available = Signal::derive({
                let all = all.clone();
                move || chosen.with(|chosen| all.iter().copied().filter(|index| !chosen.contains(index)).collect::<Vec<_>>())
            });
            let response_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(dl::fpResponsesHint)().to_owned()));
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                factors_problem.get().unwrap_or_else(|| {
                    tool.say(if pairs { dl::fpFactorsHintPairs } else { dl::fpFactorsHintMain }, &[("max", &MOST_FACTORS.to_string())])
                })
            }));
            let bad_factors = Signal::derive(move || factors_problem.get().is_some());
            // A response chosen as a factor stops being one.
            let set_factors = move |picked: Vec<usize>| factors.set(picked);
            Effect::new(move |_| {
                let responses = chosen.get();
                if factors.with_untracked(|factors| factors.iter().any(|factor| responses.contains(factor))) {
                    factors.update(|factors| factors.retain(|factor| !responses.contains(factor)));
                }
            });
            view! {
                {column_list(tool, words(tool, dl::fpResponses), responses, chosen, response_hint, Signal::stored(false))}
                {column_picks(tool, words(tool, dl::fpFactors), available, factors.into(), set_factors, factors_hint, bad_factors)}
                {pairs.then(|| view! {
                    <label class="field field--check field--check-hint">
                        <input
                            type="checkbox"
                            prop:checked=move || full.get()
                            on:change=move |event| full.set(event_target_checked(&event))
                            aria-describedby="interaction-full-hint"
                        />
                        <span>
                            {tool.t(dl::fpFull)} <span id="interaction-full-hint" class="field__hint">
                                {tool.t(dl::fpFullHint)}
                            </span>
                        </span>
                    </label>
                })}
            }
            .into_any()
        }),
    }
}
