//! Stat › Control Charts: the Laney P′ and U′, Z-MR, I-MR-R/S and zone chart dialogs (P8b).
//! Laney's charts take a column of counts with sizes (a number or a column) and p̄ or ū and σ_z if
//! known; the Z-MR chart a column of values with a part column, optional columns of known means and
//! standard deviations and how σ is estimated; the I-MR-R/S and zone charts one column in subgroups
//! or a subgroup per row, the zone chart with μ, σ, its four zone scores and whether a signal
//! starts the score afresh. Each takes the tests for special causes its charts apply.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::worksheet::ColumnType;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{as_i64, initial_columns, number, numeric_columns, other_columns, whole_number, words};
use super::control_dialogs::{sigma_words, test_boxes};
use super::gage_dialogs::{number_box, number_reader};
use super::tools::{Form, Tool, check, choice, column_choice, column_list, empty, radio, text_box};

const METHODS: [&str; 3] = ["rbar", "sbar", "pooled"];

fn positive(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value.is_finite())).then_some(dl::twdPositive)
}

fn proportion(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value < 1.0)).then_some(dl::ccKnownRange)
}

fn any(_: f64) -> Option<Localized> {
    None
}

/// The tests for special causes as a group of check boxes.
fn tests_field(tool: Tool, available: Vec<u8>, tests: RwSignal<Vec<u8>>, hint: Option<Localized>) -> AnyView {
    view! {
        <fieldset class="field field--radios">
            <legend class="field__label">{tool.t(dl::ccTestsLegend)}</legend>
            {test_boxes(tool, available, tests)}
            {hint.map(|hint| view! { <span class="field__hint">{tool.t(hint)}</span> })}
        </fieldset>
    }
    .into_any()
}

/// Laney's P′ or U′ chart.
fn laney(tool: Tool, chart: &'static str) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let laney_p = chart == "laney-p";
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let size_mode = tool.start("subgroup.kind", "number");
    let size_text = tool.start("subgroup.value", String::new());
    let size_column = tool.start("subgroup.column", -1);
    let rate_text = tool.start("mean", String::new());
    let sigma_text = tool.start("sigma", String::new());
    let tests = tool.start("tests", tool.usual_tests(&[1, 2, 3, 4, 5, 6, 7, 8]));
    let rate = number_reader(tool, rate_text, if laney_p { proportion } else { positive });
    let sigma = number_reader(tool, sigma_text, positive);
    let others = Signal::derive(move || {
        let sheet = tool.worksheet();
        other_columns(tool, &as_i64(&chosen.get()))
            .into_iter()
            .filter(|&index| sheet.worksheet.columns.get(index).is_some_and(|column| column.kind == ColumnType::Numeric))
            .collect::<Vec<usize>>()
    });
    let size_number = Memo::new(move |_| size_text.with(|text| number(tool, text).filter(|x| *x > 0.0 && x.is_finite())));
    let can_submit = Signal::derive(move || {
        chosen.with(Vec::len) == 1
            && (if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 })
            && rate.with(|(_, error)| error.is_none())
            && sigma.with(|(_, error)| error.is_none())
            && tests.with(|tests| tests.iter().all(|test| *test <= 4))
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let subgroup = match (size_mode.get_untracked(), size_column.get_untracked()) {
                ("column", column) if column >= 0 => json!({ "kind": "column", "column": column }),
                _ => json!({ "kind": "number", "value": size_number.get_untracked().unwrap_or(1.0) }),
            };
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "subgroup": subgroup,
                "tests": tests.get_untracked(),
                "mean": rate.get_untracked().0,
                "sigma": sigma.get_untracked().0,
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let size_field = move || {
                (size_mode.get() == "number").then(|| {
                    let hint = move || {
                        if size_text.with(|text| !statlab_data::js::trim(text).is_empty()) && size_number.get().is_none() {
                            return Some(tool.t(dl::twdPositive)().to_owned());
                        }
                        Some(tool.t(if laney_p { dl::ccSizes } else { dl::ccSizesUHint })().to_owned())
                    };
                    text_box(
                        tool,
                        words(tool, dl::ccSizes),
                        size_text,
                        hint,
                        Signal::stored(false),
                        || "field--nested".to_owned(),
                        Some("decimal"),
                    )
                })
            };
            let column_field = move || {
                (size_mode.get() == "column").then(|| {
                    let hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                        if laney_p { None } else { Some(Box::new(words(tool, dl::ccSizesUHint))) };
                    view! {
                        <div class="field--nested">
                            {column_choice(tool, words(tool, dl::ccSizes), others, size_column.into(), move |column| size_column.set(column), true, hint)}
                        </div>
                    }
                })
            };
            view! {
                {column_list(tool, words(tool, if laney_p { dl::ccDefectives } else { dl::ccDefects }), numeric.clone(), chosen, None, Signal::stored(false))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccSizes)}</legend>
                    {radio(tool, "sp-size", "number", dl::ccSizesSame, size_mode)}
                    {size_field}
                    {radio(tool, "sp-size", "column", dl::ccSizesColumn, size_mode)}
                    {column_field}
                </fieldset>
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccKnown)}</legend>
                    {number_box(tool, if laney_p { dl::ccKnownProportion } else { dl::ccKnownCountU }, rate_text, Signal::derive(move || rate.with(|(_, error)| error.clone())), Some(dl::twdTargetHint))}
                    {number_box(tool, dl::spdSigmaZ, sigma_text, Signal::derive(move || sigma.with(|(_, error)| error.clone())), Some(dl::spdSigmaZHint))}
                </fieldset>
                {tests_field(tool, vec![1, 2, 3, 4], tests, None)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn laney_p(tool: Tool) -> Form {
    laney(tool, "laney-p")
}

pub(crate) fn laney_u(tool: Tool) -> Form {
    laney(tool, "laney-u")
}

/// The Z-MR chart: values by part, short runs of each.
pub(crate) fn z_mr(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let part = tool.start("part", -1);
    let means = tool.start("means", -1);
    let sigmas = tool.start("sigmas", -1);
    let by = tool.start("sigmaBy", "constant");
    let tests = tool.start("tests", tool.usual_tests(&[1, 2, 3, 4, 5, 6, 7, 8]));
    let others = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));
    let numeric_others = Signal::derive(move || {
        let sheet = tool.worksheet();
        others
            .get()
            .into_iter()
            .filter(|&index| sheet.worksheet.columns.get(index).is_some_and(|column| column.kind == ColumnType::Numeric))
            .collect::<Vec<usize>>()
    });
    let can_submit = Signal::derive(move || {
        chosen.with(Vec::len) == 1 && part.get() >= 0 && (by.get() != "relative" || (means.get() < 0 && sigmas.get() < 0))
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "part": part.get_untracked(),
                "means": means.get_untracked(),
                "sigmas": sigmas.get_untracked(),
                "sigmaBy": by.get_untracked(),
                "tests": tests.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let options = || {
                vec![("constant", dl::spdByConstant), ("relative", dl::spdByRelative), ("parts", dl::spdByParts), ("runs", dl::spdByRuns)]
            };
            let by_hint = move || {
                (by.get() == "relative" && (means.get() >= 0 || sigmas.get() >= 0)).then(|| tool.t(dl::spdRelativeKnown)().to_owned())
            };
            view! {
                {column_list(tool, words(tool, dl::twdColumn), numeric.clone(), chosen, None, Signal::stored(false))}
                {column_choice(tool, words(tool, dl::spdPart), others, part.into(), move |column| part.set(column), false, Some(Box::new(words(tool, dl::spdPartHint))))}
                {choice(tool, dl::spdSigmaBy, options, by.into(), move |chosen| by.set(chosen), by_hint)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccKnown)}</legend>
                    {column_choice(tool, words(tool, dl::spdMeans), numeric_others, means.into(), move |column| means.set(column), true, Some(Box::new(words(tool, dl::spdKnownHint))))}
                    {column_choice(tool, words(tool, dl::spdSigmas), numeric_others, sigmas.into(), move |column| sigmas.set(column), true, Some(Box::new(words(tool, dl::spdKnownHint))))}
                </fieldset>
                {tests_field(tool, (1..=8).collect(), tests, Some(dl::spdZmrTestsHint))}
            }
            .into_any()
        }),
    }
}

/// The I-MR-R/S chart or the zone chart: one column in subgroups or a subgroup per row.
fn subgroups(tool: Tool, chart: &'static str) -> Form {
    let zone = chart == "zone";
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = tool.start("layout", "column");
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let size_mode = tool.start("subgroup.kind", "number");
    let size_text = tool.start("subgroup.value", if zone { "1".to_owned() } else { String::new() });
    let size_column = tool.start("subgroup.column", -1);
    let method = tool.start("sigmaMethod", if zone { "pooled" } else { "rbar" });
    let within = tool.start("within", "r");
    let mean_text = tool.start("mean", String::new());
    let sigma_text = tool.start("sigma", String::new());
    let weights_text = tool.start("weights", "0; 2; 4; 8".to_owned());
    let reset = tool.start("reset", true);
    let tests = tool.start("tests", tool.usual_tests(&[1, 2, 3, 4, 5, 6, 7, 8]));
    let mean = number_reader(tool, mean_text, any);
    let sigma = number_reader(tool, sigma_text, positive);
    let weights = Memo::new(move |_| {
        weights_text.with(|text| {
            let values: Option<Vec<f64>> = text
                .split(|c: char| c == ';' || c.is_whitespace())
                .filter(|part| !part.is_empty())
                .map(|part| number(tool, part))
                .collect();
            values.filter(|w| w.len() == 4 && w.windows(2).all(|pair| pair[0] <= pair[1]) && w[0] >= 0.0 && w[3] > 0.0 && w[3] <= 1000.0)
        })
    });
    let min_size = if zone { 1.0 } else { 2.0 };
    let others = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));
    let size_number = Memo::new(move |_| size_text.with(|text| whole_number(text, min_size)));
    let can_submit = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        let columns_ok = if layout.get() == "rows" { count >= 2 } else { count == 1 };
        let size_ok =
            layout.get() == "rows" || if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 };
        columns_ok
            && size_ok
            && (!zone || (mean.with(|(_, error)| error.is_none()) && sigma.with(|(_, error)| error.is_none()) && weights.get().is_some()))
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let subgroup = match (size_mode.get_untracked(), size_column.get_untracked()) {
                ("column", column) if column >= 0 => json!({ "kind": "column", "column": column }),
                _ => json!({ "kind": "number", "value": size_number.get_untracked().unwrap_or(min_size) }),
            };
            let mut settings = json!({
                "columns": chosen.get_untracked(),
                "layout": layout.get_untracked(),
                "subgroup": subgroup,
                "sigmaMethod": method.get_untracked(),
            });
            if zone {
                settings["mean"] = json!(mean.get_untracked().0);
                settings["sigma"] = json!(sigma.get_untracked().0);
                settings["weights"] = json!(weights.get_untracked().unwrap_or_else(|| vec![0.0, 2.0, 4.0, 8.0]));
                settings["reset"] = json!(reset.get_untracked());
            } else {
                settings["within"] = json!(within.get_untracked());
                settings["tests"] = json!(tests.get_untracked());
            }
            tool.run(settings)
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let variables_label = move || tool.t(if layout.get() == "rows" { dl::ccRowColumns } else { dl::twdColumn })().to_owned();
            let sizes = move || {
                (layout.get() == "column").then(|| {
                    let size_field = move || {
                        (size_mode.get() == "number").then(|| {
                            let hint = move || {
                                if size_text.with(|text| !statlab_data::js::trim(text).is_empty()) && size_number.get().is_none() {
                                    return Some(tool.say(dl::ccSizeInvalid, &[("min", if zone { "1" } else { "2" })]));
                                }
                                Some(tool.t(if zone { dl::twdSizeHint } else { dl::ccSubgroupSizeHint })().to_owned())
                            };
                            text_box(tool, words(tool, dl::ccSubgroupSize), size_text, hint, Signal::stored(false), || "field--nested".to_owned(), Some("numeric"))
                        })
                    };
                    let column_field = move || {
                        (size_mode.get() == "column").then(|| {
                            view! {
                                <div class="field--nested">
                                    {column_choice(tool, words(tool, dl::ccIdColumn), others, size_column.into(), move |column| size_column.set(column), true, Some(Box::new(words(tool, dl::ccIdColumnHint))))}
                                </div>
                            }
                        })
                    };
                    view! {
                        <fieldset class="field field--radios">
                            <legend class="field__label">{tool.t(dl::ccSubgroups)}</legend>
                            {radio(tool, "sp-size", "number", dl::ccSubgroupSize, size_mode)}
                            {size_field}
                            {radio(tool, "sp-size", "column", dl::ccSubgroupIds, size_mode)}
                            {column_field}
                        </fieldset>
                    }
                })
            };
            let methods = || METHODS.iter().map(|&method| (method, sigma_words(method))).collect();
            let own = if zone {
                let weights_hint = move || {
                    if weights.get().is_none() {
                        return Some(tool.t(dl::spdWeightsInvalid)().to_owned());
                    }
                    Some(tool.t(dl::spdWeightsHint)().to_owned())
                };
                let bad = Signal::derive(move || weights.get().is_none());
                view! {
                    <fieldset class="field field--radios">
                        <legend class="field__label">{tool.t(dl::ccKnown)}</legend>
                        {number_box(tool, dl::spdMean, mean_text, Signal::derive(move || mean.with(|(_, error)| error.clone())), Some(dl::twdTargetHint))}
                        {number_box(tool, dl::twdSigma, sigma_text, Signal::derive(move || sigma.with(|(_, error)| error.clone())), Some(dl::twdSigmaHint))}
                    </fieldset>
                    {choice(tool, dl::ccSigmaMethod, methods, method.into(), move |chosen| method.set(chosen), move || Some(tool.t(dl::twdMethodHint)().to_owned()))}
                    {text_box(tool, words(tool, dl::spdWeights), weights_text, weights_hint, bad, String::new, Some("decimal"))}
                    {check(tool, dl::spdReset, reset)}
                }
                .into_any()
            } else {
                let options = || vec![("r", dl::spdWithinR), ("s", dl::spdWithinS)];
                view! {
                    {choice(tool, dl::ccSigmaMethod, methods, method.into(), move |chosen| method.set(chosen), || None)}
                    {choice(tool, dl::spdWithin, options, within.into(), move |chosen| within.set(chosen), || None)}
                    {tests_field(tool, (1..=8).collect(), tests, Some(dl::spdBwTestsHint))}
                }
                .into_any()
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                    {radio(tool, "sp-layout", "column", dl::ccLayoutColumn, layout)}
                    {radio(tool, "sp-layout", "rows", dl::ccLayoutRows, layout)}
                </fieldset>
                {column_list(tool, variables_label, numeric.clone(), chosen, None, Signal::stored(false))}
                {sizes}
                {own}
            }
            .into_any()
        }),
    }
}

pub(crate) fn i_mr_r_s(tool: Tool) -> Form {
    subgroups(tool, "i-mr-r-s")
}

pub(crate) fn zone(tool: Tool) -> Form {
    subgroups(tool, "zone")
}
