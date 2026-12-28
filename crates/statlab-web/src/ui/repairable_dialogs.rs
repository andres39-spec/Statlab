//! Stat › Reliability/Survival › Repairable systems (P11): each system's age at its repairs, the
//! column that tells a repair from the end of a system's watch (with the value for the latter, read
//! from the column when it can be), which system each row is about, groups to compare, what each
//! repair cost, the model with its method, the level, the ages to give the estimates at and how far
//! ahead to expect repairs.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::basic_tests::label;
use statlab_report::scripts::repairable::{MOST_GROUPS, ended_value};

use super::analyses::{group_count, hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{field_of, level_of, read};
use super::power_dialogs::{field, read_list};
use super::tools::{Form, Hint, Tool, choice, column_choice, empty, marked, radios, text_box};

/// The most ages to give the estimates at.
const MOST_AGES: usize = 50;

/// What the status column says: no column, the value it takes for the end of a watch, one that must
/// be typed, or too many values.
#[derive(Clone, PartialEq)]
enum Status {
    None,
    Reads(String),
    Ask,
    Many(usize),
}

/// Repairable systems.
pub(crate) fn repairable(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    let time = tool.start("time", initial.first().map_or(-1, |&index| index as i64));
    let status = tool.start("status", -1_i64);
    let ended = tool.start("ended", String::new());
    let system = tool.start("system", -1_i64);
    let group = tool.start("group", -1_i64);
    let cost = tool.start("cost", -1_i64);
    let model = tool.start("model", "power-law");
    let method = tool.start("method", "ml");
    let (level_text, level) = level_of(tool);
    let at_text = tool.start("at", String::new());
    let at = read_list(tool, at_text, |age| age.is_finite() && age > 0.0, dl::repairAtInvalid);
    let ahead_text = tool.start("ahead", String::new());
    let ahead = read(tool, ahead_text, |ahead| ahead > 0.0, dl::repairAheadInvalid);

    let ending = Memo::new(move |_| {
        let column = status.get();
        if column < 0 {
            return Status::None;
        }
        let worksheet = &tool.worksheet().worksheet;
        let labels: Vec<Option<String>> = worksheet.columns[column as usize].values.iter().map(label).collect();
        let mut seen: Vec<&String> = labels.iter().flatten().collect();
        seen.sort();
        seen.dedup();
        if seen.len() > 2 {
            return Status::Many(seen.len());
        }
        ended_value(&labels).map_or(Status::Ask, Status::Reads)
    });
    let ending_ok = Signal::derive(move || match ending.get() {
        Status::None | Status::Reads(_) => true,
        Status::Ask => ended.with(|text| !trim(text).is_empty()),
        Status::Many(_) => false,
    });
    let groups_many = Memo::new(move |_| {
        let count = if group.get() < 0 { 0 } else { group_count(&tool.worksheet().worksheet, group.get()) };
        (count > MOST_GROUPS).then_some(count)
    });
    let at_bad = Signal::derive(move || at.with(|(values, error)| error.is_some() || values.as_ref().is_some_and(|v| v.len() > MOST_AGES)));
    let can_submit = Signal::derive(move || {
        time.get() >= 0
            && ending_ok.get()
            && groups_many.get().is_none()
            && !at_bad.get()
            && ahead.with(|(_, error)| error.is_none())
            && level.with(|(value, _)| value.is_some())
    });
    // A column chosen in one place leaves the others: the time first, then in the dialog's order.
    let singles = [time, status, system, group, cost];
    Effect::new(move |_| {
        let chosen = singles.map(|signal| signal.get());
        for (i, signal) in singles.iter().enumerate().skip(1) {
            if chosen[i] >= 0 && chosen[..i].contains(&chosen[i]) {
                signal.set(-1);
            }
        }
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let typed = trim(&ended.get_untracked()).to_owned();
            let given = status.get_untracked() >= 0 && !typed.is_empty();
            tool.run(json!({
                "time": time.get_untracked(),
                "status": status.get_untracked(),
                "ended": if given { json!(typed) } else { Value::Null },
                "system": system.get_untracked(),
                "group": group.get_untracked(),
                "cost": cost.get_untracked(),
                "model": model.get_untracked(),
                "method": method.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "at": at.get_untracked().0.unwrap_or_default(),
                "ahead": ahead.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            // The columns of `from` that no part before `own` holds.
            let free = move |from: Vec<usize>, own: usize| {
                Signal::derive(move || {
                    let taken: Vec<i64> = singles[..own].iter().map(|signal| signal.get()).collect();
                    from.iter().copied().filter(|&index| !taken.contains(&(index as i64))).collect::<Vec<_>>()
                })
            };
            let status_hint: Hint = Some(Box::new(move || match ending.get() {
                Status::Many(count) => tool.say(dl::repairEndedTooMany, &[("count", &count.to_string())]),
                _ => tool.t(dl::repairStatusHint)().to_owned(),
            }));
            let ended_part = move || {
                matches!(ending.get(), Status::Reads(_) | Status::Ask).then(|| {
                    let bad = Signal::derive(move || !ending_ok.get());
                    let hint = move || {
                        Some(match ending.get() {
                            Status::Reads(value) => tool.say(dl::coxCensoredHint, &[("value", &value)]),
                            _ => tool.t(dl::repairEndedAsk)().to_owned(),
                        })
                    };
                    text_box(tool, words(tool, dl::repairEnded), ended, hint, bad, marked(false, bad), None)
                })
            };
            let group_hint: Hint = Some(Box::new(move || {
                groups_many.get().map_or_else(
                    || tool.t(dl::repairGroupHint)().to_owned(),
                    |count| tool.say(dl::repairGroupsMany, &[("count", &count.to_string()), ("max", &MOST_GROUPS.to_string())]),
                )
            }));
            let at_problem = Signal::derive(move || {
                at_bad.get().then(|| at.with(|(_, error)| error.clone()).unwrap_or_else(|| tool.t(dl::repairAtInvalid)().to_owned()))
            });
            let method_part = move || {
                (model.get() == "power-law").then(|| {
                    choice(
                        tool,
                        dl::repairMethod,
                        || {
                            vec![
                                ("ml", dl::repairMethodMl),
                                ("conditional", dl::repairMethodConditional),
                                ("least-squares", dl::repairMethodLs),
                            ]
                        },
                        method.into(),
                        move |chosen| method.set(chosen),
                        move || Some(tool.t(dl::repairMethodHint)().to_owned()),
                    )
                })
            };
            view! {
                {column_choice(tool, words(tool, dl::repairTime), Signal::stored(usable.clone()), time.into(), move |chosen| time.set(chosen), false, hint(tool, dl::repairTimeHint))}
                {column_choice(tool, words(tool, dl::repairStatus), free(all.clone(), 1), status.into(), move |chosen| status.set(chosen), true, status_hint)}
                {ended_part}
                {column_choice(tool, words(tool, dl::repairSystem), free(all.clone(), 2), system.into(), move |chosen| system.set(chosen), true, hint(tool, dl::repairSystemHint))}
                {column_choice(tool, words(tool, dl::repairGroup), free(all.clone(), 3), group.into(), move |chosen| group.set(chosen), true, group_hint)}
                {column_choice(tool, words(tool, dl::repairCost), free(usable.clone(), 4), cost.into(), move |chosen| cost.set(chosen), true, hint(tool, dl::repairCostHint))}
                {radios(tool, "repair-model", dl::repairModel, &[("power-law", dl::repairModelPower), ("poisson", dl::repairModelPoisson)], model)}
                {method_part}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {field(tool, dl::repairAt, at_text, at_problem, Some(dl::repairAtHint))}
                {field_of(tool, dl::repairAhead, ahead_text, ahead, Some(dl::repairAheadHint), false)}
            }
            .into_any()
        }),
    }
}
