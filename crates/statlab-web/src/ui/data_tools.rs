//! The Data menu's dialogs and Calc › Make patterned data, a translation of v1's
//! `src/tools/DataTools.tsx`: each reads the worksheet as it opened, and on OK hands the page its
//! change, made by statlab-data's operations, with the line to log.

use std::collections::HashSet;
use std::rc::Rc;

use leptos::prelude::*;
use statlab_data::format::{column_label, display_number};
use statlab_data::formula::evaluate_formula;
use statlab_data::operations::{
    DatePart, Pattern, RecodeRule, SortKey, StackOptions, change_column_type, extract_date_part, filter_rows, parse_row_list,
    patterned_values, recode_column, sort_rows, stack_columns, store_column, unstack_column,
};
use statlab_data::parse::parse_number;
use statlab_data::worksheet::{Column, ColumnType, Value, row_count, used_column_count};
use statlab_report::i18n::{Localized, plural, strings as ui};

use super::sheet::{locale_compare, natural_order};
use super::tools::{Form, LogText, TYPE_LABELS, Tool, column_list, column_select, empty, field, formula_message, shows, type_name};

/// `index` if it is one of `columns`, or else the first of them.
fn inside(index: usize, columns: &[usize]) -> usize {
    if columns.contains(&index) { index } else { columns.first().copied().unwrap_or(0) }
}

/// A hint for a field, following the language.
fn hint(tool: Tool, text: Localized) -> Option<Box<dyn Fn() -> String + Send + Sync>> {
    Some(Box::new(move || tool.t(text)().to_owned()))
}

/// A text box bound to `value`.
fn text_input(tool: Tool, label: Localized, value: RwSignal<String>, hint_text: Option<Localized>, class: &str, decimal: bool) -> AnyView {
    field(
        tool,
        move || tool.t(label)().to_owned(),
        hint_text.and_then(|text| hint(tool, text)),
        class,
        move |id, described_by| {
            view! {
                <input
                    id=id
                    aria-describedby=described_by
                    inputmode=decimal.then_some("decimal")
                    use:shows=move || value.get()
                    on:input=move |event| value.set(event_target_value(&event))
                />
            }
            .into_any()
        },
    )
}

/// A radio button bound to whether `value` is `when`.
fn radio(tool: Tool, value: RwSignal<bool>, when: bool, label: Localized) -> impl IntoView {
    view! {
        <label>
            <input type="radio" prop:checked=move || value.get() == when on:change=move |_| value.set(when) />
            {tool.t(label)}
        </label>
    }
}

// ---- Sort -------------------------------------------------------------------------------

pub(crate) fn sort(tool: Tool) -> Form {
    let columns = tool.used_columns();
    let chosen = tool.start_columns("columns", columns.clone());
    let keys = [
        (tool.start_column("first", inside(tool.left, &columns) as i64), tool.start("firstDescending", false)),
        (tool.start_column("second", -1), tool.start("secondDescending", false)),
        (tool.start_column("third", -1), tool.start("thirdDescending", false)),
    ];
    let active = move || {
        keys.iter()
            .filter(|(column, _)| column.get() >= 0)
            .map(|(column, descending)| SortKey { column: column.get() as usize, descending: descending.get() })
            .collect::<Vec<_>>()
    };
    let has_columns = !columns.is_empty();
    Form {
        wide: false,
        can_submit: Signal::derive(move || has_columns && !chosen.with(Vec::is_empty) && !active().is_empty()),
        submit: Rc::new(move || {
            let (chosen, active) = (chosen.get_untracked(), untrack(active));
            let keys: Vec<String> =
                active.iter().map(|key| format!("{} {}", tool.column_title(key.column), if key.descending { '↓' } else { '↑' })).collect();
            let log = LogText::Text(
                plural(chosen.len() as f64, ui::logSortedOne, ui::logSorted),
                vec![("count", tool.count(chosen.len() as f64)), ("keys", keys.join(", "))],
            );
            let natural = natural_order();
            tool.apply(move |worksheet| sort_rows(worksheet, &chosen, &active, &natural), log);
        }),
        submit_label: None,
        body: Box::new(move || {
            if columns.is_empty() {
                return empty(tool, ui::worksheetEmpty);
            }
            let rows = keys
                .iter()
                .enumerate()
                .map(|(i, &(column, descending))| {
                    let label = if i == 0 { ui::sortBy } else { ui::sortThenBy };
                    let order = field(
                        tool,
                        move || tool.t(ui::order)().to_owned(),
                        None,
                        "",
                        move |id, _| {
                            view! {
                                <select id=id on:change=move |event| descending.set(event_target_value(&event) == "desc")>
                                    <option value="asc" prop:selected=move || !descending.get()>{tool.t(ui::ascending)}</option>
                                    <option value="desc" prop:selected=move || descending.get()>{tool.t(ui::descending)}</option>
                                </select>
                            }
                            .into_any()
                        },
                    );
                    view! {
                        <div class="tool__row">
                            {column_select(tool, move || tool.t(label)().to_owned(), columns.clone(), column, i > 0, None)} {order}
                        </div>
                    }
                })
                .collect_view();
            view! {
                {column_list(tool, move || tool.t(ui::sortColumns)().to_owned(), columns.clone(), chosen, None, Signal::stored(false))}
                {rows}
            }
            .into_any()
        }),
    }
}

// ---- Subset ------------------------------------------------------------------------------

/// Which rows the choice matches, or why it cannot be used yet.
#[derive(Clone, PartialEq)]
enum Match {
    Nothing,
    Problem(String),
    Rows(Vec<bool>),
}

pub(crate) fn subset(tool: Tool) -> Form {
    let keep = tool.start("keep", true);
    let by_condition = tool.start("byCondition", true);
    let condition = tool.start("condition", String::new());
    let rows = tool.start("rows", String::new());
    let total = row_count(&tool.worksheet().worksheet);
    let matched = Memo::new(move |_| {
        if by_condition.get() {
            let text = condition.get();
            if text.trim().is_empty() {
                return Match::Nothing;
            }
            let sheet = tool.worksheet();
            return match evaluate_formula(&text, &sheet.worksheet, &locale_compare) {
                Err(error) => Match::Problem(formula_message(&error, tool.lang.get())),
                Ok(result) if result.kind != ColumnType::Numeric => Match::Problem(tool.say(ui::conditionNotLogical, &[])),
                Ok(result) => {
                    let at = |row: usize| if result.values.len() == 1 { result.values.first() } else { result.values.get(row) };
                    Match::Rows((0..total).map(|row| matches!(at(row), Some(Some(Value::Number(x))) if *x != 0.0)).collect())
                }
            };
        }
        let text = rows.get();
        if text.trim().is_empty() {
            return Match::Nothing;
        }
        match parse_row_list(&text) {
            None => Match::Problem(tool.say(ui::badRowNumbers, &[])),
            Some(list) => {
                let set: HashSet<u64> = list.into_iter().collect();
                Match::Rows((0..total).map(|row| set.contains(&(row as u64))).collect())
            }
        }
    });
    let kept = Memo::new(move |_| {
        let keep = keep.get();
        matched.with(|matched| match matched {
            Match::Rows(rows) => Some(rows.iter().filter(|matches| **matches == keep).count()),
            _ => None,
        })
    });
    Form {
        wide: false,
        can_submit: Signal::derive(move || kept.get().is_some()),
        submit: Rc::new(move || {
            let Match::Rows(rows) = matched.get_untracked() else { return };
            let keep = keep.get_untracked();
            let log = LogText::Text(
                ui::logSubset,
                vec![("kept", tool.count(kept.get_untracked().unwrap_or(0) as f64)), ("total", tool.count(total as f64))],
            );
            tool.apply(move |worksheet| filter_rows(worksheet, |row| rows.get(row).copied().unwrap_or(false) == keep), log);
        }),
        submit_label: None,
        body: Box::new(move || {
            if total == 0 {
                return empty(tool, ui::worksheetEmpty);
            }
            let condition_field = move || {
                field(
                    tool,
                    move || tool.t(ui::condition)().to_owned(),
                    hint(tool, ui::conditionHint),
                    "field--wide",
                    move |id, described_by| {
                        view! {
                            <input
                                id=id
                                data-autofocus=""
                                aria-describedby=described_by
                                class="tool__code"
                                spellcheck="false"
                                use:shows=move || condition.get()
                                on:input=move |event| condition.set(event_target_value(&event))
                            />
                        }
                        .into_any()
                    },
                )
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(ui::subsetBy)}</legend>
                    {radio(tool, by_condition, true, ui::byCondition)}
                    {radio(tool, by_condition, false, ui::byRowNumbers)}
                </fieldset>
                {move || {
                    if by_condition.get() {
                        condition_field()
                    } else {
                        text_input(tool, ui::rowNumbers, rows, Some(ui::rowNumbersHint), "field--wide", false)
                    }
                }}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(ui::subsetAction)}</legend>
                    {radio(tool, keep, true, ui::keepRows)}
                    {radio(tool, keep, false, ui::deleteTheseRows)}
                </fieldset>
                <p class="tool__preview" role="status">
                    {move || match (matched.get(), kept.get()) {
                        (Match::Problem(problem), _) => problem,
                        (_, Some(kept)) => {
                            let (kept, total) = (tool.count(kept as f64), tool.count(total as f64));
                            tool.say(ui::subsetPreview, &[("kept", &kept), ("total", &total)])
                        }
                        _ => String::new(),
                    }}
                </p>
            }
            .into_any()
        }),
    }
}

// ---- Stack and unstack ---------------------------------------------------------------------

pub(crate) fn stack(tool: Tool) -> Form {
    let columns = tool.used_columns();
    let selected: Vec<usize> = columns.iter().copied().filter(|i| *i >= tool.left && *i <= tool.right).collect();
    let chosen = tool.start_columns("columns", if selected.len() > 1 { selected } else { columns.clone() });
    let lang = tool.lang.get_untracked();
    let name = tool.start("name", ui::stackedDefault.get(lang).to_owned());
    let keep_sources = tool.start("keepSources", true);
    let sources_name = tool.start("sourcesName", ui::sourcesDefault.get(lang).to_owned());
    let target = used_column_count(&tool.worksheet().worksheet);
    let regional = tool.regional;
    Form {
        wide: false,
        can_submit: Signal::derive(move || !chosen.with(Vec::is_empty)),
        submit: Rc::new(move || {
            let chosen = chosen.get_untracked();
            let options = StackOptions {
                target,
                subscripts: keep_sources.get_untracked().then_some(target + 1),
                names: [name.get_untracked(), sources_name.get_untracked()],
            };
            let log = LogText::Text(
                plural(chosen.len() as f64, ui::logStackedOne, ui::logStacked),
                vec![("count", tool.count(chosen.len() as f64)), ("target", column_label(target, None))],
            );
            tool.apply(move |worksheet| stack_columns(worksheet, &chosen, &options, regional), log);
        }),
        submit_label: None,
        body: Box::new(move || {
            if columns.is_empty() {
                return empty(tool, ui::worksheetEmpty);
            }
            let checkbox = view! {
                <label class="field field--check">
                    <input type="checkbox" prop:checked=move || keep_sources.get() on:change=move |event| keep_sources.set(event_target_checked(&event)) />
                    <span>{tool.t(ui::keepSources)}</span>
                </label>
            };
            view! {
                {column_list(tool, move || tool.t(ui::stackColumns)().to_owned(), columns.clone(), chosen, None, Signal::stored(false))}
                {text_input(tool, ui::stackedName, name, None, "", false)}
                {checkbox}
                {move || keep_sources.get().then(|| text_input(tool, ui::sourcesName, sources_name, None, "", false))}
            }
            .into_any()
        }),
    }
}

pub(crate) fn unstack(tool: Tool) -> Form {
    let columns = tool.used_columns();
    let sheet = tool.worksheet();
    let start = inside(tool.left, &columns);
    let text = |i: &&usize| sheet.worksheet.columns.get(**i).is_some_and(|column| column.kind == ColumnType::Text);
    let first_by =
        columns.iter().filter(|i| **i != start).find(text).or_else(|| columns.iter().find(|i| **i != start)).copied().unwrap_or(0);
    let values = tool.start_column("values", start as i64);
    let by = tool.start_column("by", first_by as i64);
    let at = used_column_count(&sheet.worksheet);
    let enough = columns.len() > 1;
    let regional = tool.regional;
    Form {
        wide: false,
        can_submit: Signal::derive(move || enough && values.get() != by.get()),
        submit: Rc::new(move || {
            let (values, by) = (values.get_untracked() as usize, by.get_untracked() as usize);
            let groups = unstack_column(&tool.worksheet().worksheet, values, by, at, regional).columns.len().saturating_sub(at);
            let log = LogText::Text(
                plural(groups as f64, ui::logUnstackedOne, ui::logUnstacked),
                vec![("source", tool.column_title(values)), ("count", tool.count(groups as f64))],
            );
            tool.apply(move |worksheet| unstack_column(worksheet, values, by, at, regional), log);
        }),
        submit_label: None,
        body: Box::new(move || {
            if !enough {
                return empty(tool, ui::worksheetEmpty);
            }
            view! {
                {column_select(tool, move || tool.t(ui::unstackValues)().to_owned(), columns.clone(), values, false, None)}
                {column_select(tool, move || tool.t(ui::unstackBy)().to_owned(), columns.clone(), by, false, hint(tool, ui::unstackHint))}
            }
            .into_any()
        }),
    }
}

// ---- Recode ------------------------------------------------------------------------------

pub(crate) fn recode(tool: Tool) -> Form {
    let columns = tool.used_columns();
    let column = tool.start_column("column", inside(tool.left, &columns) as i64);
    let rules = tool.start("rules", vec![(String::new(), String::new()); 3]);
    let replace = tool.start("replace", false);
    let active = move || {
        rules.with(|rules| {
            rules
                .iter()
                .filter(|(from, _)| !from.trim().is_empty())
                .map(|(from, to)| RecodeRule { from: from.clone(), to: to.clone() })
                .collect::<Vec<_>>()
        })
    };
    let has_columns = !columns.is_empty();
    let regional = tool.regional;
    Form {
        wide: true,
        can_submit: Signal::derive(move || has_columns && !active().is_empty()),
        submit: Rc::new(move || {
            let (column, replace, active) = (column.get_untracked() as usize, replace.get_untracked(), untrack(active));
            let sheet = tool.worksheet();
            let target = if replace { column } else { used_column_count(&sheet.worksheet) };
            let base = sheet.worksheet.columns.get(column).map(|column| column.name.clone()).filter(|name| !name.is_empty());
            let base = base.unwrap_or_else(|| column_label(column, None));
            let name = format!("{base}_{}", tool.t(ui::codedSuffix)());
            let log = LogText::Text(ui::logRecoded, vec![("source", tool.column_title(column)), ("target", column_label(target, None))]);
            tool.apply(
                move |worksheet| {
                    let recoded = recode_column(worksheet, column, &active, target, regional);
                    if replace {
                        return recoded;
                    }
                    let coded = Column { name: name.clone(), ..recoded.columns.get(target).cloned().unwrap_or_default() };
                    store_column(&recoded, target, coded)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            if columns.is_empty() {
                return empty(tool, ui::worksheetEmpty);
            }
            let rule_input = move |i: usize, to: bool| {
                let side = if to { ui::recodeTo } else { ui::recodeFrom };
                let label = move || {
                    let number = (i + 1).to_string();
                    format!("{}: {}", tool.say(ui::recodeRule, &[("number", &number)]), tool.t(side)())
                };
                view! {
                    <input
                        aria-label=label
                        use:shows=move || rules.with(|rules| rules.get(i).map(|(from, into)| if to { into.clone() } else { from.clone() }).unwrap_or_default())
                        on:input=move |event| {
                            let text = event_target_value(&event);
                            rules.update(|rules| {
                                if let Some(rule) = rules.get_mut(i) {
                                    if to { rule.1 = text } else { rule.0 = text }
                                }
                            });
                        }
                    />
                }
            };
            view! {
                {column_select(tool, move || tool.t(ui::fieldColumn)().to_owned(), columns.clone(), column, false, None)}
                <table class="tool__rules">
                    <caption class="field__hint">{tool.t(ui::recodeHint)}</caption>
                    <thead>
                        <tr>
                            <th scope="col">{tool.t(ui::recodeFrom)}</th>
                            <th scope="col">{tool.t(ui::recodeTo)}</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For each=move || 0..rules.with(Vec::len) key=|i| *i let:i>
                            <tr>
                                <td>{rule_input(i, false)}</td>
                                <td>{rule_input(i, true)}</td>
                            </tr>
                        </For>
                    </tbody>
                </table>
                <button type="button" class="button" on:click=move |_| rules.update(|rules| rules.push(Default::default()))>
                    {tool.t(ui::addRule)}
                </button>
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(ui::resultWhere)}</legend>
                    {radio(tool, replace, false, ui::inNewColumn)}
                    {radio(tool, replace, true, ui::replaceOriginal)}
                </fieldset>
            }
            .into_any()
        }),
    }
}

// ---- Change data type -----------------------------------------------------------------------

pub(crate) fn change_type(tool: Tool) -> Form {
    let columns = tool.used_columns();
    let column = tool.start_column("column", inside(tool.left, &columns) as i64);
    let kind_of = move |index: i64| {
        let sheet = tool.worksheet();
        usize::try_from(index).ok().and_then(|index| sheet.worksheet.columns.get(index)).map_or(ColumnType::Numeric, |column| column.kind)
    };
    let current = Memo::new(move |_| kind_of(column.get()));
    let to = tool.start("to", if current.get_untracked() == ColumnType::Text { ColumnType::Numeric } else { ColumnType::Text });
    let has_columns = !columns.is_empty();
    let regional = tool.regional;
    Form {
        wide: false,
        can_submit: Signal::derive(move || has_columns && to.get() != current.get()),
        submit: Rc::new(move || {
            let (column, to) = (column.get_untracked() as usize, to.get_untracked());
            let failed = change_column_type(&tool.worksheet().worksheet, column, to, regional).failed;
            let text =
                if failed > 0 { plural(failed as f64, ui::logChangedTypeFailedOne, ui::logChangedTypeFailed) } else { ui::logChangedType };
            let lang = tool.lang.get_untracked();
            let log = LogText::Text(
                text,
                vec![("column", tool.column_title(column)), ("type", type_name(to, lang)), ("failed", tool.count(failed as f64))],
            );
            tool.apply(move |worksheet| change_column_type(worksheet, column, to, regional).worksheet, log);
        }),
        submit_label: None,
        body: Box::new(move || {
            if columns.is_empty() {
                return empty(tool, ui::worksheetEmpty);
            }
            let current_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                let kind = type_name(current.get(), tool.lang.get());
                tool.say(ui::currentType, &[("type", &kind)])
            }));
            let select = field(
                tool,
                move || tool.t(ui::changeTo)().to_owned(),
                hint(tool, ui::changeTypeHint),
                "",
                move |id, described_by| {
                    let options = TYPE_LABELS
                        .iter()
                        .map(|&(kind, value, text)| {
                            view! {
                                <option value=value disabled=move || kind == current.get() prop:selected=move || to.get() == kind>
                                    {tool.t(text)}
                                </option>
                            }
                        })
                        .collect_view();
                    view! {
                        <select
                            id=id
                            aria-describedby=described_by
                            on:change=move |event| {
                                let value = event_target_value(&event);
                                to.set(TYPE_LABELS.iter().find(|(_, each, _)| *each == value).map_or(ColumnType::Text, |(kind, ..)| *kind));
                            }
                        >
                            {options}
                        </select>
                    }
                    .into_any()
                },
            );
            view! {
                {column_select(tool, move || tool.t(ui::fieldColumn)().to_owned(), columns.clone(), column, false, current_hint)}
                {select}
            }
            .into_any()
        }),
    }
}

// ---- Extract from date/time ------------------------------------------------------------------

const PART_LABELS: [(DatePart, &str, Localized); 10] = [
    (DatePart::Year, "year", ui::partYear),
    (DatePart::Quarter, "quarter", ui::partQuarter),
    (DatePart::Month, "month", ui::partMonth),
    (DatePart::Day, "day", ui::partDay),
    (DatePart::Weekday, "weekday", ui::partWeekday),
    (DatePart::Week, "week", ui::partWeek),
    (DatePart::Hour, "hour", ui::partHour),
    (DatePart::Minute, "minute", ui::partMinute),
    (DatePart::Second, "second", ui::partSecond),
    (DatePart::Date, "date", ui::partDate),
];

pub(crate) fn extract_date(tool: Tool) -> Form {
    let sheet = tool.worksheet();
    let columns: Vec<usize> = tool.used_columns().into_iter().filter(|i| sheet.worksheet.columns[*i].kind == ColumnType::Date).collect();
    let column = tool.start_column("column", inside(tool.left, &columns) as i64);
    let part = tool.start("part", 0usize);
    let has_columns = !columns.is_empty();
    Form {
        wide: false,
        can_submit: Signal::derive(move || has_columns),
        submit: Rc::new(move || {
            let (column, index) = (column.get_untracked() as usize, part.get_untracked());
            let sheet = tool.worksheet();
            let target = used_column_count(&sheet.worksheet);
            let lang = tool.lang.get_untracked();
            let short = ui::partNames.get(lang).split(',').nth(index).unwrap_or_default().to_owned();
            let base = sheet.worksheet.columns.get(column).map(|column| column.name.clone()).filter(|name| !name.is_empty());
            let name = format!("{}_{short}", base.unwrap_or_else(|| column_label(column, None)));
            let (part, _, label) = PART_LABELS[index];
            let log = LogText::Text(
                ui::logExtracted,
                vec![
                    ("part", label.get(lang).to_lowercase()),
                    ("source", tool.column_title(column)),
                    ("target", column_label(target, None)),
                ],
            );
            tool.apply(
                move |worksheet| {
                    let extracted = extract_date_part(worksheet, column, part, target);
                    let named = Column { name: name.clone(), ..extracted.columns.get(target).cloned().unwrap_or_default() };
                    store_column(&extracted, target, named)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            if columns.is_empty() {
                return empty(tool, ui::noDateColumns);
            }
            let select = field(
                tool,
                move || tool.t(ui::extractPart)().to_owned(),
                None,
                "",
                move |id, _| {
                    let options = PART_LABELS
                    .iter()
                    .enumerate()
                    .map(|(i, &(_, value, text))| view! { <option value=value prop:selected=move || part.get() == i>{tool.t(text)}</option> })
                    .collect_view();
                    view! {
                        <select
                            id=id
                            on:change=move |event| {
                                let value = event_target_value(&event);
                                part.set(PART_LABELS.iter().position(|(_, each, _)| *each == value).unwrap_or(0));
                            }
                        >
                            {options}
                        </select>
                    }
                    .into_any()
                },
            );
            view! {
                {column_select(tool, move || tool.t(ui::fieldColumn)().to_owned(), columns.clone(), column, false, None)}
                {select}
            }
            .into_any()
        }),
    }
}

// ---- Make patterned data ----------------------------------------------------------------------

pub(crate) fn pattern(tool: Tool) -> Form {
    let fields =
        [("first", "1"), ("last", "10"), ("step", "1"), ("each", "1"), ("list", "1")].map(|(path, text)| tool.start(path, text.to_owned()));
    let name = tool.start("name", String::new());
    let regional = tool.regional;
    let values = Memo::new(move |_| {
        let [first, last, step, each, list] = fields.map(|text| text.with(|text| parse_number(text, regional.decimal)));
        patterned_values(Pattern { first: first?, last: last?, step: step?, each_times: each?, list_times: list? })
    });
    let target = used_column_count(&tool.worksheet().worksheet);
    Form {
        wide: false,
        can_submit: Signal::derive(move || values.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some(values) = values.get_untracked() else { return };
            let log = LogText::Text(
                plural(values.len() as f64, ui::logPatternOne, ui::logPattern),
                vec![("count", tool.count(values.len() as f64)), ("target", column_label(target, None))],
            );
            let column = Column {
                name: name.get_untracked(),
                kind: ColumnType::Numeric,
                values: values.into_iter().map(|x| Some(Value::Number(x))).collect(),
            };
            tool.apply(move |worksheet| store_column(worksheet, target, column.clone()), log);
        }),
        submit_label: None,
        body: Box::new(move || {
            let input = move |i: usize, label: Localized| text_input(tool, label, fields[i], None, "", true);
            view! {
                <div class="tool__row">
                    {input(0, ui::patternFirst)} {input(1, ui::patternLast)} {input(2, ui::patternStep)}
                </div>
                <div class="tool__row">{input(3, ui::patternEach)} {input(4, ui::patternList)}</div>
                {text_input(tool, ui::newColumnName, name, None, "", false)}
                <p class="tool__preview" role="status">
                    {move || {
                        values.with(|values| match values {
                            None => tool.say(ui::patternInvalid, &[]),
                            Some(values) => {
                                let shown: Vec<String> = values.iter().take(12).map(|x| display_number(*x, regional)).collect();
                                let sample = shown.join(", ") + if values.len() > 12 { ", …" } else { "" };
                                let count = tool.count(values.len() as f64);
                                tool.say(plural(values.len() as f64, ui::patternPreviewOne, ui::patternPreview), &[("count", &count), ("sample", &sample)])
                            }
                        })
                    }}
                </p>
            }
            .into_any()
        }),
    }
}
