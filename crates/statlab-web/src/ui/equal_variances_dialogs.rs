//! Stat › ANOVA › Test for equal variances: a response split by a factor column, or one column per
//! level, with each level's standard deviation and the tests of whether they are all equal.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::equal_variances::MOST_LEVELS;

use super::analyses::{as_i64, group_count, initial_columns, labelled_group_select, number, numeric_columns, words};
use super::tools::{Form, Tool, column_list, empty, marked, text_box};

pub(crate) fn equal_variances(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool).into_iter().take(1).collect::<Vec<_>>());
    let factor = tool.start("factor", -1i64);
    let normal = tool.start("normal", false);
    let level_text = tool.start_level("level");
    let level = Memo::new(move |_| {
        level_text.with(|text| if trim(text).is_empty() { None } else { number(tool, text).filter(|value| (1.0..=99.99).contains(value)) })
    });
    let levels =
        Memo::new(move |_| if factor.get() >= 0 { group_count(&tool.worksheet().worksheet, factor.get()) } else { chosen.with(Vec::len) });
    let columns_problem = Memo::new(move |_| {
        let count = chosen.with(Vec::len);
        if count == 0 {
            None
        } else if factor.get() >= 0 && count > 1 {
            Some(dl::anovaOneResponse)
        } else if factor.get() < 0 && count < 2 {
            Some(dl::anovaTwoColumns)
        } else {
            None
        }
    });
    let too_many = Memo::new(move |_| levels.get() > MOST_LEVELS);
    let can_submit = Signal::derive(move || {
        chosen.with(|chosen| !chosen.is_empty()) && columns_problem.get().is_none() && !too_many.get() && level.get().is_some()
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "factor": factor.get_untracked(),
                "level": level.get_untracked().unwrap_or(95.0) / 100.0,
                "normal": normal.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let max = MOST_LEVELS.to_string();
            let list_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if factor.get() < 0 && too_many.get() {
                    tool.say(dl::evTooManyLevels, &[("max", &max)])
                } else {
                    tool.t(columns_problem.get().unwrap_or(dl::anovaResponsesHint))().to_owned()
                }
            }));
            let bad_list = Signal::derive(move || columns_problem.get().is_some() || (factor.get() < 0 && too_many.get()));
            let factor_hint = move || {
                if factor.get() >= 0 && too_many.get() {
                    tool.say(dl::evTooManyLevels, &[("max", &MOST_LEVELS.to_string())])
                } else {
                    tool.t(dl::anovaFactorHint)().to_owned()
                }
            };
            let level_bad = Signal::derive(move || level.get().is_none());
            let level_error = move || level_bad.get().then(|| tool.t(dl::meansLevelInvalid)().to_owned());
            view! {
                {column_list(tool, words(tool, dl::anovaResponses), usable.clone(), chosen, list_hint, bad_list)}
                {labelled_group_select(tool, dl::anovaFactor, move || as_i64(&chosen.get()), factor, MOST_LEVELS, factor_hint)}
                {text_box(tool, words(tool, dl::meansLevelField), level_text, level_error, level_bad, marked(false, level_bad), Some("decimal"))}
                <label class="field field--check field--check-hint">
                    <input
                        type="checkbox"
                        prop:checked=move || normal.get()
                        on:change=move |event| normal.set(event_target_checked(&event))
                        aria-describedby="equal-variances-normal-hint"
                    />
                    <span>
                        {tool.t(dl::evNormal)} <span id="equal-variances-normal-hint" class="field__hint">
                            {tool.t(dl::evNormalHint)}
                        </span>
                    </span>
                </label>
            }
            .into_any()
        }),
    }
}
