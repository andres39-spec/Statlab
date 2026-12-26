//! Stat › Quality Tools, a translation of v1's `src/analyses/QualityToolDialogs.tsx`: the dialogs
//! of the run chart, Pareto chart, cause-and-effect diagram and chunky-data check.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value as Json, json};
use statlab_data::js::trim;
use statlab_data::worksheet::ColumnType;
use statlab_report::i18n::{Lang, dialogs as dl};

use super::analyses::{
    as_i64, hint, initial_columns, number, numeric_columns, other_columns, selected, variable_name, whole_number, words,
};
use super::remember::given;
use super::tools::{Form, Tool, check, column_choice, column_list, column_select, empty, marked, radio, text_box};

/// Branches a cause-and-effect diagram can have (`MOST_BRANCHES`).
const MOST_BRANCHES: usize = 12;

/// The branches a diagram starts with when no columns are selected (`DEFAULT_BRANCHES`).
fn default_branches(lang: Lang) -> [&'static str; 6] {
    match lang {
        Lang::En => ["Personnel", "Machines", "Materials", "Methods", "Measurements", "Environment"],
        Lang::Es => ["Personal", "Máquinas", "Materiales", "Métodos", "Mediciones", "Medio ambiente"],
    }
}

/// The data of a run chart or chunky-data check: columns, and how they form subgroups (single
/// values by default) (`useSubgroupChoice`).
#[derive(Clone, Copy)]
struct SubgroupChoice {
    layout: RwSignal<&'static str>,
    chosen: RwSignal<Vec<usize>>,
    size_mode: RwSignal<&'static str>,
    size_text: RwSignal<String>,
    size_column: RwSignal<i64>,
    size_number: Memo<Option<f64>>,
}

impl SubgroupChoice {
    fn new(tool: Tool, numeric: &[usize]) -> SubgroupChoice {
        let size_text = tool.start("subgroup.value", "1".to_owned());
        SubgroupChoice {
            layout: tool.start("layout", "column"),
            chosen: tool.start("columns", initial_columns(numeric, tool)),
            size_mode: tool.start("subgroup.kind", "number"),
            size_text,
            size_column: tool.start("subgroup.column", -1),
            size_number: Memo::new(move |_| size_text.with(|text| whole_number(text, 1.0))),
        }
    }

    fn subgroup(self) -> Json {
        let column = self.size_column.get_untracked();
        if self.size_mode.get_untracked() == "column" && column >= 0 {
            json!({ "kind": "column", "column": column })
        } else {
            json!({ "kind": "number", "value": self.size_number.get_untracked().unwrap_or(1.0) })
        }
    }

    fn ok(self) -> bool {
        let count = self.chosen.with(Vec::len);
        if self.layout.get() == "rows" {
            count >= 2
        } else {
            count > 0 && if self.size_mode.get() == "number" { self.size_number.get().is_some() } else { self.size_column.get() >= 0 }
        }
    }

    fn grouped(self) -> bool {
        self.layout.get() == "rows" || self.size_mode.get() == "column" || self.size_number.get().unwrap_or(1.0) > 1.0
    }

    /// The settings the run chart and chunky-data check share.
    fn settings(self) -> serde_json::Map<String, Json> {
        let mut settings = serde_json::Map::new();
        settings.insert("layout".into(), json!(self.layout.get_untracked()));
        settings.insert("columns".into(), json!(self.chosen.get_untracked()));
        settings.insert("subgroup".into(), self.subgroup());
        settings
    }

    fn fields(self, tool: Tool, numeric: Vec<usize>, names: [&'static str; 2]) -> AnyView {
        let Self { layout, chosen, size_mode, size_text, size_column, size_number } = self;
        let label = move || tool.t(if layout.get() == "rows" { dl::ccRowColumns } else { dl::analysisVariables })().to_owned();
        let sizes = move || {
            (layout.get() == "column").then(|| {
                let size_field = move || {
                    (size_mode.get() == "number").then(|| {
                        let bad = Signal::derive(move || size_number.get().is_none());
                        let hint = move || {
                            Some(if bad.get() {
                                tool.say(dl::ccSizeInvalid, &[("min", "1")])
                            } else {
                                tool.t(dl::capSubgroupSizeHint)().to_owned()
                            })
                        };
                        text_box(tool, words(tool, dl::ccSubgroupSize), size_text, hint, bad, marked(true, bad), Some("numeric"))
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
                    <fieldset class="field field--radios">
                        <legend class="field__label">{tool.t(dl::ccSubgroups)}</legend>
                        {radio(tool, names[1], "number", dl::ccSubgroupSize, size_mode)}
                        {size_field}
                        {radio(tool, names[1], "column", dl::ccSubgroupIds, size_mode)}
                        {column_field}
                    </fieldset>
                }
            })
        };
        view! {
            <fieldset class="field field--radios">
                <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                {radio(tool, names[0], "column", dl::ccLayoutColumn, layout)}
                {radio(tool, names[0], "rows", dl::ccLayoutRows, layout)}
            </fieldset>
            {column_list(tool, label, numeric, chosen, None, Signal::stored(false))}
            {sizes}
        }
        .into_any()
    }
}

pub(crate) fn run_chart(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let data = SubgroupChoice::new(tool, &numeric);
    let plot = tool.start("plot", "mean");
    let grouped = Memo::new(move |_| data.grouped());
    Form {
        wide: true,
        can_submit: Signal::derive(move || data.ok()),
        submit: Rc::new(move || {
            let mut settings = data.settings();
            settings.insert("plot".into(), json!(plot.get_untracked()));
            tool.run(Json::Object(settings));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {data.fields(tool, numeric, ["rc-layout", "rc-size"])}
                {move || {
                    grouped
                        .get()
                        .then(|| {
                            view! {
                                <fieldset class="field field--radios">
                                    <legend class="field__label">{tool.t(dl::qtPlot)}</legend>
                                    {radio(tool, "rc-plot", "mean", dl::qtPlotMean, plot)}
                                    {radio(tool, "rc-plot", "median", dl::qtPlotMedian, plot)}
                                </fieldset>
                            }
                        })
                }}
            }
            .into_any()
        }),
    }
}

pub(crate) fn chunky(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let data = SubgroupChoice::new(tool, &numeric);
    let increment_text = tool.start("increment", String::new());
    let typed = Memo::new(move |_| increment_text.with(|text| !trim(text).is_empty()));
    let increment = Memo::new(move |_| if typed.get() { increment_text.with(|text| number(tool, text)) } else { None });
    let increment_ok = Signal::derive(move || !typed.get() || increment.get().is_some_and(|increment| increment > 0.0));
    Form {
        wide: true,
        can_submit: Signal::derive(move || data.ok() && increment_ok.get()),
        submit: Rc::new(move || {
            let mut settings = data.settings();
            settings.insert("increment".into(), json!(if typed.get_untracked() { increment.get_untracked() } else { None }));
            tool.run(Json::Object(settings));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let bad = Signal::derive(move || !increment_ok.get());
            let hint = move || Some(tool.t(if increment_ok.get() { dl::qtIncrementHint } else { dl::qtIncrementInvalid })().to_owned());
            view! {
                {data.fields(tool, numeric, ["ck-layout", "ck-size"])}
                {text_box(tool, words(tool, dl::qtIncrement), increment_text, hint, bad, marked(false, bad), Some("decimal"))}
            }
            .into_any()
        }),
    }
}

pub(crate) fn pareto(tool: Tool) -> Form {
    let used = tool.used_columns();
    let sheet = tool.worksheet();
    let kind = |index: usize| sheet.worksheet.columns.get(index).map(|column| column.kind);
    let numeric: Vec<usize> = used.iter().copied().filter(|&index| kind(index) == Some(ColumnType::Numeric)).collect();
    // The categories: a text column in the selection, or the first text column, or the selected column.
    let chosen_now: Vec<usize> = used.iter().copied().filter(|&index| selected(tool, index)).collect();
    let text = |list: &[usize]| list.iter().copied().find(|&index| kind(index) == Some(ColumnType::Text));
    let start = text(&chosen_now).or_else(|| text(&used)).or(chosen_now.first().copied()).or(used.first().copied());
    let defects = tool.start("defects", start.map_or(-1, |index| index as i64));
    let frequencies = tool.start("frequencies", -1);
    let by = tool.start("by", -1);
    let combine = tool.start_from(true, |saved| Some(given(saved, "combine")));
    let combine_text = tool.start_from("95".to_owned(), |saved| saved.get("combine")?.as_f64().map(|percent| tool.number_words(percent)));
    let percent = Memo::new(move |_| combine_text.with(|text| number(tool, text)));
    let combine_ok = Signal::derive(move || !combine.get() || percent.get().is_some_and(|percent| percent > 0.0 && percent < 100.0));
    Form {
        wide: true,
        can_submit: Signal::derive(move || defects.get() >= 0 && combine_ok.get()),
        submit: Rc::new(move || {
            tool.run(json!({
                "defects": defects.get_untracked(),
                "frequencies": frequencies.get_untracked(),
                "by": by.get_untracked(),
                "combine": if combine.get_untracked() { percent.get_untracked() } else { None },
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.is_empty() {
                return empty(tool, dl::qtNoColumns);
            }
            let frequency_columns =
                Signal::derive(move || numeric.iter().copied().filter(|&index| index as i64 != defects.get()).collect());
            let by_columns = {
                let used = used.clone();
                Signal::derive(move || {
                    used.iter().copied().filter(|&index| index as i64 != defects.get() && index as i64 != frequencies.get()).collect()
                })
            };
            let combine_field = move || {
                combine.get().then(|| {
                    let bad = Signal::derive(move || !combine_ok.get());
                    let hint = move || Some(tool.t(if combine_ok.get() { dl::qtCombineHint } else { dl::qtCombineInvalid })().to_owned());
                    text_box(tool, words(tool, dl::qtCombineAfter), combine_text, hint, bad, marked(true, bad), Some("decimal"))
                })
            };
            view! {
                {column_select(tool, words(tool, dl::qtDefects), used, defects, true, hint(tool, dl::qtDefectsHint))}
                {column_choice(
                    tool,
                    words(tool, dl::qtFrequencies),
                    frequency_columns,
                    frequencies.into(),
                    move |column| frequencies.set(column),
                    true,
                    hint(tool, dl::qtFrequenciesHint),
                )}
                {column_choice(tool, words(tool, dl::qtBy), by_columns, by.into(), move |column| by.set(column), true, hint(tool, dl::qtByHint))}
                <fieldset class="field field--radios" aria-label=tool.t(dl::qtCombine)>
                    <label>
                        <input type="checkbox" prop:checked=move || combine.get() on:change=move |event| combine.set(event_target_checked(&event)) />
                        {tool.t(dl::qtCombine)}
                    </label>
                    {combine_field}
                </fieldset>
            }
            .into_any()
        }),
    }
}

/// One branch of the diagram as the dialog holds it: its name and its causes' column.
type Branch = (RwSignal<String>, RwSignal<i64>);

/// The branches a diagram starts with: the selected columns, when several are selected, or the
/// usual six (`initialBranches`).
fn initial_branches(tool: Tool) -> Vec<Branch> {
    let chosen: Vec<usize> = tool.used_columns().into_iter().filter(|&index| selected(tool, index)).collect();
    if chosen.len() >= 2 {
        return chosen
            .into_iter()
            .take(MOST_BRANCHES)
            .map(|column| (RwSignal::new(variable_name(tool, column as i64)), RwSignal::new(column as i64)))
            .collect();
    }
    default_branches(tool.lang.get_untracked()).iter().map(|&label| (RwSignal::new(label.to_owned()), RwSignal::new(-1))).collect()
}

pub(crate) fn cause_effect(tool: Tool) -> Form {
    let used = tool.used_columns();
    let effect = tool.start("effect", String::new());
    let branches = tool.start_from(initial_branches(tool), |saved| {
        saved
            .get("branches")?
            .as_array()?
            .iter()
            .map(|branch| {
                let column = branch.get("column")?.as_i64().unwrap_or(-1);
                Some((RwSignal::new(branch.get("label")?.as_str()?.to_owned()), RwSignal::new(column)))
            })
            .collect()
    });
    let drop_empty = tool.start("dropEmpty", false);
    // A branch added later belongs to the dialog, not to the add button, which leaves the page at
    // twelve branches and would take their signals with it.
    let owner = StoredValue::new(Owner::current());
    let filled = |text: &str| !trim(text).is_empty();
    Form {
        wide: true,
        can_submit: Signal::derive(move || {
            effect.with(|effect| filled(effect))
                || branches.with(|branches| branches.iter().any(|(label, column)| label.with(|label| filled(label)) || column.get() >= 0))
        }),
        submit: Rc::new(move || {
            let list: Vec<Json> = branches.with_untracked(|branches| {
                branches.iter().map(|(label, column)| json!({ "label": label.get_untracked(), "column": column.get_untracked() })).collect()
            });
            tool.run(json!({ "effect": effect.get_untracked(), "branches": list, "dropEmpty": drop_empty.get_untracked() }));
        }),
        submit_label: None,
        body: Box::new(move || {
            let can_add = Memo::new(move |_| branches.with(Vec::len) < MOST_BRANCHES);
            let rows = move |(k, (label, column)): (usize, Branch)| {
                let n = (k + 1).to_string();
                let name = {
                    let n = n.clone();
                    move || tool.say(dl::qtBranchName, &[("n", &n)])
                };
                let columns = used.clone();
                view! {
                    <div class="tool__row">
                        {text_box(tool, name, label, || None, Signal::stored(false), String::new, None)}
                        {column_select(tool, move || tool.say(dl::qtBranchColumn, &[("n", &n)]), columns, column, true, None)}
                    </div>
                }
            };
            view! {
                {text_box(tool, words(tool, dl::qtEffect), effect, move || Some(tool.t(dl::qtEffectHint)().to_owned()), Signal::stored(false), String::new, None)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::qtBranches)}</legend>
                    <span class="field__hint">{tool.t(dl::qtBranchesHint)}</span>
                    <For each=move || branches.get().into_iter().enumerate() key=|(k, _)| *k children=rows />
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
                                        let make = || (RwSignal::new(String::new()), RwSignal::new(-1));
                                        let branch = owner.with_value(|owner| owner.as_ref().map_or_else(make, |owner| owner.with(make)));
                                        branches.update(|branches| branches.push(branch));
                                    }
                                >
                                    {tool.t(dl::qtAddBranch)}
                                </button>
                            }
                        })
                }}
                {check(tool, dl::qtDropEmpty, drop_empty)}
            }
            .into_any()
        }),
    }
}
