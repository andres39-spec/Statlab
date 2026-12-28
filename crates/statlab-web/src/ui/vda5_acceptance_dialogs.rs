//! Stat › Quality Tools › Gage study › VDA 5 study and Stat › Control Charts › Acceptance control
//! chart (P8f): an uncertainty budget's components with readings of a reference if any, the
//! specification and the largest capability ratios that pass; and a chart of subgroup means
//! against limits set from the specification, the acceptable fraction and the risks.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{as_i64, initial_columns, numeric_columns, other_columns, whole_number, words};
use super::control_dialogs::sigma_words;
use super::gage_dialogs::{number_box, number_reader, required};
use super::remember::Kept;
use super::tools::{Form, Tool, choice, column_choice, column_list, empty, radio, text_box};

/// The most components the dialog takes, as the engine's.
const MOST_COMPONENTS: usize = 50;

/// How σ is estimated within subgroups, the pooled standard deviation first.
const METHODS: [&str; 3] = ["pooled", "sbar", "rbar"];

type Read = Memo<(Option<f64>, Option<String>)>;

/// One component as the dialog holds it: its name, stage and kind, its value and its k, read.
#[derive(Clone, Copy)]
struct Component {
    name: RwSignal<String>,
    stage: RwSignal<&'static str>,
    kind: RwSignal<&'static str>,
    value_text: RwSignal<String>,
    value: Read,
    k_text: RwSignal<String>,
    k: Read,
}

fn not_negative(value: f64) -> Option<Localized> {
    (!(value >= 0.0 && value.is_finite())).then_some(dl::vddValueInvalid)
}

fn positive(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value.is_finite())).then_some(dl::vddPositive)
}

fn any(_: f64) -> Option<Localized> {
    None
}

fn coverage(value: f64) -> Option<Localized> {
    (!(0.5..=10.0).contains(&value)).then_some(dl::vddKInvalid)
}

fn limit(value: f64) -> Option<Localized> {
    (!(0.1..=99.9).contains(&value)).then_some(dl::vddLimitInvalid)
}

fn component(tool: Tool, name: &str, stage: &'static str, kind: &'static str) -> Component {
    let value_text = RwSignal::new(String::new());
    let k_text = RwSignal::new("2".to_owned());
    Component {
        name: RwSignal::new(name.to_owned()),
        stage: RwSignal::new(stage),
        kind: RwSignal::new(kind),
        value_text,
        value: number_reader(tool, value_text, not_negative),
        k_text,
        k: number_reader(tool, k_text, positive),
    }
}

/// A component as the settings hold it.
fn saved_component(tool: Tool, saved: &Value) -> Option<Component> {
    let words = |key: &str| Some(tool.number_words(saved.get(key)?.as_f64()?));
    let component = component(
        tool,
        saved.get("name")?.as_str()?,
        Kept::read(saved.get("stage")?, tool.regional.decimal)?,
        Kept::read(saved.get("kind")?, tool.regional.decimal)?,
    );
    component.value_text.set(words("value").unwrap_or_default());
    if let Some(k) = words("k") {
        component.k_text.set(k);
    }
    Some(component)
}

/// Whether a component has anything typed in it.
fn filled(c: &Component) -> bool {
    c.value_text.with(|text| !trim(text).is_empty())
}

fn kinds() -> Vec<(&'static str, Localized)> {
    vec![
        ("standard", dl::vddKindStandard),
        ("expanded", dl::vddKindExpanded),
        ("rectangular", dl::vddKindRectangular),
        ("resolution", dl::vddKindResolution),
        ("repeatability", dl::vddKindRepeatability),
    ]
}

/// The VDA 5 study: the budget's components, readings of a reference if any, the specification,
/// the coverage factor and the largest ratios that pass.
pub(crate) fn vda5(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let lang = tool.lang.get_untracked();
    let start = [
        (dl::vddStartCalibration, "ms", "expanded"),
        (dl::vddStartResolution, "ms", "resolution"),
        (dl::vddStartRepeatability, "ms", "repeatability"),
        (dl::vddStartOperators, "mp", "standard"),
    ];
    let components = tool.start_from(
        start.iter().map(|(name, stage, kind)| component(tool, name.get(lang), stage, kind)).collect::<Vec<Component>>(),
        |saved| saved.get("components")?.as_array()?.iter().map(|each| saved_component(tool, each)).collect(),
    );
    // A component added later belongs to the dialog, not to the add button.
    let owner = StoredValue::new(Owner::current());
    let readings = tool.start("readings", -1_i64);
    let reference_text = tool.start("reference", String::new());
    let reference = number_reader(tool, reference_text, any);
    let lower_text = tool.start("lsl", String::new());
    let upper_text = tool.start("usl", String::new());
    let tolerance_text = tool.start("tolerance", String::new());
    let lower = number_reader(tool, lower_text, any);
    let upper = number_reader(tool, upper_text, any);
    let tolerance = number_reader(tool, tolerance_text, positive);
    let k_text = tool.start("k", "2".to_owned());
    let k = number_reader(tool, k_text, coverage);
    let ms_text = tool.start_scaled("qMsLimit", "15".to_owned(), 100.0);
    let mp_text = tool.start_scaled("qMpLimit", "30".to_owned(), 100.0);
    let res_text = tool.start_scaled("resolutionLimit", "5".to_owned(), 100.0);
    let (ms_limit, mp_limit, res_limit) =
        (number_reader(tool, ms_text, limit), number_reader(tool, mp_text, limit), number_reader(tool, res_text, limit));
    // The specification's problem, shown under the tolerance.
    let spec_error = Memo::new(move |_| {
        let ((lower, lower_error), (upper, upper_error), (tolerance, tolerance_error)) = (lower.get(), upper.get(), tolerance.get());
        if let Some(error) = tolerance_error.or(lower_error).or(upper_error) {
            return Some(error);
        }
        match (lower, upper, tolerance) {
            (Some(lower), Some(upper), _) if upper <= lower => Some(tool.t(dl::gageSpecsOrder)().to_owned()),
            (Some(_), Some(_), _) | (_, _, Some(_)) => None,
            _ => Some(tool.t(dl::vddNeedsSpec)().to_owned()),
        }
    });
    let reference_error = Memo::new(move |_| {
        reference.with(|(_, error)| error.clone()).or_else(|| {
            (readings.get() >= 0 && reference.with(|(value, _)| value.is_none())).then(|| tool.t(dl::vddNeedsReference)().to_owned())
        })
    });
    let components_ok = Memo::new(move |_| {
        components.with(|list| {
            let used: Vec<&Component> = list.iter().filter(|c| filled(c)).collect();
            used.iter().all(|c| c.value.with(|(value, _)| value.is_some()) && c.k.with(|(_, error)| error.is_none()))
                && (readings.get() >= 0 || used.iter().any(|c| c.stage.get() == "ms"))
        })
    });
    let can_submit = Signal::derive(move || {
        components_ok.get()
            && spec_error.with(Option::is_none)
            && reference_error.with(Option::is_none)
            && [k, ms_limit, mp_limit, res_limit].iter().all(|read| read.with(|(value, _)| value.is_some()))
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let list: Vec<Value> = components.with_untracked(|list| {
                list.iter()
                    .filter(|c| filled(c))
                    .enumerate()
                    .map(|(i, c)| {
                        let name = c.name.get_untracked();
                        json!({
                            "name": if trim(&name).is_empty() { format!("{} {}", dl::vddComponentShort.get(tool.lang.get_untracked()), i + 1) } else { trim(&name).to_owned() },
                            "stage": c.stage.get_untracked(),
                            "kind": c.kind.get_untracked(),
                            "value": c.value.get_untracked().0,
                            "k": if c.kind.get_untracked() == "expanded" { json!(c.k.get_untracked().0) } else { Value::Null },
                        })
                    })
                    .collect()
            });
            let column = readings.get_untracked();
            let (lower, upper, tolerance) = (lower.get_untracked().0, upper.get_untracked().0, tolerance.get_untracked().0);
            let both = lower.is_some() && upper.is_some();
            tool.run(json!({
                "components": list,
                "readings": column,
                "reference": if column >= 0 { json!(reference.get_untracked().0) } else { Value::Null },
                "lsl": lower,
                "usl": upper,
                "tolerance": if both { Value::Null } else { json!(tolerance) },
                "k": k.get_untracked().0,
                "qMsLimit": ms_limit.get_untracked().0.unwrap_or(15.0) / 100.0,
                "qMpLimit": mp_limit.get_untracked().0.unwrap_or(30.0) / 100.0,
                "resolutionLimit": res_limit.get_untracked().0.unwrap_or(5.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            let can_add = Memo::new(move |_| components.with(Vec::len) < MOST_COMPONENTS);
            let rows = move |(i, c): (usize, Component)| {
                let n = (i + 1).to_string();
                let (n1, n2, n3) = (n.clone(), n.clone(), n);
                let value_error = Signal::derive(move || c.value.with(|(_, error)| error.clone()));
                let k_error = Signal::derive(move || c.k.with(|(_, error)| error.clone()));
                let k_field = move || {
                    (c.kind.get() == "expanded").then(|| {
                        let n3 = n3.clone();
                        text_box(
                            tool,
                            move || tool.say(dl::vddComponentK, &[("n", &n3)]),
                            c.k_text,
                            move || k_error.get().or_else(|| Some(tool.t(dl::vddComponentKHint)().to_owned())),
                            Signal::derive(move || k_error.with(Option::is_some)),
                            String::new,
                            Some("decimal"),
                        )
                    })
                };
                view! {
                    <div class="tool__row">
                        {text_box(tool, move || tool.say(dl::vddComponentName, &[("n", &n1)]), c.name, || None, Signal::stored(false), String::new, None)}
                        {choice(tool, dl::vddStage, || vec![("ms", dl::vddStageMs), ("mp", dl::vddStageMp)], c.stage.into(), move |chosen| c.stage.set(chosen), || None)}
                        {choice(tool, dl::vddKind, kinds, c.kind.into(), move |chosen| c.kind.set(chosen), || None)}
                        {text_box(tool, move || tool.say(dl::vddComponentValue, &[("n", &n2)]), c.value_text, move || value_error.get(), Signal::derive(move || value_error.with(Option::is_some)), String::new, Some("decimal"))}
                        {k_field}
                    </div>
                }
            };
            let columns = Signal::stored(numeric.clone());
            let hint = |text: Localized| -> super::tools::Hint { Some(Box::new(move || tool.t(text)().to_owned())) };
            let reference_field = move || {
                (readings.get() >= 0)
                    .then(|| number_box(tool, dl::vddReference, reference_text, reference_error.into(), Some(dl::vddReferenceHint)))
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::vddComponents)}</legend>
                    <span class="field__hint">{tool.t(dl::vddComponentsHint)}</span>
                    <For each=move || components.get().into_iter().enumerate() key=|(k, _)| *k children=rows />
                </fieldset>
                {move || {
                    can_add
                        .get()
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="button"
                                    on:click=move |_| {
                                        let make = || component(tool, "", "mp", "standard");
                                        let added = owner.with_value(|owner| owner.as_ref().map_or_else(make, |owner| owner.with(make)));
                                        components.update(|list| list.push(added));
                                    }
                                >
                                    {tool.t(dl::vddAddComponent)}
                                </button>
                            }
                        })
                }}
                {column_choice(tool, words(tool, dl::vddReadings), columns, readings.into(), move |chosen| readings.set(chosen), true, hint(dl::vddReadingsHint))}
                {reference_field}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::vddSpec)}</legend>
                    {number_box(tool, dl::vddLsl, lower_text, Signal::derive(move || lower.with(|(_, error)| error.clone())), None)}
                    {number_box(tool, dl::vddUsl, upper_text, Signal::derive(move || upper.with(|(_, error)| error.clone())), None)}
                    {number_box(tool, dl::vddTolerance, tolerance_text, spec_error.into(), Some(dl::vddToleranceHint))}
                </fieldset>
                {number_box(tool, dl::vddK, k_text, required(tool, k, k_text), Some(dl::vddKHint))}
                {number_box(tool, dl::vddQMs, ms_text, required(tool, ms_limit, ms_text), None)}
                {number_box(tool, dl::vddQMp, mp_text, required(tool, mp_limit, mp_text), None)}
                {number_box(tool, dl::vddResolutionLimit, res_text, required(tool, res_limit, res_text), Some(dl::vddLimitHint))}
            }
            .into_any()
        }),
    }
}

fn fraction(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value < 0.5)).then_some(dl::acdRiskInvalid)
}

fn percent(value: f64) -> Option<Localized> {
    (!(0.0001..=49.9).contains(&value)).then_some(dl::acdPercentInvalid)
}

/// The acceptance control chart: the data as a control chart takes them, the specification, σ if
/// known and how it is estimated, p₁ and α, and p₂ and β if any.
pub(crate) fn acceptance_chart(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = tool.start("layout", "column");
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let size_mode = tool.start("subgroup.kind", "number");
    let size_text = tool.start("subgroup.value", "1".to_owned());
    let size_column = tool.start("subgroup.column", -1);
    let method = tool.start("sigmaMethod", "pooled");
    let lower_text = tool.start("lsl", String::new());
    let upper_text = tool.start("usl", String::new());
    let sigma_text = tool.start("sigma", String::new());
    let p1_text = tool.start_scaled("p1", "0.1".to_owned(), 100.0);
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let p2_text = tool.start_scaled("p2", String::new(), 100.0);
    let beta_text = tool.start("beta", "0.1".to_owned());
    let lower = number_reader(tool, lower_text, any);
    let upper = number_reader(tool, upper_text, any);
    let sigma = number_reader(tool, sigma_text, positive);
    let p1 = number_reader(tool, p1_text, percent);
    let alpha = number_reader(tool, alpha_text, fraction);
    let p2 = number_reader(tool, p2_text, percent);
    let beta = number_reader(tool, beta_text, fraction);
    let spec_error = Memo::new(move |_| {
        let ((lower, lower_error), (upper, upper_error)) = (lower.get(), upper.get());
        if let Some(error) = upper_error.or(lower_error) {
            return Some(error);
        }
        match (lower, upper) {
            (None, None) => Some(tool.t(dl::acdNeedsLimit)().to_owned()),
            (Some(lower), Some(upper)) if upper <= lower => Some(tool.t(dl::gageSpecsOrder)().to_owned()),
            _ => None,
        }
    });
    let p2_error = Memo::new(move |_| {
        p2.with(|(_, error)| error.clone()).or_else(|| match (p1.get().0, p2.get().0) {
            (Some(p1), Some(p2)) if p2 <= p1 => Some(tool.t(dl::acdP2Order)().to_owned()),
            _ => None,
        })
    });
    let others = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));
    let size_number = Memo::new(move |_| size_text.with(|text| whole_number(text, 1.0)));
    let size_ok = Signal::derive(move || {
        layout.get() == "rows" || if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 }
    });
    let columns_ok = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        if layout.get() == "rows" { count >= 2 } else { count == 1 }
    });
    let can_submit = Signal::derive(move || {
        columns_ok.get()
            && size_ok.get()
            && spec_error.with(Option::is_none)
            && p2_error.with(Option::is_none)
            && sigma.with(|(_, error)| error.is_none())
            && p1.with(|(value, _)| value.is_some())
            && alpha.with(|(value, _)| value.is_some())
            && beta.with(|(value, _)| value.is_some())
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
                "layout": layout.get_untracked(),
                "subgroup": subgroup,
                "lsl": lower.get_untracked().0,
                "usl": upper.get_untracked().0,
                "sigma": sigma.get_untracked().0,
                "sigmaMethod": method.get_untracked(),
                "p1": p1.get_untracked().0.unwrap_or(0.1) / 100.0,
                "alpha": alpha.get_untracked().0,
                "p2": p2.get_untracked().0.map(|p2| p2 / 100.0),
                "beta": beta.get_untracked().0,
            }));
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
                                if size_text.with(|text| !trim(text).is_empty()) && size_number.get().is_none() {
                                    return Some(tool.say(dl::ccSizeInvalid, &[("min", "1")]));
                                }
                                Some(tool.t(dl::twdSizeHint)().to_owned())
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
                            {radio(tool, "ac-size", "number", dl::ccSubgroupSize, size_mode)}
                            {size_field}
                            {radio(tool, "ac-size", "column", dl::ccSubgroupIds, size_mode)}
                            {column_field}
                        </fieldset>
                    }
                })
            };
            let methods = || METHODS.iter().map(|&method| (method, sigma_words(method))).collect();
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                    {radio(tool, "ac-layout", "column", dl::ccLayoutColumn, layout)}
                    {radio(tool, "ac-layout", "rows", dl::ccLayoutRows, layout)}
                </fieldset>
                {column_list(tool, variables_label, numeric.clone(), chosen, None, Signal::stored(false))}
                {sizes}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::vddSpec)}</legend>
                    {number_box(tool, dl::vddLsl, lower_text, Signal::derive(move || lower.with(|(_, error)| error.clone())), None)}
                    {number_box(tool, dl::vddUsl, upper_text, spec_error.into(), Some(dl::acdLimitsHint))}
                </fieldset>
                {number_box(tool, dl::acdP1, p1_text, required(tool, p1, p1_text), Some(dl::acdP1Hint))}
                {number_box(tool, dl::acdAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::acdAlphaHint))}
                {number_box(tool, dl::acdP2, p2_text, p2_error.into(), Some(dl::acdP2Hint))}
                {number_box(tool, dl::acdBeta, beta_text, required(tool, beta, beta_text), Some(dl::acdBetaHint))}
                {number_box(tool, dl::twdSigma, sigma_text, Signal::derive(move || sigma.with(|(_, error)| error.clone())), Some(dl::twdSigmaHint))}
                {choice(tool, dl::ccSigmaMethod, methods, method.into(), move |chosen| method.set(chosen), move || Some(tool.t(dl::twdMethodHint)().to_owned()))}
            }
            .into_any()
        }),
    }
}
