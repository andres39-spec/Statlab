//! Stat › Control Charts, a translation of v1's `src/analyses/ControlChartDialogs.tsx`: one dialog
//! for the twelve charts, showing the fields each one needs.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value as Json, json};
use statlab_data::js::is_space;
use statlab_data::parse::parse_number;
use statlab_data::regional::{Decimal, Regional};
use statlab_data::settings::SIGMA_METHODS;
use statlab_data::worksheet::{ColumnType, Worksheet};
use statlab_report::i18n::{Localized, dialogs as dl, strings as ui};
use statlab_report::scripts::control_charts::{family_of, panels};
use statlab_report::scripts::control_data::{SubgroupSpec, column_subgroups, row_subgroups, stages_of};

use super::analyses::{as_i64, initial_columns, number, numeric_columns, other_columns, whole_number, words};
use super::tools::{Form, Tool, choice, column_choice, column_list, empty, marked, radio, text_box};

/// `TEST_TEXT`.
pub(crate) fn test_text(test: u8) -> Localized {
    [ui::ccTest1, ui::ccTest2, ui::ccTest3, ui::ccTest4, ui::ccTest5, ui::ccTest6, ui::ccTest7, ui::ccTest8]
        [usize::from(test.clamp(1, 8)) - 1]
}

/// `SIGMA_TEXT` (and the capability dialogs' `SUBGROUP_TEXT`).
pub(crate) fn sigma_words(method: &str) -> Localized {
    match method {
        "rbar" => dl::ccSigmaRbar,
        "sbar" => dl::ccSigmaSbar,
        _ => dl::ccSigmaPooled,
    }
}

/// The usual estimate for each subgroup chart: ranges for range charts, standard deviations for S
/// charts, pooled for the Xbar chart alone (`defaultSigma`).
fn default_sigma(kind: &str) -> &'static str {
    match kind {
        "xbar-r" | "r" => "rbar",
        "xbar-s" | "s" => "sbar",
        _ => "pooled",
    }
}

/// The tests each statistic can run (`testsFor`).
fn tests_for(statistic: &str) -> &'static [u8] {
    if statistic == "xbar" || statistic == "i" { &[1, 2, 3, 4, 5, 6, 7, 8] } else { &[1, 2, 3, 4] }
}

/// Tests chosen when a dialog opens (`DEFAULT_TESTS`).
pub(crate) const DEFAULT_TESTS: [u8; 1] = [1];

/// Known values typed into a field: numbers, or `*` to estimate, apart by spaces or semicolons
/// (and commas where the decimal mark is a point); none when one cannot be read (`parseKnown`).
fn parse_known(text: &str, regional: Regional) -> Option<Vec<Option<f64>>> {
    let comma = regional.decimal == Decimal::Comma;
    let apart = |c: char| is_space(c) || c == ';' || (!comma && c == ',');
    let mut values = Vec::new();
    for token in text.split(apart).filter(|token| !token.is_empty()) {
        if token == "*" {
            values.push(None);
            continue;
        }
        values.push(Some(parse_number(token, regional.decimal)?));
    }
    Some(values)
}

/// How many stages the chart has, as the known values must match (`stageCount`).
fn stage_count(
    worksheet: &Worksheet,
    kind: &str,
    columns: &[usize],
    layout: &str,
    subgroup: SubgroupSpec,
    stage: i64,
    regional: Regional,
) -> usize {
    if stage < 0 || columns.is_empty() {
        return 1;
    }
    let first_rows: Vec<usize> = if family_of(kind) != "subgroups" {
        (1..=worksheet.columns.get(columns[0]).map_or(0, |column| column.values.len())).collect()
    } else {
        let data =
            if layout == "rows" { row_subgroups(worksheet, columns) } else { column_subgroups(worksheet, columns[0], subgroup, regional) };
        data.rows.iter().map(|[first, _]| *first).collect()
    };
    stages_of(worksheet, Some(stage as usize), &first_rows, regional).len().max(1)
}

/// The tests for special causes as check boxes, `Test 1: 1 point more than 3 standard deviations
/// from the center line`.
pub(crate) fn test_boxes(tool: Tool, available: Vec<u8>, tests: RwSignal<Vec<u8>>) -> impl IntoView {
    available
        .into_iter()
        .map(|test| {
            let words = move || format!("{}: {}", tool.say(ui::ccTestNumber, &[("test", &test.to_string())]), tool.t(test_text(test))());
            view! {
                <label>
                    <input
                        type="checkbox"
                        prop:checked=move || tests.with(|tests| tests.contains(&test))
                        on:change=move |event| {
                            let on = event_target_checked(&event);
                            tests.update(|tests| {
                                tests.retain(|other| *other != test);
                                if on {
                                    tests.push(test);
                                    tests.sort_unstable();
                                }
                            });
                        }
                    />
                    {words}
                </label>
            }
        })
        .collect_view()
}

/// A known value's field (`textField`): its problem, or `hint`, under it.
fn known_field(tool: Tool, label: Localized, text: RwSignal<String>, error: Signal<Option<String>>, hint: Localized) -> AnyView {
    let bad = Signal::derive(move || error.with(Option::is_some));
    text_box(
        tool,
        words(tool, label),
        text,
        move || Some(error.get().unwrap_or_else(|| tool.t(hint)().to_owned())),
        bad,
        marked(false, bad),
        Some("decimal"),
    )
}

/// The known values of one field, or the reason they cannot be used.
type Known = (Vec<Option<f64>>, Option<String>);

fn control_chart(tool: Tool, kind: &'static str) -> Form {
    let regional = tool.regional;
    let family = family_of(kind);
    let subgroups = family == "subgroups";
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = RwSignal::new("column");
    let chosen = RwSignal::new(initial_columns(&numeric, tool));
    let size_mode = RwSignal::new("number");
    let size_text = RwSignal::new(String::new());
    let size_column = RwSignal::new(-1);
    let stage = RwSignal::new(-1);
    let sigma = RwSignal::new(default_sigma(kind));
    let mean_text = RwSignal::new(String::new());
    let sigma_text = RwSignal::new(String::new());
    let mut available: Vec<u8> = panels(kind).iter().flat_map(|panel| tests_for(panel).iter().copied()).collect();
    available.sort_unstable();
    available.dedup();
    let tests = RwSignal::new(DEFAULT_TESTS.iter().copied().filter(|test| available.contains(test)).collect::<Vec<u8>>());

    let panel_list = panels(kind);
    let takes_mean = panel_list.iter().any(|panel| !matches!(*panel, "r" | "s" | "mr"));
    let takes_sigma = family != "attributes";
    let needs_sizes = Memo::new(move |_| if subgroups { layout.get() == "column" } else { matches!(kind, "p" | "np" | "u") });
    let others = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));

    // The subgroup size: at least 2 values for a subgroup chart; a positive number for P, NP and U.
    let size_number = Memo::new(move |_| {
        size_text.with(|text| {
            if subgroups {
                whole_number(text, 2.0)
            } else if kind == "u" {
                number(tool, text).filter(|value| *value > 0.0)
            } else {
                whole_number(text, 1.0)
            }
        })
    });
    let size_ok = Signal::derive(move || {
        !needs_sizes.get() || if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 }
    });
    let subgroup = Memo::new(move |_| {
        if size_mode.get() == "column" && size_column.get() >= 0 {
            SubgroupSpec::Column(size_column.get() as usize)
        } else {
            SubgroupSpec::Number(size_number.get().unwrap_or(1.0))
        }
    });
    let stages = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        chosen.with(|columns| stage_count(worksheet, kind, columns, layout.get(), subgroup.get(), stage.get(), regional))
    });

    // A known-values field's values, or the reason they cannot be used.
    let known = move |text: &str, check: &dyn Fn(f64) -> Option<Localized>| -> Known {
        let lang = tool.lang.get();
        let Some(values) = parse_known(text, regional) else {
            return (Vec::new(), Some(dl::ccKnownInvalid.get(lang).to_owned()));
        };
        let stages = stages.get();
        if values.len() > 1 && values.len() != stages {
            return (Vec::new(), Some(tool.say(dl::ccKnownStages, &[("count", &stages.to_string())])));
        }
        for value in values.iter().flatten() {
            if let Some(problem) = check(*value) {
                return (Vec::new(), Some(problem.get(lang).to_owned()));
            }
        }
        (values, None)
    };
    let mean = Memo::new(move |_| {
        let check = |value: f64| {
            if matches!(kind, "p" | "np") {
                (!(value > 0.0 && value < 1.0)).then_some(dl::ccKnownRange)
            } else {
                (family == "attributes" && value <= 0.0).then_some(dl::ccKnownPositive)
            }
        };
        mean_text.with(|text| known(text, &check))
    });
    let sd = Memo::new(move |_| sigma_text.with(|text| known(text, &|value: f64| (value <= 0.0).then_some(dl::ccKnownPositive))));
    let columns_ok = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        if layout.get() == "rows" && subgroups { count >= 2 } else { count > 0 }
    });
    let all_available = available.clone();
    let can_submit = Signal::derive(move || {
        columns_ok.get()
            && size_ok.get()
            && mean.with(|(_, error)| error.is_none())
            && sd.with(|(_, error)| error.is_none())
            && tests.with(|tests| tests.iter().all(|test| all_available.contains(test)))
    });

    let mean_label = match kind {
        "p" | "np" => dl::ccKnownProportion,
        "c" => dl::ccKnownCount,
        "u" => dl::ccKnownCountU,
        _ => dl::ccKnownMean,
    };
    let variables_label = move || {
        let text = if family == "attributes" {
            if matches!(kind, "p" | "np") { dl::ccDefectives } else { dl::ccDefects }
        } else if layout.get() == "rows" && subgroups {
            dl::ccRowColumns
        } else {
            dl::analysisVariables
        };
        tool.t(text)().to_owned()
    };

    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let subgroup = match subgroup.get_untracked() {
                SubgroupSpec::Column(column) => json!({ "kind": "column", "column": column }),
                SubgroupSpec::Number(value) => json!({ "kind": "number", "value": value }),
            };
            let values = |known: Known| -> Json { json!(known.0) };
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "layout": layout.get_untracked(),
                "subgroup": subgroup,
                "stage": stage.get_untracked(),
                "tests": tests.get_untracked(),
                "sigma": sigma.get_untracked(),
                "historical": {
                    "mean": if takes_mean { values(mean.get_untracked()) } else { json!([]) },
                    "sigma": if takes_sigma { values(sd.get_untracked()) } else { json!([]) },
                },
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let layout_field = subgroups.then(|| {
                view! {
                    <fieldset class="field field--radios">
                        <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                        {radio(tool, "cc-layout", "column", dl::ccLayoutColumn, layout)}
                        {radio(tool, "cc-layout", "rows", dl::ccLayoutRows, layout)}
                    </fieldset>
                }
            });
            let sizes = move || {
                needs_sizes.get().then(|| {
                    let size_field = move || {
                        (size_mode.get() == "number").then(|| {
                            let label = if subgroups { dl::ccSubgroupSize } else { dl::ccSizes };
                            let hint = move || {
                                if size_text.with(|text| !statlab_data::js::trim(text).is_empty()) && size_number.get().is_none() {
                                    return Some(tool.say(dl::ccSizeInvalid, &[("min", if subgroups { "2" } else { "1" })]));
                                }
                                let text = if subgroups {
                                    dl::ccSubgroupSizeHint
                                } else if kind == "u" {
                                    dl::ccSizesUHint
                                } else {
                                    dl::ccSizes
                                };
                                Some(tool.t(text)().to_owned())
                            };
                            text_box(tool, words(tool, label), size_text, hint, Signal::stored(false), || "field--nested".to_owned(), Some("numeric"))
                        })
                    };
                    let column_field = move || {
                        (size_mode.get() == "column").then(|| {
                            let columns = Signal::derive(move || {
                                let others = others.get();
                                if subgroups {
                                    return others;
                                }
                                let sheet = tool.worksheet();
                                others
                                    .into_iter()
                                    .filter(|&index| sheet.worksheet.columns.get(index).is_some_and(|column| column.kind == ColumnType::Numeric))
                                    .collect()
                            });
                            let hint: Option<Box<dyn Fn() -> String + Send + Sync>> = if subgroups {
                                Some(Box::new(words(tool, dl::ccIdColumnHint)))
                            } else if kind == "u" {
                                Some(Box::new(words(tool, dl::ccSizesUHint)))
                            } else {
                                None
                            };
                            let label = if subgroups { dl::ccIdColumn } else { dl::ccSizes };
                            view! {
                                <div class="field--nested">
                                    {column_choice(tool, words(tool, label), columns, size_column.into(), move |column| size_column.set(column), true, hint)}
                                </div>
                            }
                        })
                    };
                    view! {
                        <fieldset class="field field--radios">
                            <legend class="field__label">{tool.t(if subgroups { dl::ccSubgroups } else { dl::ccSizes })}</legend>
                            {radio(tool, "cc-size", "number", if subgroups { dl::ccSubgroupSize } else { dl::ccSizesSame }, size_mode)}
                            {size_field}
                            {radio(tool, "cc-size", "column", if subgroups { dl::ccSubgroupIds } else { dl::ccSizesColumn }, size_mode)}
                            {column_field}
                        </fieldset>
                    }
                })
            };
            let sigma_field = subgroups.then(|| {
                let options = || SIGMA_METHODS.iter().map(|&method| (method, sigma_words(method))).collect();
                choice(tool, dl::ccSigmaMethod, options, sigma.into(), move |method| sigma.set(method), || None)
            });
            let error_of = move |known: Memo<Known>, text: RwSignal<String>| {
                Signal::derive(move || {
                    if text.with(|text| statlab_data::js::trim(text).is_empty()) { None } else { known.with(|(_, error)| error.clone()) }
                })
            };
            let tests_hint = (available.len() > 4 && panel_list.len() > 1).then(|| {
                let hint = if subgroups { dl::ccTestsSubgroupHint } else { dl::ccTestsIndividualsHint };
                view! { <span class="field__hint">{tool.t(hint)}</span> }
            });
            view! {
                {layout_field}
                {column_list(tool, variables_label, numeric, chosen, None, Signal::stored(false))}
                {sizes}
                {sigma_field}
                {column_choice(
                    tool,
                    words(tool, dl::ccStages),
                    others,
                    stage.into(),
                    move |column| stage.set(column),
                    true,
                    Some(Box::new(words(tool, dl::ccStagesHint))),
                )}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccKnown)}</legend>
                    {takes_mean.then(|| known_field(tool, mean_label, mean_text, error_of(mean, mean_text), dl::ccKnownHint))}
                    {takes_sigma.then(|| known_field(tool, dl::ccKnownSigma, sigma_text, error_of(sd, sigma_text), dl::ccKnownHint))}
                </fieldset>
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccTestsLegend)}</legend>
                    {test_boxes(tool, available.clone(), tests)}
                    {tests_hint}
                </fieldset>
            }
            .into_any()
        }),
    }
}

pub(crate) fn xbar_r(tool: Tool) -> Form {
    control_chart(tool, "xbar-r")
}
pub(crate) fn xbar_s(tool: Tool) -> Form {
    control_chart(tool, "xbar-s")
}
pub(crate) fn xbar(tool: Tool) -> Form {
    control_chart(tool, "xbar")
}
pub(crate) fn r(tool: Tool) -> Form {
    control_chart(tool, "r")
}
pub(crate) fn s(tool: Tool) -> Form {
    control_chart(tool, "s")
}
pub(crate) fn i_mr(tool: Tool) -> Form {
    control_chart(tool, "i-mr")
}
pub(crate) fn i(tool: Tool) -> Form {
    control_chart(tool, "i")
}
pub(crate) fn mr(tool: Tool) -> Form {
    control_chart(tool, "mr")
}
pub(crate) fn p(tool: Tool) -> Form {
    control_chart(tool, "p")
}
pub(crate) fn np(tool: Tool) -> Form {
    control_chart(tool, "np")
}
pub(crate) fn c(tool: Tool) -> Form {
    control_chart(tool, "c")
}
pub(crate) fn u(tool: Tool) -> Form {
    control_chart(tool, "u")
}
