//! Graph › Bar chart and Pie chart, a translation of v1's `src/analyses/CategoryGraphDialogs.tsx`:
//! counts, totals or other statistics by category.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value as Json, json};
use statlab_data::json::from_serde;
use statlab_data::settings::{ADDITIVE_STATS, BAR_STATS, MAX_BAR_VARIABLES, MAX_PIES, valid};
use statlab_data::worksheet::ColumnType;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::category_graphs::MAX_NAMED_SLICES;

use super::analyses::{group_count, hint, number, numeric_columns, selected, variable_name, words};
use super::remember::given;
use super::tools::{Form, Tool, check, choice, column_choice, column_picks, empty, marked, radios, text_box};

/// The most pies a By column may ask for (`MAX_PIE_GROUPS`).
const MAX_PIE_GROUPS: usize = 24;

/// `STAT_LABELS`.
fn stat_label(stat: &str) -> Localized {
    match stat {
        "sum" => dl::barStatSum,
        "mean" => dl::barStatMean,
        "median" => dl::barStatMedian,
        "minimum" => dl::barStatMinimum,
        "maximum" => dl::barStatMaximum,
        "stdev" => dl::barStatStdev,
        "count" => dl::barStatCount,
        _ => dl::barStatMissing,
    }
}

const ORDERS: [(&str, Localized); 4] = [
    ("alphabetical", dl::categoryOrderAlphabetical),
    ("worksheet", dl::categoryOrderWorksheet),
    ("increasing", dl::categoryOrderIncreasing),
    ("decreasing", dl::categoryOrderDecreasing),
];

fn is_text(tool: Tool, index: usize) -> bool {
    tool.worksheet().worksheet.columns.get(index).is_some_and(|column| column.kind == ColumnType::Text)
}

/// `columns.filter((index) => !not.includes(index))`, with -1 for no column.
fn but(columns: &[usize], not: &[i64]) -> Vec<usize> {
    columns.iter().copied().filter(|&index| !not.contains(&(index as i64))).collect()
}

/// A bar chart's choices as the dialog reads them together.
#[derive(Clone, PartialEq)]
struct Bars {
    settings: Json,
    chosen_ys: Vec<usize>,
    several_ys: bool,
    groups: i64,
    two_levels: bool,
    adds: bool,
    too_many_ys: bool,
    group_values: usize,
    ready: bool,
}

/// Graph › Bar chart.
pub(crate) fn bar_chart(tool: Tool) -> Form {
    let used = tool.used_columns();
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen_now: Vec<usize> = used.iter().copied().filter(|&index| selected(tool, index)).collect();
    // Selected numbers start as a table of values, by the first text column; otherwise count the
    // selected (or first) text column.
    let selected_numbers: Vec<usize> = chosen_now.iter().copied().filter(|index| numeric.contains(index)).collect();
    let first_text = chosen_now.iter().chain(&used).copied().find(|&index| is_text(tool, index));
    let bars = tool.start("bars", if selected_numbers.is_empty() { "counts" } else { "table" });
    let ys = tool.start("ys", selected_numbers.iter().copied().take(MAX_BAR_VARIABLES).collect::<Vec<usize>>());
    let stat = tool.start("stat", "mean");
    let start_first = match first_text {
        // Settings with no category, a table of values by row, keep it so.
        _ if tool.restored() => -1,
        Some(index) => index as i64,
        None if !selected_numbers.is_empty() => -1,
        None => chosen_now.first().or(used.first()).map_or(-1, |&index| index as i64),
    };
    let first = tool.start("categories.0", start_first);
    let second = tool.start("categories.1", -1);
    let layout = tool.start("layout", "cluster");
    let percent = tool.start("percent", "none");
    let order = tool.start("order", "alphabetical");
    let labels = tool.start("labels", false);

    let state = {
        let numeric = numeric.clone();
        Memo::new(move |_| {
            let (bars, stat, first, second) = (bars.get(), stat.get(), first.get(), second.get());
            let counts = bars == "counts";
            let chosen_ys: Vec<usize> = if counts {
                Vec::new()
            } else {
                ys.get().into_iter().filter(|index| numeric.contains(index) && *index as i64 != first && *index as i64 != second).collect()
            };
            let several_ys = chosen_ys.len() > 1;
            let groups = if several_ys { -1 } else { second };
            let categories: Vec<i64> = [first, groups].into_iter().filter(|&index| index >= 0).collect();
            let two_levels = categories.len() == 2 || (several_ys && (first >= 0 || bars == "table"));
            let adds = bars != "function" || ADDITIVE_STATS.contains(&stat);
            let wanted = percent.get();
            let shown = if !adds || (wanted == "category" && !two_levels) { "none" } else { wanted };
            let too_many_ys = chosen_ys.len() > MAX_BAR_VARIABLES;
            let group_values = group_count(&tool.worksheet().worksheet, groups);
            let settings = json!({
                "bars": bars,
                "ys": chosen_ys,
                "stat": stat,
                "categories": categories,
                "layout": layout.get(),
                "percent": shown,
                "order": order.get(),
                "labels": labels.get(),
            });
            let ready = (if counts { first >= 0 } else { !chosen_ys.is_empty() })
                && !too_many_ys
                && group_values <= MAX_NAMED_SLICES
                && valid("graph.bar", &from_serde(&settings));
            Bars { settings, chosen_ys, several_ys, groups, two_levels, adds, too_many_ys, group_values, ready }
        })
    };
    let counts = Memo::new(move |_| bars.get() == "counts");
    let several_ys = Memo::new(move |_| state.with(|state| state.several_ys));
    let two_levels = Memo::new(move |_| state.with(|state| state.two_levels));
    let chosen_ys = Memo::new(move |_| state.with(|state| state.chosen_ys.clone()));
    let not_ys = move |also: i64| {
        let mut not: Vec<i64> = chosen_ys.get().into_iter().map(|index| index as i64).collect();
        not.push(also);
        not
    };
    let max = MAX_BAR_VARIABLES.to_string();

    Form {
        wide: true,
        can_submit: Signal::derive(move || state.with(|state| state.ready)),
        submit: Rc::new(move || tool.run(state.with_untracked(|state| state.settings.clone()))),
        submit_label: None,
        body: Box::new(move || {
            if used.is_empty() {
                return empty(tool, dl::qtNoColumns);
            }
            let values = {
                let numeric = numeric.clone();
                let max = max.clone();
                move || {
                    if counts.get() {
                        return None;
                    }
                    if numeric.is_empty() {
                        return Some(empty(tool, dl::analysisNoNumeric));
                    }
                    let columns = {
                        let numeric = numeric.clone();
                        Signal::derive(move || but(&numeric, &[first.get(), second.get()]))
                    };
                    let max = max.clone();
                    let list_hint = move || {
                        let text = if state.with(|state| state.too_many_ys) {
                            dl::barTooManyVariables
                        } else if bars.get() == "table" {
                            dl::barValuesHint
                        } else {
                            dl::barVariablesHint
                        };
                        tool.say(text, &[("max", &max)])
                    };
                    let label = move || tool.t(if bars.get() == "table" { dl::barValues } else { dl::analysisVariables })().to_owned();
                    let function = move || {
                        (bars.get() == "function").then(|| {
                            let options = || BAR_STATS.iter().map(|&each| (each, stat_label(each))).collect();
                            choice(tool, dl::barStat, options, stat.into(), move |chosen| stat.set(chosen), || None)
                        })
                    };
                    Some(
                        view! {
                            {column_picks(
                                tool,
                                label,
                                columns,
                                chosen_ys.into(),
                                move |chosen| ys.set(chosen),
                                Some(Box::new(list_hint)),
                                Signal::derive(move || state.with(|state| state.too_many_ys)),
                            )}
                            {function}
                        }
                        .into_any(),
                    )
                }
            };
            let category = {
                let used = used.clone();
                move || {
                    let allow_none = !counts.get();
                    let used = used.clone();
                    let columns = Signal::derive(move || but(&used, &not_ys(second.get())));
                    let category_hint = move || {
                        let text = if counts.get() {
                            dl::barCategoryHint
                        } else if bars.get() == "table" {
                            dl::barCategoryRows
                        } else {
                            dl::barCategoryOptional
                        };
                        tool.t(text)().to_owned()
                    };
                    column_choice(
                        tool,
                        words(tool, dl::barCategory),
                        columns,
                        first.into(),
                        move |column| first.set(column),
                        allow_none,
                        Some(Box::new(category_hint)),
                    )
                }
            };
            let shows_groups = Memo::new(move |_| !several_ys.get() && (first.get() >= 0 || counts.get()));
            let groups_field = {
                let used = used.clone();
                move || {
                    shows_groups.get().then(|| {
                        let used = used.clone();
                        let columns = Signal::derive(move || but(&used, &not_ys(first.get())));
                        let groups_hint = move || {
                            let (groups, count) = state.with(|state| (state.groups, state.group_values));
                            if count > MAX_NAMED_SLICES {
                                let name = variable_name(tool, groups);
                                tool.say(
                                    dl::barTooManyGroups,
                                    &[("name", &name), ("count", &count.to_string()), ("max", &MAX_NAMED_SLICES.to_string())],
                                )
                            } else {
                                tool.t(dl::barGroupsHint)().to_owned()
                            }
                        };
                        column_choice(
                            tool,
                            words(tool, dl::barGroups),
                            columns,
                            second.into(),
                            move |column| second.set(column),
                            true,
                            Some(Box::new(groups_hint)),
                        )
                    })
                }
            };
            let percent_options = move || {
                let (adds, two_levels) = state.with(|state| (state.adds, state.two_levels));
                let mut options = vec![("none", dl::barPercentNone)];
                if adds {
                    options.push(("total", dl::barPercentTotal));
                }
                if adds && two_levels {
                    options.push(("category", dl::barPercentCategory));
                }
                options
            };
            let shown_percent = Signal::derive(move || {
                state.with(|state| match state.settings["percent"].as_str() {
                    Some("total") => "total",
                    Some("category") => "category",
                    _ => "none",
                })
            });
            view! {
                {radios(tool, "bar-shows", dl::barShows, &[("counts", dl::barCounts), ("function", dl::barFunction), ("table", dl::barTable)], bars)}
                {values}
                {category}
                {groups_field}
                {move || several_ys.get().then(|| view! { <p class="field__hint">{tool.t(dl::barGroupsYs)}</p> })}
                {move || two_levels.get().then(|| radios(tool, "bar-layout", dl::barLayout, &[("cluster", dl::barCluster), ("stack", dl::barStack)], layout))}
                {choice(
                    tool,
                    dl::barPercent,
                    percent_options,
                    shown_percent,
                    move |chosen| percent.set(chosen),
                    move || (!state.with(|state| state.adds)).then(|| tool.t(dl::barPercentHint)().to_owned()),
                )}
                {choice(tool, dl::categoryOrder, || ORDERS.to_vec(), order.into(), move |chosen| order.set(chosen), || None)}
                {check(tool, dl::barLabels, labels)}
            }
            .into_any()
        }),
    }
}

/// Graph › Pie chart.
pub(crate) fn pie_chart(tool: Tool) -> Form {
    let used = tool.used_columns();
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen_now: Vec<usize> = used.iter().copied().filter(|&index| selected(tool, index)).collect();
    let selected_numbers: Vec<usize> = chosen_now.iter().copied().filter(|index| numeric.contains(index)).collect();
    let first_text = chosen_now.iter().chain(&used).copied().find(|&index| is_text(tool, index));
    // Selected numbers start as a table of values labelled by the first text column.
    let as_table = !selected_numbers.is_empty() && first_text.is_some();
    let pies = tool.start("pies", if as_table { "table" } else { "counts" });
    let columns = tool.start(
        "columns",
        if as_table {
            selected_numbers.iter().copied().take(MAX_PIES).collect::<Vec<usize>>()
        } else {
            first_text.or(chosen_now.first().copied()).or(used.first().copied()).into_iter().collect()
        },
    );
    let label_column = tool.start("categories", first_text.map_or(-1, |index| index as i64));
    let by = tool.start("by", -1);
    let order = tool.start("order", "decreasing");
    let combine = tool.start_from(false, |saved| Some(given(saved, "combine")));
    let combine_text = tool.start_from("5".to_owned(), |saved| saved.get("combine")?.as_f64().map(|percent| tool.number_words(percent)));
    let labels = tool.start("labels", "percent");

    let table = Memo::new(move |_| pies.get() == "table");
    let choices = {
        let (used, numeric) = (used.clone(), numeric.clone());
        Memo::new(move |_| {
            let table = table.get();
            let (by, label) = (by.get(), label_column.get());
            let from = if table { &numeric } else { &used };
            from.iter().copied().filter(|&index| index as i64 != by && (!table || index as i64 != label)).collect::<Vec<usize>>()
        })
    };
    let chosen = Memo::new(move |_| {
        choices.with(|choices| columns.get().into_iter().filter(|index| choices.contains(index)).collect::<Vec<usize>>())
    });
    let too_many = Signal::derive(move || chosen.with(Vec::len) > MAX_PIES);
    let groups = Memo::new(move |_| group_count(&tool.worksheet().worksheet, by.get()));
    let percent = Memo::new(move |_| combine_text.with(|text| number(tool, text)));
    let combine_ok = Signal::derive(move || !combine.get() || percent.get().is_some_and(|percent| percent > 0.0 && percent < 100.0));
    let ready = Signal::derive(move || {
        chosen.with(|chosen| !chosen.is_empty())
            && !too_many.get()
            && groups.get() <= MAX_PIE_GROUPS
            && combine_ok.get()
            && (!table.get() || label_column.get() >= 0)
    });
    let max = MAX_PIES.to_string();
    let not_chosen = move |also: i64| {
        let mut not: Vec<i64> = chosen.get().into_iter().map(|index| index as i64).collect();
        not.push(also);
        not
    };

    Form {
        wide: true,
        can_submit: ready,
        submit: Rc::new(move || {
            let table = table.get_untracked();
            tool.run(json!({
                "pies": pies.get_untracked(),
                "columns": chosen.get_untracked(),
                "categories": if table { label_column.get_untracked() } else { -1 },
                "by": by.get_untracked(),
                "order": order.get_untracked(),
                "combine": if combine.get_untracked() { percent.get_untracked() } else { None },
                "labels": labels.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.is_empty() {
                return empty(tool, dl::qtNoColumns);
            }
            let list = {
                let numeric_empty = numeric.is_empty();
                move || {
                    if table.get() && numeric_empty {
                        return empty(tool, dl::analysisNoNumeric);
                    }
                    let max = max.clone();
                    let list_hint = move || {
                        let text = if too_many.get() {
                            dl::pieTooManyColumns
                        } else if table.get() {
                            dl::pieValuesHint
                        } else {
                            dl::pieColumnsHint
                        };
                        tool.say(text, &[("max", &max)])
                    };
                    let label = move || tool.t(if table.get() { dl::barValues } else { dl::pieColumns })().to_owned();
                    column_picks(
                        tool,
                        label,
                        choices.into(),
                        chosen.into(),
                        move |picked| columns.set(picked),
                        Some(Box::new(list_hint)),
                        too_many,
                    )
                }
            };
            let label_field = {
                let used = used.clone();
                move || {
                    table.get().then(|| {
                        let used = used.clone();
                        let columns = Signal::derive(move || but(&used, &not_chosen(by.get())));
                        column_choice(
                            tool,
                            words(tool, dl::pieLabelColumn),
                            columns,
                            label_column.into(),
                            move |column| label_column.set(column),
                            true,
                            hint(tool, dl::pieLabelColumnHint),
                        )
                    })
                }
            };
            let by_columns = {
                let used = used.clone();
                Signal::derive(move || but(&used, &not_chosen(label_column.get())))
            };
            let by_hint = move || {
                let count = groups.get();
                if count > MAX_PIE_GROUPS {
                    let name = variable_name(tool, by.get());
                    tool.say(dl::pieTooManyGroups, &[("name", &name), ("count", &count.to_string()), ("max", &MAX_PIE_GROUPS.to_string())])
                } else {
                    tool.t(dl::pieByHint)().to_owned()
                }
            };
            let combine_field = move || {
                combine.get().then(|| {
                    let bad = Signal::derive(move || !combine_ok.get());
                    text_box(
                        tool,
                        words(tool, dl::pieCombineUnder),
                        combine_text,
                        move || Some(tool.t(if combine_ok.get() { dl::pieCombineHint } else { dl::qtCombineInvalid })().to_owned()),
                        bad,
                        marked(true, bad),
                        Some("decimal"),
                    )
                })
            };
            view! {
                {radios(tool, "pie-shows", dl::pieShows, &[("counts", dl::barCounts), ("table", dl::barTable)], pies)}
                {list}
                {label_field}
                {column_choice(tool, words(tool, dl::qtBy), by_columns, by.into(), move |column| by.set(column), true, Some(Box::new(by_hint)))}
                {choice(tool, dl::categoryOrder, || ORDERS.to_vec(), order.into(), move |chosen| order.set(chosen), || None)}
                <fieldset class="field field--radios" aria-label=tool.t(dl::pieCombine)>
                    <label>
                        <input type="checkbox" prop:checked=move || combine.get() on:change=move |event| combine.set(event_target_checked(&event)) />
                        {tool.t(dl::pieCombine)}
                    </label>
                    {combine_field}
                </fieldset>
                {choice(
                    tool,
                    dl::pieLabels,
                    || vec![("percent", dl::pieLabelsPercent), ("count", dl::pieLabelsCount), ("both", dl::pieLabelsBoth)],
                    labels.into(),
                    move |chosen| labels.set(chosen),
                    || None,
                )}
            }
            .into_any()
        }),
    }
}
