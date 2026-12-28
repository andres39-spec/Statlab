//! Stat › Dominant-Cause Tools › Pre-Control and Stat › Quality Tools › OEE calculator (P5): a
//! column of readings in production order against the specification; and the planned time, the
//! losses, the ideal cycle time and the counts of each shift, day or line, or of one period.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{initial_columns, numeric_columns, words};
use super::gage_dialogs::{number_box, number_reader};
use super::remember::{either, given};
use super::tools::{Form, Tool, column_choice, empty, radios};

fn any(_: f64) -> Option<Localized> {
    None
}

fn not_negative(value: f64) -> Option<Localized> {
    (!(value >= 0.0 && value.is_finite())).then_some(dl::oedNotNegative)
}

fn positive(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value.is_finite())).then_some(dl::oedPositive)
}

/// Pre-Control: the readings and the specification, with the target for one limit.
pub(crate) fn pre_control(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = tool.start("column", initial_columns(&numeric, tool).first().map_or(-1, |&c| c as i64));
    let lower_text = tool.start("lsl", String::new());
    let upper_text = tool.start("usl", String::new());
    let target_text = tool.start("target", String::new());
    let lower = number_reader(tool, lower_text, any);
    let upper = number_reader(tool, upper_text, any);
    let target = number_reader(tool, target_text, any);
    let spec_error = Memo::new(move |_| {
        let ((lower, lower_error), (upper, upper_error)) = (lower.get(), upper.get());
        if let Some(error) = upper_error.or(lower_error) {
            return Some(error);
        }
        match (lower, upper) {
            (None, None) => Some(tool.t(dl::pcdNeedsLimit)().to_owned()),
            (Some(lower), Some(upper)) if upper <= lower => Some(tool.t(dl::gageSpecsOrder)().to_owned()),
            _ => None,
        }
    });
    let target_error = Memo::new(move |_| {
        let (value, error) = target.get();
        if error.is_some() {
            return error;
        }
        match (lower.get().0, upper.get().0) {
            (Some(_), Some(_)) if value.is_some() => Some(tool.t(dl::pcdTargetBoth)().to_owned()),
            (Some(l), None) if value.is_none_or(|t| t <= l) => Some(tool.t(dl::pcdTargetNeeded)().to_owned()),
            (None, Some(u)) if value.unwrap_or(0.0) >= u => Some(tool.t(dl::pcdTargetAbove)().to_owned()),
            _ => None,
        }
    });
    let can_submit = Signal::derive(move || column.get() >= 0 && spec_error.with(Option::is_none) && target_error.with(Option::is_none));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "column": column.get_untracked(),
                "lsl": lower.get_untracked().0,
                "usl": upper.get_untracked().0,
                "target": target.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let hint: super::tools::Hint = Some(Box::new(move || tool.t(dl::pcdColumnHint)().to_owned()));
            view! {
                {column_choice(tool, words(tool, dl::pcdColumn), columns, column.into(), move |chosen| column.set(chosen), false, hint)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::pcdSpec)}</legend>
                    {number_box(tool, dl::pcdLsl, lower_text, Signal::derive(move || lower.with(|(_, error)| error.clone())), None)}
                    {number_box(tool, dl::pcdUsl, upper_text, spec_error.into(), None)}
                    {number_box(tool, dl::pcdTarget, target_text, target_error.into(), Some(dl::pcdTargetHint))}
                </fieldset>
            }
            .into_any()
        }),
    }
}

type Read = Memo<(Option<f64>, Option<String>)>;

/// A number of the typed-in period, with its text and its reading.
#[derive(Clone, Copy)]
struct Typed {
    text: RwSignal<String>,
    read: Read,
}

/// `path` is where the settings keep it.
fn typed(tool: Tool, path: &str, check: fn(f64) -> Option<Localized>) -> Typed {
    let text = tool.start(path, String::new());
    Typed { text, read: number_reader(tool, text, check) }
}

impl Typed {
    fn value(&self) -> Option<f64> {
        self.read.get_untracked().0
    }
    fn error(self) -> Signal<Option<String>> {
        Signal::derive(move || self.read.with(|(_, error)| error.clone()))
    }
}

/// The OEE calculator: columns of each shift's times and counts, or one period's numbers.
pub(crate) fn oee(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let all = (0..tool.worksheet().worksheet.columns.len()).collect::<Vec<usize>>();
    let entry = tool.start("entry", if numeric.is_empty() { "numbers" } else { "columns" });
    let split = tool.start_from("one", |saved| {
        either(["breakdowns", "setups", "numbers.breakdowns", "numbers.setups"].iter().any(|path| given(saved, path)), "split", "one")
    });
    let time_unit = tool.start("timeUnit", "minutes");
    let cycle_unit = tool.start("cycleUnit", "seconds");
    let col = |path: &str| tool.start(path, -1_i64);
    let (labels, planned, downtime, breakdowns, setups, small_stops, cycle, total, good, startup) = (
        col("labels"),
        col("planned"),
        col("downtime"),
        col("breakdowns"),
        col("setups"),
        col("smallStops"),
        col("cycle"),
        col("total"),
        col("good"),
        col("startupRejects"),
    );
    let cycle_value = typed(tool, "cycleValue", positive);
    let (t_planned, t_downtime, t_breakdowns, t_setups, t_small) = (
        typed(tool, "numbers.planned", positive),
        typed(tool, "numbers.downtime", not_negative),
        typed(tool, "numbers.breakdowns", not_negative),
        typed(tool, "numbers.setups", not_negative),
        typed(tool, "numbers.smallStops", not_negative),
    );
    let (t_total, t_good, t_startup) = (
        typed(tool, "numbers.total", positive),
        typed(tool, "numbers.good", not_negative),
        typed(tool, "numbers.startupRejects", not_negative),
    );
    let cycle_error = Memo::new(move |_| {
        cycle_value.read.with(|(_, error)| error.clone()).or_else(|| {
            let has = cycle_value.read.with(|(value, _)| value.is_some());
            (!has && (entry.get() == "numbers" || cycle.get() < 0)).then(|| tool.t(dl::oedNeedsCycle)().to_owned())
        })
    });
    let good_error = Memo::new(move |_| {
        t_good.read.with(|(_, error)| error.clone()).or_else(|| match (t_good.read.get().0, t_total.read.get().0) {
            (Some(g), Some(t)) if g > t => Some(tool.t(dl::oedGoodOver)().to_owned()),
            _ => None,
        })
    });
    let downtime_error = Memo::new(move |_| {
        let down = if split.get() == "one" {
            t_downtime.read.get().0.unwrap_or(0.0)
        } else {
            t_breakdowns.read.get().0.unwrap_or(0.0) + t_setups.read.get().0.unwrap_or(0.0)
        };
        let error = if split.get() == "one" { t_downtime.read.get().1 } else { t_breakdowns.read.get().1.or(t_setups.read.get().1) };
        error.or_else(|| t_planned.read.get().0.filter(|&p| down >= p).map(|_| tool.t(dl::oedDowntimeOver)().to_owned()))
    });
    let can_submit = Signal::derive(move || {
        let cycle_ok = cycle_error.with(Option::is_none);
        if entry.get() == "numbers" {
            cycle_ok
                && t_planned.read.with(|(v, _)| v.is_some())
                && t_total.read.with(|(v, _)| v.is_some())
                && t_good.read.with(|(v, _)| v.is_some())
                && good_error.with(Option::is_none)
                && downtime_error.with(Option::is_none)
                && [t_small, t_startup].iter().all(|t| t.read.with(|(_, e)| e.is_none()))
        } else {
            cycle_ok && planned.get() >= 0 && total.get() >= 0 && good.get() >= 0
        }
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let one = split.get_untracked() == "one";
            let columns = entry.get_untracked() == "columns";
            let pick = |column: RwSignal<i64>, show: bool| if columns && show { column.get_untracked() } else { -1 };
            let number = |t: Typed, show: bool| if !columns && show { json!(t.value()) } else { Value::Null };
            tool.run(json!({
                "entry": entry.get_untracked(),
                "labels": pick(labels, true),
                "planned": pick(planned, true),
                "downtime": pick(downtime, one),
                "breakdowns": pick(breakdowns, !one),
                "setups": pick(setups, !one),
                "smallStops": pick(small_stops, true),
                "cycle": pick(cycle, true),
                "cycleValue": cycle_value.value(),
                "total": pick(total, true),
                "good": pick(good, true),
                "startupRejects": pick(startup, true),
                "numbers": {
                    "planned": number(t_planned, true),
                    "downtime": number(t_downtime, one),
                    "breakdowns": number(t_breakdowns, !one),
                    "setups": number(t_setups, !one),
                    "smallStops": number(t_small, true),
                    "total": number(t_total, true),
                    "good": number(t_good, true),
                    "startupRejects": number(t_startup, true),
                },
                "timeUnit": time_unit.get_untracked(),
                "cycleUnit": cycle_unit.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            let columns = Signal::stored(numeric.clone());
            let named = Signal::stored(all.clone());
            let pick = move |label: Localized, value: RwSignal<i64>, allow_none: bool, list: Signal<Vec<usize>>| {
                column_choice(tool, words(tool, label), list, value.into(), move |chosen| value.set(chosen), allow_none, None)
            };
            let by_columns = move || {
                (entry.get() == "columns").then(|| {
                    let losses = move || {
                        if split.get() == "one" {
                            pick(dl::oedDowntime, downtime, true, columns).into_any()
                        } else {
                            view! { {pick(dl::oedBreakdowns, breakdowns, true, columns)} {pick(dl::oedSetups, setups, true, columns)} }.into_any()
                        }
                    };
                    view! {
                        {pick(dl::oedLabels, labels, true, named)}
                        {pick(dl::oedPlanned, planned, false, columns)}
                        {losses}
                        {column_choice(tool, words(tool, dl::oedSmallStops), columns, small_stops.into(), move |chosen| small_stops.set(chosen), true, Some(Box::new(move || tool.t(dl::oedSmallStopsHint)().to_owned())))}
                        {pick(dl::oedCycle, cycle, true, columns)}
                        {pick(dl::oedTotal, total, false, columns)}
                        {pick(dl::oedGood, good, false, columns)}
                        {pick(dl::oedStartup, startup, true, columns)}
                    }
                })
            };
            let by_numbers = move || {
                (entry.get() == "numbers").then(|| {
                    let losses = move || {
                        if split.get() == "one" {
                            number_box(tool, dl::oedDowntime, t_downtime.text, downtime_error.into(), None)
                        } else {
                            view! {
                                {number_box(tool, dl::oedBreakdowns, t_breakdowns.text, t_breakdowns.error(), None)}
                                {number_box(tool, dl::oedSetups, t_setups.text, downtime_error.into(), None)}
                            }
                            .into_any()
                        }
                    };
                    view! {
                        {number_box(tool, dl::oedPlanned, t_planned.text, t_planned.error(), None)}
                        {losses}
                        {number_box(tool, dl::oedSmallStops, t_small.text, t_small.error(), Some(dl::oedSmallStopsHint))}
                        {number_box(tool, dl::oedTotal, t_total.text, t_total.error(), None)}
                        {number_box(tool, dl::oedGood, t_good.text, good_error.into(), None)}
                        {number_box(tool, dl::oedStartup, t_startup.text, t_startup.error(), None)}
                    }
                })
            };
            view! {
                {radios(tool, "oee-entry", dl::oedEntry, &[("columns", dl::oedColumns), ("numbers", dl::oedNumbers)], entry)}
                {radios(tool, "oee-losses", dl::oedLossesHow, &[("one", dl::oedDowntimeOne), ("split", dl::oedDowntimeSplit)], split)}
                {by_columns}
                {by_numbers}
                {number_box(tool, dl::oedCycleValue, cycle_value.text, cycle_error.into(), Some(dl::oedCycleHint))}
                {radios(tool, "oee-time", dl::oedTimeUnit, &[("minutes", dl::oedMinutes), ("hours", dl::oedHours), ("seconds", dl::oedSeconds)], time_unit)}
                {radios(tool, "oee-cycle", dl::oedCycleUnit, &[("seconds", dl::oedSeconds), ("minutes", dl::oedMinutes), ("hours", dl::oedHours)], cycle_unit)}
            }
            .into_any()
        }),
    }
}
