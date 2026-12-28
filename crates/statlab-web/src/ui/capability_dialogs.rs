//! Stat › Quality Tools › Capability analysis, a translation of v1's
//! `src/analyses/CapabilityDialogs.tsx`: one dialog for the normal capability analysis and the
//! capability summary, which adds the tests for special causes on its control charts.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_data::settings::{INDIVIDUAL_METHODS, SUBGROUP_METHODS};
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{as_i64, hint, initial_columns, number, numeric_columns, other_columns, whole_number, words};
use super::control_dialogs::{sigma_words, test_boxes};
use super::remember::given;
use super::tools::{Form, Tool, boxed, choice, column_choice, column_list, empty, marked, radio, text_box};

/// `INDIVIDUAL_TEXT`.
fn individual_words(method: &str) -> Localized {
    match method {
        "median-mr" => dl::capMedianMr,
        "mssd" => dl::capMssd,
        _ => dl::capAverageMr,
    }
}

/// A number field's value: none when empty; or the reason it cannot be used.
type Read = (Option<f64>, Option<String>);

/// The analysis: "normal" or "summary".
fn capability(tool: Tool, analysis: &'static str) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = tool.start("layout", "column");
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let size_mode = tool.start("subgroup.kind", "number");
    let size_text = tool.start("subgroup.value", String::new());
    let size_column = tool.start("subgroup.column", -1);
    let lsl_text = tool.start("lsl", String::new());
    let usl_text = tool.start("usl", String::new());
    let target_text = tool.start("target", String::new());
    let subgroup_method = tool.start("subgroupMethod", "pooled");
    let individual_method = tool.start("individualMethod", "average-mr");
    let unbiased = tool.start("unbiased", true);
    let mean_text = tool.start("historical.mean", String::new());
    let sigma_text = tool.start("historical.sigma", String::new());
    let tolerance_text = tool.start("tolerance", "6".to_owned());
    let intervals = tool.start_from(false, |saved| Some(given(saved, "confidence")));
    let level_text = tool.start_level("confidence.level");
    let sides = tool.start("confidence.sides", "two");
    let z_values = tool.start("zValues", false);
    let tests = tool.start("tests", tool.usual_tests(&[1, 2, 3, 4, 5, 6, 7, 8]));

    // A number field: empty is none; anything else must read as a number that passes `check`.
    let read = move |text: RwSignal<String>, check: fn(f64) -> Option<Localized>| {
        Memo::new(move |_| -> Read {
            text.with(|text| {
                if trim(text).is_empty() {
                    return (None, None);
                }
                let lang = tool.lang.get();
                match number(tool, text) {
                    None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
                    Some(value) => match check(value) {
                        Some(problem) => (None, Some(problem.get(lang).to_owned())),
                        None => (Some(value), None),
                    },
                }
            })
        })
    };
    let any = |_: f64| None;
    let positive = |value: f64| (value <= 0.0).then_some(dl::ccKnownPositive);
    let lsl = read(lsl_text, any);
    let usl = read(usl_text, any);
    let target = read(target_text, any);
    let mean = read(mean_text, any);
    let sigma = read(sigma_text, positive);
    let tolerance = read(tolerance_text, positive);
    let level = read(level_text, |value| (!(50.0..=99.9).contains(&value)).then_some(dl::capLevelInvalid));
    let spec_error = Memo::new(move |_| {
        let ((lsl, lsl_error), (usl, usl_error)) = (lsl.get(), usl.get());
        if lsl_error.is_some() || usl_error.is_some() {
            return None;
        }
        match (lsl, usl) {
            (None, None) => Some(tool.t(dl::capSpecMissing)().to_owned()),
            (Some(lsl), Some(usl)) if lsl >= usl => Some(tool.t(dl::capSpecOrder)().to_owned()),
            _ => None,
        }
    });

    let size_number = Memo::new(move |_| size_text.with(|text| whole_number(text, 1.0)));
    let size_ok = Signal::derive(move || {
        layout.get() == "rows" || if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 }
    });
    let columns_ok = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        if layout.get() == "rows" { count >= 2 } else { count == 1 }
    });
    let fields_ok = Signal::derive(move || {
        [lsl, usl, target, mean, sigma].iter().all(|field| field.with(|(_, error)| error.is_none()))
            && tolerance.with(|(value, _)| value.is_some())
            && (!intervals.get() || level.with(|(value, _)| value.is_some()))
    });
    let can_submit = Signal::derive(move || columns_ok.get() && size_ok.get() && fields_ok.get() && spec_error.with(Option::is_none));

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
            let level = level.get_untracked().0;
            let confidence = match level {
                Some(level) if intervals.get_untracked() => json!({ "level": level / 100.0, "sides": sides.get_untracked() }),
                _ => json!(null),
            };
            tool.run(json!({
                "layout": layout.get_untracked(),
                "columns": chosen.get_untracked(),
                "subgroup": subgroup,
                "lsl": lsl.get_untracked().0,
                "usl": usl.get_untracked().0,
                "target": target.get_untracked().0,
                "subgroupMethod": subgroup_method.get_untracked(),
                "individualMethod": individual_method.get_untracked(),
                "unbiased": unbiased.get_untracked(),
                "historical": { "mean": mean.get_untracked().0, "sigma": sigma.get_untracked().0 },
                "tolerance": tolerance.get_untracked().0.unwrap_or(6.0),
                "confidence": confidence,
                "zValues": z_values.get_untracked(),
                "tests": if analysis == "summary" { tests.get_untracked() } else { Vec::new() },
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            // A number field (`numberField`): its problem, or `hint`, under it.
            let number_field = move |label: Localized, text: RwSignal<String>, error: Signal<Option<String>>, hint: Option<Localized>| {
                let bad = Signal::derive(move || error.with(Option::is_some));
                let shown = move || error.get().or_else(|| hint.map(|hint| tool.t(hint)().to_owned()));
                text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), Some("decimal"))
            };
            let error_of = |field: Memo<Read>| Signal::derive(move || field.with(|(_, error)| error.clone()));
            // An empty field that must hold something.
            let required = move |field: Memo<Read>, text: RwSignal<String>, problem: Localized| {
                Signal::derive(move || {
                    field
                        .with(|(_, error)| error.clone())
                        .or_else(|| text.with(|text| trim(text).is_empty()).then(|| tool.t(problem)().to_owned()))
                })
            };
            let data = {
                let numeric = numeric.clone();
                move || {
                    if layout.get() == "rows" {
                        return column_list(tool, words(tool, dl::ccRowColumns), numeric.clone(), chosen, None, Signal::stored(false));
                    }
                    let first = Signal::derive(move || chosen.with(|chosen| chosen.first().map_or(-1, |&index| index as i64)));
                    let size_field = move || {
                        (size_mode.get() == "number").then(|| {
                            let hint = move || {
                                let typed = size_text.with(|text| !trim(text).is_empty());
                                Some(if typed && size_number.get().is_none() {
                                    tool.say(dl::ccSizeInvalid, &[("min", "1")])
                                } else {
                                    tool.t(dl::capSubgroupSizeHint)().to_owned()
                                })
                            };
                            text_box(
                                tool,
                                words(tool, dl::ccSubgroupSize),
                                size_text,
                                hint,
                                Signal::stored(false),
                                || "field--nested".to_owned(),
                                Some("numeric"),
                            )
                        })
                    };
                    let column_field = move || {
                        (size_mode.get() == "column").then(|| {
                            let others = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));
                            view! {
                                <div class="field--nested">
                                    {column_choice(
                                        tool,
                                        words(tool, dl::ccIdColumn),
                                        others,
                                        size_column.into(),
                                        move |column| size_column.set(column),
                                        true,
                                        hint(tool, dl::ccIdColumnHint),
                                    )}
                                </div>
                            }
                        })
                    };
                    view! {
                        {column_choice(
                            tool,
                            words(tool, dl::capVariable),
                            Signal::stored(numeric.clone()),
                            first,
                            move |column| chosen.set(if column >= 0 { vec![column as usize] } else { Vec::new() }),
                            true,
                            None,
                        )}
                        <fieldset class="field field--radios">
                            <legend class="field__label">{tool.t(dl::ccSubgroups)}</legend>
                            {radio(tool, "cap-size", "number", dl::ccSubgroupSize, size_mode)}
                            {size_field}
                            {radio(tool, "cap-size", "column", dl::ccSubgroupIds, size_mode)}
                            {column_field}
                        </fieldset>
                    }
                    .into_any()
                }
            };
            let level_fields = move || {
                intervals.get().then(|| {
                    let sides_options = || vec![("two", dl::capTwoSided), ("lower", dl::capLowerBoundField)];
                    view! {
                        <div class="field--nested">
                            {number_field(dl::capLevel, level_text, required(level, level_text, dl::capLevelInvalid), None)}
                            {choice(tool, dl::capSides, sides_options, sides.into(), move |chosen| sides.set(chosen), || None)}
                        </div>
                    }
                })
            };
            let tests_field = (analysis == "summary").then(|| {
                view! {
                    <fieldset class="field field--radios">
                        <legend class="field__label">{tool.t(dl::ccTestsLegend)}</legend>
                        {test_boxes(tool, (1..=8).collect(), tests)}
                        <span class="field__hint">{tool.t(dl::capTestsHint)}</span>
                    </fieldset>
                }
            });
            let lsl_error = Signal::derive(move || lsl.with(|(_, error)| error.clone()).or_else(|| spec_error.get()));
            let subgroup_options = || SUBGROUP_METHODS.iter().map(|&method| (method, sigma_words(method))).collect();
            let individual_options = || INDIVIDUAL_METHODS.iter().map(|&method| (method, individual_words(method))).collect();
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                    <label>
                        <input
                            type="radio"
                            name="cap-layout"
                            prop:checked=move || layout.get() == "column"
                            on:change=move |_| {
                                layout.set("column");
                                chosen.update(|chosen| chosen.truncate(1));
                            }
                        />
                        {tool.t(dl::ccLayoutColumn)}
                    </label>
                    {radio(tool, "cap-layout", "rows", dl::ccLayoutRows, layout)}
                </fieldset>
                {data}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::capSpecsField)}</legend>
                    {number_field(dl::capLslField, lsl_text, lsl_error, Some(dl::capSpecHint))}
                    {number_field(dl::capUslField, usl_text, error_of(usl), Some(dl::capSpecHint))}
                    {number_field(dl::capTargetField, target_text, error_of(target), Some(dl::capTargetHint))}
                </fieldset>
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::capMethods)}</legend>
                    {choice(tool, dl::capSubgroupMethod, subgroup_options, subgroup_method.into(), move |method| subgroup_method.set(method), || None)}
                    {choice(
                        tool,
                        dl::capIndividualMethod,
                        individual_options,
                        individual_method.into(),
                        move |method| individual_method.set(method),
                        || None,
                    )}
                    {boxed(words(tool, dl::capUnbiased), unbiased)}
                </fieldset>
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::capHistoricalField)}</legend>
                    {number_field(dl::ccKnownMean, mean_text, error_of(mean), None)}
                    {number_field(dl::ccKnownSigma, sigma_text, error_of(sigma), Some(dl::capHistoricalHint))}
                </fieldset>
                {number_field(dl::capTolerance, tolerance_text, required(tolerance, tolerance_text, dl::capNumberInvalid), Some(dl::capToleranceHint))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::capAlsoShow)}</legend>
                    {boxed(words(tool, dl::capConfidence), intervals)}
                    {level_fields}
                    {boxed(words(tool, dl::capZValues), z_values)}
                </fieldset>
                {tests_field}
            }
            .into_any()
        }),
    }
}

pub(crate) fn capability_normal(tool: Tool) -> Form {
    capability(tool, "normal")
}

pub(crate) fn capability_summary(tool: Tool) -> Form {
    capability(tool, "summary")
}
