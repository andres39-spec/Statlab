//! Stat › ANOVA › One-way ANOVA: a response split by a factor column, or one column per level, with
//! the F test (or Welch's) and the comparisons of the means.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::anova::MOST_LEVELS;
use statlab_report::scripts::descriptive::variable_name;
use statlab_report::scripts::graphs::group_index;

use super::analyses::{as_i64, group_count, initial_columns, labelled_group_select, number, numeric_columns, words};
use super::sheet::natural_order;
use super::tools::{Form, Tool, boxed, choice, column_list, empty, marked, pick, text_box};

/// Whether saved settings ask for a method of comparisons; none, for its usual tick, when they are of
/// the other kind of variances.
fn compared(saved: &serde_json::Value, method: &str) -> Option<bool> {
    let equal = saved.get("equalVariances")?.as_bool()?;
    let methods = saved.get("comparisons")?.as_array()?;
    (equal != (method == "games-howell")).then(|| methods.iter().any(|each| each == method))
}

pub(crate) fn one_way(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool).into_iter().take(1).collect::<Vec<_>>());
    let factor = tool.start("factor", -1i64);
    let equal = tool.start("equalVariances", true);
    let tukey = tool.start_from(true, |saved| compared(saved, "tukey"));
    let fisher = tool.start_from(false, |saved| compared(saved, "fisher"));
    let games_howell = tool.start_from(true, |saved| compared(saved, "games-howell"));
    let dunnett = tool.start_from(false, |saved| compared(saved, "dunnett"));
    let hsu = tool.start_from(false, |saved| compared(saved, "hsu"));
    // The levels' names, for Dunnett's control: the factor's values, or the columns.
    let level_names = Memo::new(move |_| {
        let sheet = tool.worksheet();
        if factor.get() >= 0 {
            let natural = natural_order();
            group_index(&sheet.worksheet, Some(factor.get() as usize), tool.regional, &natural).map_or_else(Vec::new, |index| index.labels)
        } else {
            chosen.with(|chosen| chosen.iter().map(|&column| variable_name(&sheet.worksheet, column)).collect())
        }
    });
    let control = tool.start_from(0_usize, |saved| {
        let name = saved.get("control")?.as_str()?.to_owned();
        level_names.with_untracked(|names| names.iter().position(|level| *level == name))
    });
    Effect::new(move |before: Option<Vec<String>>| {
        let names = level_names.get();
        if before.is_some_and(|before| before != names) {
            control.set(0);
        }
        names
    });
    let alternative = tool.start("alternative", "not-equal");
    let best = tool.start("best", "largest");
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
            let equal_variances = equal.get_untracked();
            let comparisons: Vec<&str> = if equal_variances {
                [
                    ("tukey", tukey.get_untracked()),
                    ("fisher", fisher.get_untracked()),
                    ("dunnett", dunnett.get_untracked()),
                    ("hsu", hsu.get_untracked()),
                ]
                .into_iter()
                .filter(|(_, on)| *on)
                .map(|(name, _)| name)
                .collect()
            } else if games_howell.get_untracked() {
                vec!["games-howell"]
            } else {
                Vec::new()
            };
            let asked = |method: &str| comparisons.contains(&method);
            let against =
                asked("dunnett").then(|| level_names.with_untracked(|names| names.get(control.get_untracked()).cloned())).flatten();
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "factor": factor.get_untracked(),
                "equalVariances": equal_variances,
                "level": level.get_untracked().unwrap_or(95.0) / 100.0,
                "comparisons": comparisons,
                "control": against,
                "alternative": asked("dunnett").then(|| alternative.get_untracked()),
                "best": asked("hsu").then(|| best.get_untracked()),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let list_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                let max = MOST_LEVELS.to_string();
                if factor.get() < 0 && too_many.get() {
                    tool.say(dl::anovaTooManyLevels, &[("max", &max)])
                } else {
                    tool.t(columns_problem.get().unwrap_or(dl::anovaResponsesHint))().to_owned()
                }
            }));
            let bad_list = Signal::derive(move || columns_problem.get().is_some() || (factor.get() < 0 && too_many.get()));
            let factor_hint = move || {
                if factor.get() >= 0 && too_many.get() {
                    tool.say(dl::anovaTooManyLevels, &[("max", &MOST_LEVELS.to_string())])
                } else {
                    tool.t(dl::anovaFactorHint)().to_owned()
                }
            };
            let level_bad = Signal::derive(move || level.get().is_none());
            let level_error = move || level_bad.get().then(|| tool.t(dl::meansLevelInvalid)().to_owned());
            let comparisons = move || {
                if equal.get() {
                    view! { {boxed(words(tool, dl::anovaTukey), tukey)} {boxed(words(tool, dl::anovaFisher), fisher)}
                        {boxed(words(tool, dl::anovaDunnett), dunnett)} {boxed(words(tool, dl::anovaHsu), hsu)}
                    }
                    .into_any()
                } else {
                    boxed(words(tool, dl::anovaGamesHowell), games_howell)
                }
            };
            let with_control = move || {
                (equal.get() && dunnett.get()).then(|| {
                    let ways =
                        || vec![("not-equal", dl::anovaAnyDifference), ("greater", dl::anovaAboveControl), ("less", dl::anovaBelowControl)];
                    view! {
                        {pick(
                            tool,
                            words(tool, dl::anovaControl),
                            move || level_names.with(|names| names.iter().cloned().enumerate().collect()),
                            control,
                            move || Some(tool.t(dl::anovaControlHint)().to_owned()),
                        )}
                        {choice(tool, dl::anovaControlLooks, ways, alternative.into(), move |chosen| alternative.set(chosen), || None)}
                    }
                })
            };
            let with_best = move || {
                (equal.get() && hsu.get()).then(|| {
                    let means = || vec![("largest", dl::anovaBestLargest), ("smallest", dl::anovaBestSmallest)];
                    choice(tool, dl::anovaBest, means, best.into(), move |chosen| best.set(chosen), || None)
                })
            };
            view! {
                {column_list(tool, words(tool, dl::anovaResponses), usable.clone(), chosen, list_hint, bad_list)}
                {labelled_group_select(tool, dl::anovaFactor, move || as_i64(&chosen.get()), factor, MOST_LEVELS, factor_hint)}
                <label class="field field--check field--check-hint">
                    <input
                        type="checkbox"
                        prop:checked=move || equal.get()
                        on:change=move |event| equal.set(event_target_checked(&event))
                        aria-describedby="anova-equal-hint"
                    />
                    <span>
                        {tool.t(dl::anovaEqualVariances)} <span id="anova-equal-hint" class="field__hint">
                            {tool.t(dl::anovaEqualVariancesHint)}
                        </span>
                    </span>
                </label>
                {text_box(tool, words(tool, dl::meansLevelField), level_text, level_error, level_bad, marked(false, level_bad), Some("decimal"))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::anovaComparisons)}</legend>
                    {comparisons}
                </fieldset>
                {with_control}
                {with_best}
            }
            .into_any()
        }),
    }
}
