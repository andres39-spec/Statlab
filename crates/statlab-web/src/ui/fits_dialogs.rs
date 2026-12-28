//! Stat › Quality Tools › Individual distribution identification, Johnson transformation, and
//! Capability analysis › Automated (P11): which distributions and transformations to fit and the
//! percentiles to give; the p-value a Johnson curve must pass and whether to keep the transformed
//! values; and the subgroups, limits and α of a capability analysis that chooses its method.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::fits::{FAMILIES, MOST_PERCENTS, PERCENTS};
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{as_i64, hint, initial_columns, number, numeric_columns, other_columns, whole_number, words};
use super::capability_more_dialogs::{column_field, level_range, limits, one_column};
use super::gage_dialogs::{number_box, number_reader, required};
use super::tools::{Form, Tool, boxed, column_choice, column_list, empty, radio, text_box};

fn criterion_range(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value < 1.0)).then_some(dl::fitCriterionInvalid)
}

fn alpha_range(value: f64) -> Option<Localized> {
    (!(0.001..=0.5).contains(&value)).then_some(dl::fitAlphaInvalid)
}

fn family_label(id: &str) -> Localized {
    match id {
        "lognormal" => dl::cmdLognormal,
        "lognormal3" => dl::fitLognormal3,
        "exponential" => dl::cmdExponential,
        "exponential2" => dl::fitExponential2,
        "weibull" => dl::cmdWeibull,
        "weibull3" => dl::fitWeibull3,
        "smallest-extreme" => dl::cmdSmallest,
        "largest-extreme" => dl::cmdLargest,
        "gamma" => dl::cmdGamma,
        "gamma3" => dl::fitGamma3,
        "logistic" => dl::fitLogistic,
        "loglogistic" => dl::fitLoglogistic,
        "loglogistic3" => dl::fitLoglogistic3,
        "box-cox" => dl::fitBoxCox,
        "johnson" => dl::fitJohnson,
        _ => dl::fitNormal,
    }
}

/// Percentiles apart by semicolons or spaces, or what is wrong with them; blank for none.
fn read_percents(tool: Tool, text: RwSignal<String>) -> Memo<(Option<Vec<f64>>, Option<String>)> {
    Memo::new(move |_| {
        let lang = tool.lang.get();
        text.with(|text| {
            let parts = text.split(|c: char| c == ';' || c.is_whitespace()).filter(|part| !part.is_empty());
            match parts.map(|part| number(tool, part)).collect::<Option<Vec<f64>>>() {
                Some(values) if values.len() <= MOST_PERCENTS && values.iter().all(|&v| v > 0.0 && v < 100.0) => (Some(values), None),
                _ => (None, Some(dl::fitPercentsInvalid.get(lang).to_owned())),
            }
        })
    })
}

/// Individual distribution identification: the columns, the distributions and transformations to
/// fit, the percentiles and their confidence, and how λ and Johnson's curve are chosen.
pub(crate) fn identification(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let families = tool.start("families", FAMILIES.to_vec());
    let usual: Vec<String> = PERCENTS.iter().map(|&p| tool.number_words(p)).collect();
    let percents_text = tool.start("percents", usual.join("; "));
    let percents = read_percents(tool, percents_text);
    let level_text = tool.start_level("confidence");
    let level = number_reader(tool, level_text, level_range);
    let lambda = tool.start("lambda", "rounded");
    let criterion_text = tool.start("criterion", tool.number_words(0.1));
    let criterion = number_reader(tool, criterion_text, criterion_range);
    let with = move |id: &'static str| families.with(|families| families.contains(&id));
    let can_submit = Signal::derive(move || {
        chosen.with(|chosen| !chosen.is_empty())
            && families.with(|families| !families.is_empty())
            && percents.with(|p| p.0.is_some())
            && level.with(|r| r.0.is_some())
            && (!with("johnson") || criterion.with(|r| r.0.is_some()))
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            // In the order the results give them, whatever the order they were ticked in.
            let ticked: Vec<&str> = FAMILIES.iter().copied().filter(|&id| families.with_untracked(|f| f.contains(&id))).collect();
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "families": ticked,
                "percents": percents.get_untracked().0.unwrap_or_default(),
                "confidence": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "lambda": lambda.get_untracked(),
                "criterion": criterion.get_untracked().0.unwrap_or(0.1),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let boxes = FAMILIES
                .iter()
                .map(|&id| {
                    view! {
                        <label>
                            <input
                                type="checkbox"
                                prop:checked=move || with(id)
                                on:change=move |event| {
                                    let ticked = event_target_checked(&event);
                                    families.update(|families| {
                                        families.retain(|&other| other != id);
                                        if ticked {
                                            families.push(id);
                                        }
                                    });
                                }
                            />
                            {tool.t(family_label(id))}
                        </label>
                    }
                })
                .collect_view();
            let lambda_field = move || {
                with("box-cox").then(|| {
                    view! {
                        <fieldset class="field field--radios">
                            <legend class="field__label">{tool.t(dl::fitLambda)}</legend>
                            {radio(tool, "id-lambda", "rounded", dl::cmdLambdaRounded, lambda)}
                            {radio(tool, "id-lambda", "optimal", dl::cmdLambdaOptimal, lambda)}
                        </fieldset>
                    }
                })
            };
            let johnson_field = move || {
                with("johnson").then(|| {
                    number_box(
                        tool,
                        dl::fitCriterion,
                        criterion_text,
                        required(tool, criterion, criterion_text),
                        Some(dl::fitCriterionHint),
                    )
                })
            };
            view! {
                {column_list(tool, words(tool, dl::fitColumns), numeric.clone(), chosen, hint(tool, dl::fitColumnsHint), Signal::stored(false))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::fitFamilies)}</legend>
                    <div class="fits__buttons">
                        <button type="button" class="button" on:click=move |_| families.set(FAMILIES.to_vec())>{tool.t(dl::fitAll)}</button>
                        <button type="button" class="button" on:click=move |_| families.set(Vec::new())>{tool.t(dl::fitNone)}</button>
                    </div>
                    <div class="fits__families">{boxes}</div>
                    {move || families.with(Vec::is_empty).then(|| view! { <p class="tool__refusal" role="alert">{tool.t(dl::fitFamiliesMissing)}</p> })}
                </fieldset>
                {number_box(tool, dl::fitPercents, percents_text, Signal::derive(move || percents.with(|p| p.1.clone())), Some(dl::fitPercentsHint))}
                {number_box(tool, dl::cmdLevel, level_text, required(tool, level, level_text), Some(dl::fitLevelHint))}
                {lambda_field}
                {johnson_field}
            }
            .into_any()
        }),
    }
}

/// The Johnson transformation: the columns, the p-value it must pass and whether to write the
/// transformed values into a new column.
pub(crate) fn johnson(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let criterion_text = tool.start("criterion", tool.number_words(0.1));
    let criterion = number_reader(tool, criterion_text, criterion_range);
    let store = tool.start("store", false);
    let can_submit = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()) && criterion.with(|r| r.0.is_some()));
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "criterion": criterion.get_untracked().0.unwrap_or(0.1),
                "store": store.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_list(tool, words(tool, dl::fitColumns), numeric.clone(), chosen, hint(tool, dl::fitColumnsHint), Signal::stored(false))}
                {number_box(tool, dl::fitCriterion, criterion_text, required(tool, criterion, criterion_text), Some(dl::fitCriterionHint))}
                {boxed(words(tool, dl::fitStore), store)}
            }
            .into_any()
        }),
    }
}

/// Automated capability: the data in one column with a subgroup size or ID column, or one subgroup
/// a row across columns; the limits; the p-value a method must pass; and the intervals' level.
pub(crate) fn automated(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = tool.start("layout", "column");
    let chosen = one_column(tool, &numeric);
    let size_mode = tool.start("subgroup.kind", "number");
    let size_text = tool.start("subgroup.value", "1".to_owned());
    let size_column = tool.start("subgroup.column", -1);
    let spec = limits(tool, true);
    let alpha_text = tool.start("alpha", tool.number_words(0.05));
    let alpha = number_reader(tool, alpha_text, alpha_range);
    let level_text = tool.start_level("confidence");
    let level = number_reader(tool, level_text, level_range);
    let size_number = Memo::new(move |_| size_text.with(|text| whole_number(text, 1.0)));
    let size_ok = Signal::derive(move || {
        layout.get() == "rows" || if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 }
    });
    let columns_ok = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        if layout.get() == "rows" { count >= 2 } else { count == 1 }
    });
    let can = spec;
    let can_submit = Signal::derive(move || {
        columns_ok.get() && size_ok.get() && can.ok() && alpha.with(|r| r.0.is_some()) && level.with(|r| r.0.is_some())
    });
    let submit_spec = spec;
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let column = size_column.get_untracked();
            let subgroup = if size_mode.get_untracked() == "column" && column >= 0 {
                json!({ "kind": "column", "column": column })
            } else {
                json!({ "kind": "number", "value": size_number.get_untracked().unwrap_or(1.0) })
            };
            tool.run(json!({
                "layout": layout.get_untracked(),
                "columns": chosen.get_untracked(),
                "subgroup": subgroup,
                "lsl": submit_spec.lsl.get_untracked().0,
                "usl": submit_spec.usl.get_untracked().0,
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "confidence": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let data = {
                let numeric = numeric.clone();
                move || {
                    if layout.get() == "rows" {
                        return column_list(tool, words(tool, dl::ccRowColumns), numeric.clone(), chosen, None, Signal::stored(false))
                            .into_any();
                    }
                    let size_field = move || {
                        (size_mode.get() == "number").then(|| {
                            let hint = move || {
                                let typed = size_text.with(|text| !trim(text).is_empty());
                                Some(
                                    tool.t(if typed && size_number.get().is_none() { dl::cmdSizeInvalid } else { dl::fitSizeHint })()
                                        .to_owned(),
                                )
                            };
                            text_box(
                                tool,
                                words(tool, dl::ccSubgroupSize),
                                size_text,
                                hint,
                                Signal::derive(move || size_number.get().is_none()),
                                || "field--nested".to_owned(),
                                Some("numeric"),
                            )
                        })
                    };
                    let id_field = move || {
                        (size_mode.get() == "column").then(|| {
                            let others = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));
                            view! {
                                <div class="field--nested">
                                    {column_choice(tool, words(tool, dl::ccIdColumn), others, size_column.into(), move |column| size_column.set(column), true, None)}
                                </div>
                            }
                        })
                    };
                    view! {
                        {column_field(tool, dl::cmdVariable, numeric.clone(), chosen)}
                        <fieldset class="field field--radios">
                            <legend class="field__label">{tool.t(dl::cmdSubgroupsBw)}</legend>
                            {radio(tool, "ca-size", "number", dl::ccSubgroupSize, size_mode)}
                            {size_field}
                            {radio(tool, "ca-size", "column", dl::ccSubgroupIds, size_mode)}
                            {id_field}
                        </fieldset>
                    }
                    .into_any()
                }
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                    <label>
                        <input
                            type="radio"
                            name="ca-layout"
                            prop:checked=move || layout.get() == "column"
                            on:change=move |_| {
                                layout.set("column");
                                chosen.update(|chosen| chosen.truncate(1));
                            }
                        />
                        {tool.t(dl::ccLayoutColumn)}
                    </label>
                    {radio(tool, "ca-layout", "rows", dl::ccLayoutRows, layout)}
                </fieldset>
                {data}
                {spec.view(tool, dl::capSpecHint)}
                {number_box(tool, dl::fitAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::fitAlphaHint))}
                {number_box(tool, dl::cmdLevel, level_text, required(tool, level, level_text), Some(dl::fitLevelHint))}
            }
            .into_any()
        }),
    }
}
