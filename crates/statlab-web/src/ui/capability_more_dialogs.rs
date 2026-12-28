//! Stat › Quality Tools › Capability analysis beyond the normal, and the Box-Cox transformation
//! (P8d): nonnormal capability (a fitted distribution), nonparametric capability (the data's own
//! percentiles), between/within and batch capability (subgroups or batches), binomial and Poisson
//! capability (defectives or defects with each sample's size), and Box-Cox's λ.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{as_i64, initial_columns, number, numeric_columns, other_columns, whole_number, words};
use super::gage_dialogs::{number_box, number_reader};
use super::tools::{Form, Tool, boxed, choice, column_choice, column_list, empty, radio, text_box};

pub(crate) type Read = (Option<f64>, Option<String>);

fn any(_: f64) -> Option<Localized> {
    None
}

pub(crate) fn level_range(value: f64) -> Option<Localized> {
    (!(50.0..=99.99).contains(&value)).then_some(dl::cmdLevelInvalid)
}

fn lambda_range(value: f64) -> Option<Localized> {
    (!(-5.0..=5.0).contains(&value)).then_some(dl::cmdLambdaInvalid)
}

fn positive(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value.is_finite())).then_some(dl::cmdUnitsInvalid)
}

/// The specification limits, with their problems: neither given (when `required`), or out of order.
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    lsl_text: RwSignal<String>,
    usl_text: RwSignal<String>,
    pub lsl: Memo<Read>,
    pub usl: Memo<Read>,
    problem: Memo<Option<String>>,
}

pub(crate) fn limits(tool: Tool, required: bool) -> Limits {
    let lsl_text = tool.start("lsl", String::new());
    let usl_text = tool.start("usl", String::new());
    let lsl = number_reader(tool, lsl_text, any);
    let usl = number_reader(tool, usl_text, any);
    let problem = Memo::new(move |_| {
        let ((lsl, lsl_error), (usl, usl_error)) = (lsl.get(), usl.get());
        if lsl_error.is_some() || usl_error.is_some() {
            return None;
        }
        match (lsl, usl) {
            (None, None) if required => Some(tool.t(dl::capSpecMissing)().to_owned()),
            (Some(lsl), Some(usl)) if lsl >= usl => Some(tool.t(dl::capSpecOrder)().to_owned()),
            _ => None,
        }
    });
    Limits { lsl_text, usl_text, lsl, usl, problem }
}

impl Limits {
    pub fn ok(self) -> bool {
        self.lsl.with(|r| r.1.is_none()) && self.usl.with(|r| r.1.is_none()) && self.problem.with(Option::is_none)
    }

    pub fn view(self, tool: Tool, hint: Localized) -> AnyView {
        let (lsl, usl, problem) = (self.lsl, self.usl, self.problem);
        let lsl_error = Signal::derive(move || lsl.with(|r| r.1.clone()).or_else(|| problem.get()));
        let usl_error = Signal::derive(move || usl.with(|r| r.1.clone()));
        view! {
            <fieldset class="field field--radios">
                <legend class="field__label">{tool.t(dl::capSpecsField)}</legend>
                {number_box(tool, dl::capLslField, self.lsl_text, lsl_error, Some(hint))}
                {number_box(tool, dl::capUslField, self.usl_text, usl_error, Some(hint))}
            </fieldset>
        }
        .into_any()
    }
}

/// One numeric column.
pub(crate) fn one_column(tool: Tool, numeric: &[usize]) -> RwSignal<Vec<usize>> {
    tool.start("columns", initial_columns(numeric, tool).into_iter().take(1).collect::<Vec<usize>>())
}

pub(crate) fn column_field(tool: Tool, label: Localized, numeric: Vec<usize>, chosen: RwSignal<Vec<usize>>) -> AnyView {
    let first = Signal::derive(move || chosen.with(|chosen| chosen.first().map_or(-1, |&index| index as i64)));
    column_choice(
        tool,
        words(tool, label),
        Signal::stored(numeric),
        first,
        move |column| chosen.set(if column >= 0 { vec![column as usize] } else { Vec::new() }),
        true,
        None,
    )
    .into_any()
}

/// Nonnormal capability: one column, the limits, and the distribution to fit.
pub(crate) fn nonnormal(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = one_column(tool, &numeric);
    let spec = limits(tool, true);
    let distribution = tool.start("distribution", "lognormal");
    let can = spec;
    let can_submit = Signal::derive(move || chosen.with(Vec::len) == 1 && can.ok());
    let submit_spec = spec;
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "lsl": submit_spec.lsl.get_untracked().0,
                "usl": submit_spec.usl.get_untracked().0,
                "distribution": distribution.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let options = || {
                vec![
                    ("lognormal", dl::cmdLognormal),
                    ("weibull", dl::cmdWeibull),
                    ("gamma", dl::cmdGamma),
                    ("exponential", dl::cmdExponential),
                    ("smallest-extreme", dl::cmdSmallest),
                    ("largest-extreme", dl::cmdLargest),
                ]
            };
            view! {
                {column_field(tool, dl::cmdVariable, numeric.clone(), chosen)}
                {spec.view(tool, dl::capSpecHint)}
                {choice(tool, dl::cmdDistribution, options, distribution.into(), move |chosen| distribution.set(chosen), move || Some(tool.t(dl::cmdDistributionHint)().to_owned()))}
            }
            .into_any()
        }),
    }
}

/// Nonparametric capability: one column, the limits and the level of the bound on the share outside.
pub(crate) fn nonparametric(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = one_column(tool, &numeric);
    let spec = limits(tool, true);
    let level_text = tool.start_level("confidence");
    let level = number_reader(tool, level_text, level_range);
    let can = spec;
    let can_submit = Signal::derive(move || chosen.with(Vec::len) == 1 && can.ok() && level.with(|r| r.0.is_some()));
    let submit_spec = spec;
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "lsl": submit_spec.lsl.get_untracked().0,
                "usl": submit_spec.usl.get_untracked().0,
                "confidence": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_field(tool, dl::cmdVariable, numeric.clone(), chosen)}
                {spec.view(tool, dl::capSpecHint)}
                {number_box(tool, dl::cmdLevel, level_text, Signal::derive(move || level.with(|r| r.1.clone())), Some(dl::cmdLevelHint))}
            }
            .into_any()
        }),
    }
}

/// The Box-Cox transformation: one column, the limits if any, and the λ to use.
pub(crate) fn box_cox(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = one_column(tool, &numeric);
    let spec = limits(tool, false);
    let lambda_choice = tool.start("lambdaChoice", "rounded");
    let lambda_text = tool.start("lambda", String::new());
    let lambda = number_reader(tool, lambda_text, lambda_range);
    let can = spec;
    let can_submit = Signal::derive(move || {
        chosen.with(Vec::len) == 1 && can.ok() && (lambda_choice.get() != "given" || lambda.with(|r| r.0.is_some()))
    });
    let submit_spec = spec;
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let given = lambda_choice.get_untracked() == "given";
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "lsl": submit_spec.lsl.get_untracked().0,
                "usl": submit_spec.usl.get_untracked().0,
                "lambdaChoice": lambda_choice.get_untracked(),
                "lambda": if given { lambda.get_untracked().0 } else { None },
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let given = move || {
                (lambda_choice.get() == "given").then(|| {
                    view! {
                        <div class="field--nested">
                            {number_box(tool, dl::cmdLambdaValue, lambda_text, Signal::derive(move || lambda.with(|r| r.1.clone())), None)}
                        </div>
                    }
                })
            };
            view! {
                {column_field(tool, dl::cmdVariable, numeric.clone(), chosen)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::cmdLambda)}</legend>
                    {radio(tool, "bc-lambda", "optimal", dl::cmdLambdaOptimal, lambda_choice)}
                    {radio(tool, "bc-lambda", "rounded", dl::cmdLambdaRounded, lambda_choice)}
                    {radio(tool, "bc-lambda", "given", dl::cmdLambdaGiven, lambda_choice)}
                    {given}
                </fieldset>
                {spec.view(tool, dl::cmdSpecOptional)}
            }
            .into_any()
        }),
    }
}

/// Between/within or batch capability: the data in one column with a subgroup size or ID column,
/// or one subgroup a row across columns; the limits; and, for between/within, the estimate within.
fn grouped(tool: Tool, batch: bool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = tool.start("layout", "column");
    let chosen = one_column(tool, &numeric);
    let size_mode = tool.start("subgroup.kind", if batch { "column" } else { "number" });
    let size_text = tool.start("subgroup.value", String::new());
    let size_column = tool.start("subgroup.column", -1);
    let spec = limits(tool, true);
    let method = tool.start("method", "pooled");
    let unbiased = tool.start("unbiased", true);
    let size_number = Memo::new(move |_| size_text.with(|text| whole_number(text, 2.0)));
    let size_ok = Signal::derive(move || {
        layout.get() == "rows" || if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 }
    });
    let columns_ok = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        if layout.get() == "rows" { count >= 2 } else { count == 1 }
    });
    let can = spec;
    let can_submit = Signal::derive(move || columns_ok.get() && size_ok.get() && can.ok());
    let submit_spec = spec;
    let (size_name, layout_name) = if batch { ("bc-size", "bc-layout") } else { ("bw-size", "bw-layout") };
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let column = size_column.get_untracked();
            let subgroup = if size_mode.get_untracked() == "column" && column >= 0 {
                json!({ "kind": "column", "column": column })
            } else {
                json!({ "kind": "number", "value": size_number.get_untracked().unwrap_or(2.0) })
            };
            let mut settings = json!({
                "layout": layout.get_untracked(),
                "columns": chosen.get_untracked(),
                "subgroup": subgroup,
                "lsl": submit_spec.lsl.get_untracked().0,
                "usl": submit_spec.usl.get_untracked().0,
            });
            if !batch {
                settings["method"] = json!(method.get_untracked());
                settings["unbiased"] = json!(unbiased.get_untracked());
            }
            tool.run(settings)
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
                        let label = if batch { dl::cmdBatchColumns } else { dl::ccRowColumns };
                        return column_list(tool, words(tool, label), numeric.clone(), chosen, None, Signal::stored(false)).into_any();
                    }
                    let size_field = move || {
                        (size_mode.get() == "number").then(|| {
                            let hint = move || {
                                let typed = size_text.with(|text| !trim(text).is_empty());
                                (typed && size_number.get().is_none()).then(|| tool.t(dl::cmdSizeTwo)().to_owned())
                            };
                            text_box(
                                tool,
                                words(tool, if batch { dl::cmdBatchSize } else { dl::ccSubgroupSize }),
                                size_text,
                                hint,
                                Signal::stored(false),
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
                            <legend class="field__label">{tool.t(if batch { dl::cmdBatches } else { dl::cmdSubgroupsBw })}</legend>
                            {radio(tool, size_name, "number", if batch { dl::cmdBatchSize } else { dl::ccSubgroupSize }, size_mode)}
                            {size_field}
                            {radio(tool, size_name, "column", if batch { dl::cmdBatchIds } else { dl::ccSubgroupIds }, size_mode)}
                            {id_field}
                        </fieldset>
                    }
                    .into_any()
                }
            };
            let methods = (!batch).then(|| {
                let options = || vec![("pooled", dl::cmdPooled), ("rbar", dl::cmdRbar), ("sbar", dl::cmdSbar)];
                view! {
                    {choice(tool, dl::cmdMethod, options, method.into(), move |chosen| method.set(chosen), || None)}
                    {boxed(words(tool, dl::capUnbiased), unbiased)}
                }
            });
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                    <label>
                        <input
                            type="radio"
                            name=layout_name
                            prop:checked=move || layout.get() == "column"
                            on:change=move |_| {
                                layout.set("column");
                                chosen.update(|chosen| chosen.truncate(1));
                            }
                        />
                        {tool.t(dl::ccLayoutColumn)}
                    </label>
                    {radio(tool, layout_name, "rows", dl::ccLayoutRows, layout)}
                </fieldset>
                {data}
                {spec.view(tool, dl::capSpecHint)}
                {methods}
            }
            .into_any()
        }),
    }
}

pub(crate) fn between_within(tool: Tool) -> Form {
    grouped(tool, false)
}

pub(crate) fn batch(tool: Tool) -> Form {
    grouped(tool, true)
}

/// Binomial or Poisson capability: the counts, each sample's size (a number or a column), the
/// confidence level and, for Poisson, the opportunities for a defect on each unit.
fn rates(tool: Tool, poisson: bool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = one_column(tool, &numeric);
    let size_mode = tool.start("size.kind", "column");
    let size_text = tool.start("size.value", String::new());
    let size_column = tool.start("size.column", -1);
    let level_text = tool.start_level("confidence");
    let level = number_reader(tool, level_text, level_range);
    let opportunities_text = tool.start("opportunities", String::new());
    let opportunities = number_reader(tool, opportunities_text, positive);
    let size_value = Memo::new(move |_| {
        size_text.with(|text| if poisson { number(tool, text).filter(|v| *v > 0.0 && v.is_finite()) } else { whole_number(text, 1.0) })
    });
    let size_ok = Signal::derive(move || {
        if size_mode.get() == "number" {
            size_value.get().is_some()
        } else {
            let column = size_column.get();
            column >= 0 && chosen.with(|chosen| chosen.first().is_none_or(|&first| first as i64 != column))
        }
    });
    let can_submit = Signal::derive(move || {
        chosen.with(Vec::len) == 1 && size_ok.get() && level.with(|r| r.0.is_some()) && opportunities.with(|r| r.1.is_none())
    });
    let size_name = if poisson { "pc-size" } else { "bn-size" };
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let column = size_column.get_untracked();
            let size = if size_mode.get_untracked() == "column" && column >= 0 {
                json!({ "kind": "column", "column": column })
            } else {
                json!({ "kind": "number", "value": size_value.get_untracked().unwrap_or(1.0) })
            };
            let mut settings = json!({
                "columns": chosen.get_untracked(),
                "size": size,
                "confidence": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            });
            if poisson {
                settings["opportunities"] = json!(opportunities.get_untracked().0);
            }
            tool.run(settings)
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let size_label = if poisson { dl::cmdUnits } else { dl::cmdSampleSize };
            let size_field = move || {
                (size_mode.get() == "number").then(|| {
                    let hint = move || {
                        let typed = size_text.with(|text| !trim(text).is_empty());
                        (typed && size_value.get().is_none())
                            .then(|| tool.t(if poisson { dl::cmdUnitsInvalid } else { dl::cmdSizeInvalid })().to_owned())
                    };
                    text_box(
                        tool,
                        words(tool, size_label),
                        size_text,
                        hint,
                        Signal::stored(false),
                        || "field--nested".to_owned(),
                        Some("decimal"),
                    )
                })
            };
            let numeric_others = numeric.clone();
            let column_field_view = move || {
                (size_mode.get() == "column").then(|| {
                    let numeric = numeric_others.clone();
                    let others = Signal::derive(move || {
                        let first = chosen.with(|chosen| chosen.first().copied());
                        numeric.iter().copied().filter(|&c| Some(c) != first).collect::<Vec<usize>>()
                    });
                    view! {
                        <div class="field--nested">
                            {column_choice(tool, words(tool, dl::cmdSizeColumnLabel), others, size_column.into(), move |column| size_column.set(column), true, None)}
                        </div>
                    }
                })
            };
            let opportunities_field = poisson.then(|| {
                number_box(
                    tool,
                    dl::cmdOpportunities,
                    opportunities_text,
                    Signal::derive(move || opportunities.with(|r| r.1.clone())),
                    Some(dl::cmdOpportunitiesHint),
                )
            });
            view! {
                {column_field(tool, if poisson { dl::cmdDefects } else { dl::cmdDefectives }, numeric.clone(), chosen)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(size_label)}</legend>
                    {radio(tool, size_name, "column", dl::cmdSizeColumn, size_mode)}
                    {column_field_view}
                    {radio(tool, size_name, "number", dl::cmdSizeConstant, size_mode)}
                    {size_field}
                </fieldset>
                {number_box(tool, dl::cmdLevel, level_text, Signal::derive(move || level.with(|r| r.1.clone())), Some(dl::cmdLevelRateHint))}
                {opportunities_field}
            }
            .into_any()
        }),
    }
}

pub(crate) fn binomial(tool: Tool) -> Form {
    rates(tool, false)
}

pub(crate) fn poisson(tool: Tool) -> Form {
    rates(tool, true)
}
