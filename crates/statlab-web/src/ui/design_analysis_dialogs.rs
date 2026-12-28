//! Stat › DOE › Screening design › Analyze screening design: a response, the factors with their
//! planned levels, the blocks, the terms to choose among and how they are chosen. And Stat › DOE ›
//! Factorial design › Analyze split-plot design: a response, the factors that are hard to change,
//! those that are easy, the whole plots, the blocks and the terms' highest order.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::worksheet::Value;
use statlab_report::i18n::designs as dd;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::screening::MOST_FACTORS;
use statlab_report::scripts::split_plot;

use super::analyses::{group_count, hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{Read, field_of, read};
use super::doe_dialogs::{levels_field, levels_text, planned_levels};
use super::gage_dialogs::{number_box, number_reader, required};
use super::regression_dialogs::usual_alphas;
use super::remember::interned;
use super::tools::{Form, Tool, check, choice, column_choice, column_picks, empty, radios};

/// Every column that holds something.
fn used_columns(tool: Tool) -> Vec<usize> {
    let worksheet = &tool.worksheet().worksheet;
    worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
}

/// The columns left for a choice: those `taken` does not hold.
fn left(all: &[usize], taken: impl Fn(usize) -> bool + Copy + Send + Sync + 'static) -> Signal<Vec<usize>> {
    let all = all.to_vec();
    Signal::derive(move || all.iter().copied().filter(|&index| !taken(index)).collect())
}

/// Stat › DOE › Screening design › Analyze screening design.
pub(crate) fn screening(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all = used_columns(tool);
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let factors = tool.start("factors", Vec::<usize>::new());
    let blocks = tool.start("blocks", -1_i64);
    let terms = tool.start("terms", "quadratic");
    let selection = tool.start("selection", "forwardAicc");
    // Settings that leave an alpha out mean the method's own.
    let usual = usual_alphas(selection.get_untracked());
    let (enter_text, remove_text) = (tool.start("alphaEnter", usual.0.to_owned()), tool.start("alphaRemove", usual.1.to_owned()));
    let hierarchical = tool.start("hierarchical", true);
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let residuals = tool.start("residuals", true);
    let planned = tool.start_from(String::new(), |saved| levels_text(tool, saved));
    let decimal = tool.regional.decimal;
    let levels = Memo::new(move |_| planned.with(|text| planned_levels(text, factors.with(Vec::len), decimal)));
    let enter = read(tool, enter_text, |value| value > 0.0 && value <= 1.0, dl::frAlphaInvalid);
    let remove_read = read(tool, remove_text, |value| value > 0.0 && value <= 1.0, dl::frAlphaInvalid);
    let remove = Memo::new(move |_| -> Read {
        let (value, error) = remove_read.get();
        match (value, enter.with(|(value, _)| *value)) {
            (Some(out), Some(entered)) if selection.get() == "stepwise" && entered > out => {
                (None, Some(dl::frAlphaOrder.get(tool.lang.get()).to_owned()))
            }
            _ => (value, error),
        }
    });
    let uses_enter = move || matches!(selection.get(), "stepwise" | "forward");
    let uses_remove = move || matches!(selection.get(), "stepwise" | "backward");
    // A factor with other than two levels (three numbers allow a middle one; the analysis checks it is
    // halfway), unless its planned levels are given.
    let not_two = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        let given = levels.get().and_then(|levels| levels.as_array().cloned()).unwrap_or_default();
        factors.with(|factors| {
            factors.iter().enumerate().find_map(|(j, &column)| {
                let count = group_count(worksheet, column as i64);
                let numeric = worksheet.columns[column].values.iter().flatten().all(|value| matches!(value, Value::Number(_)));
                let planned = numeric && given.get(j).is_some_and(|pair| !pair.is_null());
                let fine = count == 2 || (numeric && count == 3) || (planned && count >= 2);
                (!fine).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let miscounted = Signal::derive(move || !(2..=MOST_FACTORS).contains(&factors.with(Vec::len)));
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !miscounted.get()
            && not_two.get().is_none()
            && levels.with(Option::is_some)
            && alpha.with(|(value, _)| value.is_some())
            && (!uses_enter() || enter.with(|(value, _)| value.is_some()))
            && (!uses_remove() || remove.with(|(value, _)| value.is_some()))
    });
    // A column chosen as the response or as the blocks leaves the factors.
    Effect::new(move |_| {
        let (chosen, block) = (response.get(), blocks.get());
        factors.update(|picked| picked.retain(|&column| column as i64 != chosen && column as i64 != block));
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "factors": factors.get_untracked(),
                "levels": levels.get_untracked().unwrap_or(serde_json::Value::Null),
                "blocks": blocks.get_untracked(),
                "terms": terms.get_untracked(),
                "selection": selection.get_untracked(),
                "alphaEnter": if uses_enter() { enter.get_untracked().0 } else { None },
                "alphaRemove": if uses_remove() { remove.get_untracked().0 } else { None },
                "hierarchical": hierarchical.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let factor_columns = left(&all, move |index| index as i64 == response.get() || index as i64 == blocks.get());
            let block_columns = left(&all, move |index| index as i64 == response.get() || factors.with(|picked| picked.contains(&index)));
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if let Some((name, count)) = not_two.get() {
                    tool.say(dl::facNotTwoLevels, &[("name", &name), ("count", &count.to_string())])
                } else if miscounted.get() {
                    tool.say(dd::scrTwoFactors, &[("max", &MOST_FACTORS.to_string())])
                } else {
                    tool.t(dd::scrFactorsHint)().to_owned()
                }
            }));
            let bad_factors = Signal::derive(move || miscounted.get() || not_two.get().is_some());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::facFactors), factor_columns, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {levels_field(tool, planned, levels)}
                {column_choice(tool, words(tool, dl::facBlocks), block_columns, blocks.into(), move |chosen| blocks.set(chosen), true, hint(tool, dl::facBlocksHint))}
                {choice(
                    tool,
                    dd::scrTerms,
                    || {
                        vec![
                            ("quadratic", dd::scrTermsQuadratic),
                            ("interactions", dd::scrTermsInteractions),
                            ("squares", dd::scrTermsSquares),
                            ("linear", dd::scrTermsLinear),
                        ]
                    },
                    terms.into(),
                    move |chosen| terms.set(chosen),
                    move || Some(tool.t(dd::scrTermsHint)().to_owned()),
                )}
                {choice(
                    tool,
                    dd::scrMethod,
                    || {
                        vec![
                            ("forwardAicc", dl::frForwardAicc),
                            ("forwardBic", dl::frForwardBic),
                            ("stepwise", dl::frStepwise),
                            ("forward", dl::frForward),
                            ("backward", dl::frBackward),
                            ("none", dl::frSelectionNone),
                        ]
                    },
                    selection.into(),
                    move |chosen| {
                        selection.set(chosen);
                        let (entering, leaving) = usual_alphas(chosen);
                        enter_text.set(entering.to_owned());
                        remove_text.set(leaving.to_owned());
                    },
                    move || (selection.get() != "none").then(|| tool.t(dl::frSelectionHint)().to_owned()),
                )}
                {move || uses_enter().then(|| field_of(tool, dl::frAlphaEnter, enter_text, enter, None, true))}
                {move || uses_remove().then(|| field_of(tool, dl::frAlphaRemove, remove_text, remove, None, true))}
                {move || (selection.get() != "none").then(|| check(tool, dd::scrHierarchical, hierarchical))}
                {number_box(tool, dl::facAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::facAlphaHint))}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

/// The highest order of the terms as the dialog's choices name it: every order (`15`) from as many
/// as the factors up.
fn split_order(saved: &serde_json::Value) -> Option<&'static str> {
    let order = saved.get("order")?.as_u64()?;
    let count = |key: &str| saved.get(key).and_then(|list| list.as_array()).map_or(0, |list| list.len() as u64);
    Some(if order > 3 && order >= count("hard") + count("easy") { "15" } else { interned(&order.to_string()) })
}

/// Stat › DOE › Factorial design › Analyze split-plot design.
pub(crate) fn split_plot(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all = used_columns(tool);
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let hard = tool.start("hard", Vec::<usize>::new());
    let easy = tool.start("easy", Vec::<usize>::new());
    // The column Create split-plot design wrote, the newest if there are several: without it, whole
    // plots set up twice alike would be taken as one.
    let written = [dd::splColumnPlots.en, dd::splColumnPlots.es];
    let named =
        |index: &usize| tool.worksheet().worksheet.columns.get(*index).is_some_and(|c| written.iter().any(|w| c.name.starts_with(w)));
    let plots = tool.start("plots", all.iter().rev().copied().find(named).map_or(-1, |index| index as i64));
    let blocks = tool.start("blocks", -1_i64);
    let order = tool.start_from("2", split_order);
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let residuals = tool.start("residuals", true);
    // The first factor of a list with too few levels or too many: its name and how many it has.
    let miscounted = move |factors: RwSignal<Vec<usize>>| {
        Memo::new(move |_| {
            let worksheet = &tool.worksheet().worksheet;
            factors.with(|factors| {
                factors.iter().find_map(|&column| {
                    let count = group_count(worksheet, column as i64);
                    (!(2..=split_plot::MOST_LEVELS).contains(&count)).then(|| (worksheet.columns[column].name.clone(), count))
                })
            })
        })
    };
    let (hard_levels, easy_levels) = (miscounted(hard), miscounted(easy));
    let hard_count = Signal::derive(move || !(1..=split_plot::MOST_HARD).contains(&hard.with(Vec::len)));
    let easy_count =
        Signal::derive(move || easy.with(Vec::is_empty) || hard.with(Vec::len) + easy.with(Vec::len) > split_plot::MOST_FACTORS);
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !hard_count.get()
            && !easy_count.get()
            && hard_levels.get().is_none()
            && easy_levels.get().is_none()
            && alpha.with(|(value, _)| value.is_some())
    });
    // A column chosen in one place leaves the factors.
    Effect::new(move |_| {
        let taken = [response.get(), plots.get(), blocks.get()];
        let free = move |column: &usize| !taken.contains(&(*column as i64));
        hard.update(|picked| picked.retain(free));
        easy.update(|picked| picked.retain(free));
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let factors = hard.with_untracked(Vec::len) + easy.with_untracked(Vec::len);
            let order: usize = order.get_untracked().parse().unwrap_or(2);
            tool.run(json!({
                "response": response.get_untracked(),
                "hard": hard.get_untracked(),
                "easy": easy.get_untracked(),
                "plots": plots.get_untracked(),
                "blocks": blocks.get_untracked(),
                "order": order.min(factors),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let among = move |index: usize, picked: RwSignal<Vec<usize>>| picked.with(|picked| picked.contains(&index));
            let set_aside = move |index: usize| [response.get(), plots.get(), blocks.get()].contains(&(index as i64));
            let hard_columns = left(&all, move |index| set_aside(index) || among(index, easy));
            let easy_columns = left(&all, move |index| set_aside(index) || among(index, hard));
            let factor = move |index: usize| index as i64 == response.get() || among(index, hard) || among(index, easy);
            let plot_columns = left(&all, move |index| factor(index) || index as i64 == blocks.get());
            let block_columns = left(&all, move |index| factor(index) || index as i64 == plots.get());
            let levels_wrong = move |(name, count): (String, usize)| {
                let max = split_plot::MOST_LEVELS.to_string();
                tool.say(dd::splaLevelsInvalid, &[("name", &name), ("count", &count.to_string()), ("max", &max)])
            };
            let hard_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                let max = split_plot::MOST_HARD.to_string();
                match hard_levels.get() {
                    Some(wrong) => levels_wrong(wrong),
                    None => tool.say(if hard_count.get() { dd::splaHardInvalid } else { dd::splaHardHint }, &[("max", &max)]),
                }
            }));
            let easy_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || match easy_levels.get() {
                Some(wrong) => levels_wrong(wrong),
                None if easy_count.get() => tool.say(dd::splaEasyInvalid, &[("max", &split_plot::MOST_FACTORS.to_string())]),
                None => tool.t(dd::splaEasyHint)().to_owned(),
            }));
            let hard_bad = Signal::derive(move || hard_count.get() || hard_levels.get().is_some());
            let easy_bad = Signal::derive(move || easy_count.get() || easy_levels.get().is_some());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dd::splaHard), hard_columns, hard.into(), move |picked| hard.set(picked), hard_hint, hard_bad)}
                {column_picks(tool, words(tool, dd::splaEasy), easy_columns, easy.into(), move |picked| easy.set(picked), easy_hint, easy_bad)}
                {column_choice(tool, words(tool, dd::splaPlots), plot_columns, plots.into(), move |chosen| plots.set(chosen), true, hint(tool, dd::splaPlotsHint))}
                {column_choice(tool, words(tool, dl::facBlocks), block_columns, blocks.into(), move |chosen| blocks.set(chosen), true, hint(tool, dl::facBlocksHint))}
                {radios(tool, "split-plot-order", dl::facOrder, &[("1", dl::facOrder1), ("2", dl::facOrder2), ("3", dl::facOrder3), ("15", dl::facOrderAll)], order)}
                {number_box(tool, dl::facAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::facAlphaHint))}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}
