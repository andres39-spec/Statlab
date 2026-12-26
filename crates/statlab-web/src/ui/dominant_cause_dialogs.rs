//! Stat › Dominant-Cause Tools › Components search, Variables search and Concentration chart (P5):
//! the runs of a search as four columns (stage, what was swapped and the two results), and the
//! defects of a concentration chart by zone or by position on a grid.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{hint, numeric_columns, other_columns, whole_number, words};
use super::gage_dialogs::{number_box, number_reader};
use super::tools::{Form, Tool, column_choice, empty, radios, text_box};

/// The numeric columns other than those chosen in `not`.
fn numeric_but(numeric: &[usize], not: Vec<i64>) -> Vec<usize> {
    numeric.iter().copied().filter(|&index| !not.contains(&(index as i64))).collect()
}

/// The dialog of a components search or a variables search.
fn search(tool: Tool, variables: bool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let used = tool.used_columns();
    let at = |i: usize| numeric.get(i).map_or(-1, |&index| index as i64);
    let stage = tool.start("stage", at(0));
    let best = tool.start("best", at(1));
    let worst = tool.start("worst", at(2));
    let name = tool.start("name", used.iter().copied().find(|index| !numeric.contains(index)).map_or(-1, |index| index as i64));
    let can_submit = Signal::derive(move || {
        let columns = [stage.get(), name.get(), best.get(), worst.get()];
        columns.iter().all(|&c| c >= 0) && columns.iter().enumerate().all(|(i, a)| columns[i + 1..].iter().all(|b| a != b))
    });
    let (swapped, best_words, best_hint, worst_words, worst_hint) = if variables {
        (dl::dcdSetting, dl::dcdBestSettings, dl::dcdBestSettingsHint, dl::dcdMarginalSettings, dl::dcdMarginalSettingsHint)
    } else {
        (dl::dcdPart, dl::dcdBestUnit, dl::dcdBestUnitHint, dl::dcdWorstUnit, dl::dcdWorstUnitHint)
    };
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "stage": stage.get_untracked(),
                "name": name.get_untracked(),
                "best": best.get_untracked(),
                "worst": worst.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.len() < 3 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let choices = |not: Vec<RwSignal<i64>>| {
                let numeric = numeric.clone();
                Signal::derive(move || numeric_but(&numeric, not.iter().map(|c| c.get()).collect()))
            };
            let names = Signal::derive(move || other_columns(tool, &[stage.get(), best.get(), worst.get()]));
            view! {
                {column_choice(tool, words(tool, dl::dcdStage), choices(vec![best, worst, name]), stage.into(), move |c| stage.set(c), false, hint(tool, dl::dcdStageHint))}
                {column_choice(tool, words(tool, swapped), names, name.into(), move |c| name.set(c), false, hint(tool, dl::dcdSwappedHint))}
                {column_choice(tool, words(tool, best_words), choices(vec![stage, worst, name]), best.into(), move |c| best.set(c), false, hint(tool, best_hint))}
                {column_choice(tool, words(tool, worst_words), choices(vec![stage, best, name]), worst.into(), move |c| worst.set(c), false, hint(tool, worst_hint))}
                <p class="tool__note">{tool.t(dl::dcdSearchNote)}</p>
            }
            .into_any()
        }),
    }
}

/// Stat › Dominant-Cause Tools › Components search.
pub(crate) fn components_search(tool: Tool) -> Form {
    search(tool, false)
}

/// Stat › Dominant-Cause Tools › Variables search.
pub(crate) fn variables_search(tool: Tool) -> Form {
    search(tool, true)
}

fn any(_: f64) -> Option<Localized> {
    None
}

/// A whole number field read on each change, within `min` and `max`.
fn whole_in(text: RwSignal<String>, min: f64, max: f64) -> Memo<Option<f64>> {
    Memo::new(move |_| text.with(|text| whole_number(text, min).filter(|&value| value <= max)))
}

/// Stat › Dominant-Cause Tools › Concentration chart: defects by zone (with optional counts and
/// areas) or by position on a grid laid over the part.
pub(crate) fn concentration(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let used = tool.used_columns();
    let grid = tool.start_from(false, |saved| Some(saved.get("layout")? == "grid"));
    let first_text = used.iter().copied().find(|index| !numeric.contains(index));
    let zones = tool.start("zones", first_text.or_else(|| used.first().copied()).map_or(-1, |index| index as i64));
    let x = tool.start("x", numeric.first().map_or(-1, |&index| index as i64));
    let y = tool.start("y", numeric.get(1).map_or(-1, |&index| index as i64));
    let counts = tool.start("counts", -1i64);
    let areas = tool.start("areas", -1i64);
    let columns_text = tool.start("columns", "4".to_owned());
    let rows_text = tool.start("rows", "3".to_owned());
    let seed_text = tool.start("seed", "1".to_owned());
    let simulations_text = tool.start("simulations", "10000".to_owned());
    let (x_from_text, x_to_text, y_from_text, y_to_text) = (
        tool.start("xFrom", String::new()),
        tool.start("xTo", String::new()),
        tool.start("yFrom", String::new()),
        tool.start("yTo", String::new()),
    );
    let (x_from, x_to, y_from, y_to) = (
        number_reader(tool, x_from_text, any),
        number_reader(tool, x_to_text, any),
        number_reader(tool, y_from_text, any),
        number_reader(tool, y_to_text, any),
    );
    let columns_number = whole_in(columns_text, 1.0, 100.0);
    let rows_number = whole_in(rows_text, 1.0, 100.0);
    let seed = whole_in(seed_text, 0.0, 9_007_199_254_740_991.0);
    let simulations = whole_in(simulations_text, 100.0, 1_000_000.0);
    // Each extent given in full and in order, or not at all; the problem of the second field.
    let extent_error = |from: Memo<(Option<f64>, Option<String>)>,
                        from_text: RwSignal<String>,
                        to: Memo<(Option<f64>, Option<String>)>,
                        to_text: RwSignal<String>| {
        Signal::derive(move || {
            if let Some(error) = to.with(|(_, error)| error.clone()).or_else(|| from.with(|(_, error)| error.clone())) {
                return Some(error);
            }
            let blank = |text: RwSignal<String>| text.with(|text| statlab_data::js::trim(text).is_empty());
            match (from.get().0, to.get().0) {
                (Some(a), Some(b)) if a < b => None,
                _ if blank(from_text) && blank(to_text) => None,
                _ => Some(tool.t(dl::dcdExtentOrder)().to_owned()),
            }
        })
    };
    let x_error = extent_error(x_from, x_from_text, x_to, x_to_text);
    let y_error = extent_error(y_from, y_from_text, y_to, y_to_text);
    let can_submit = Signal::derive(move || {
        let counts = counts.get();
        let numbers = seed.get().is_some() && simulations.get().is_some();
        if grid.get() {
            let (x, y) = (x.get(), y.get());
            let cells = columns_number.get().zip(rows_number.get()).is_some_and(|(c, r)| c * r >= 2.0);
            x >= 0
                && y >= 0
                && x != y
                && counts != x
                && counts != y
                && cells
                && x_error.with(Option::is_none)
                && y_error.with(Option::is_none)
                && numbers
        } else {
            let (zones, areas) = (zones.get(), areas.get());
            zones >= 0 && counts != zones && (areas < 0 || (areas != zones && areas != counts)) && numbers
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let is_grid = grid.get_untracked();
            let edge = |read: Memo<(Option<f64>, Option<String>)>| read.get_untracked().0.map_or(Value::Null, |value| json!(value));
            tool.run(json!({
                "layout": if is_grid { "grid" } else { "zones" },
                "zones": if is_grid { -1 } else { zones.get_untracked() },
                "x": if is_grid { x.get_untracked() } else { -1 },
                "y": if is_grid { y.get_untracked() } else { -1 },
                "counts": counts.get_untracked(),
                "areas": if is_grid { -1 } else { areas.get_untracked() },
                "columns": columns_number.get_untracked().unwrap_or(4.0),
                "rows": rows_number.get_untracked().unwrap_or(3.0),
                "xFrom": if is_grid { edge(x_from) } else { Value::Null },
                "xTo": if is_grid { edge(x_to) } else { Value::Null },
                "yFrom": if is_grid { edge(y_from) } else { Value::Null },
                "yTo": if is_grid { edge(y_to) } else { Value::Null },
                "seed": seed.get_untracked().unwrap_or(1.0),
                "simulations": simulations.get_untracked().unwrap_or(10000.0),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let numeric_choices = |not: Vec<RwSignal<i64>>| {
                let numeric = numeric.clone();
                Signal::derive(move || numeric_but(&numeric, not.iter().map(|c| c.get()).collect()))
            };
            let zone_columns = Signal::derive(move || other_columns(tool, &[counts.get(), areas.get()]));
            let whole_field = move |label: Localized, text: RwSignal<String>, value: Memo<Option<f64>>, note: Localized| {
                let bad = Signal::derive(move || value.with(Option::is_none));
                let shown = move || Some(tool.t(if bad.get() { dl::dcdWholeInvalid } else { note })().to_owned());
                text_box(tool, words(tool, label), text, shown, bad, super::tools::marked(false, bad), Some("numeric"))
            };
            let zones_fields = {
                let counts_choices = numeric_choices(vec![zones, areas]);
                let areas_choices = numeric_choices(vec![zones, counts]);
                move || {
                    view! {
                        {column_choice(tool, words(tool, dl::dcdZone), zone_columns, zones.into(), move |c| zones.set(c), false, hint(tool, dl::dcdZoneHint))}
                        {column_choice(tool, words(tool, dl::dcdCounts), counts_choices, counts.into(), move |c| counts.set(c), true, hint(tool, dl::dcdCountsHint))}
                        {column_choice(tool, words(tool, dl::dcdAreas), areas_choices, areas.into(), move |c| areas.set(c), true, hint(tool, dl::dcdAreasHint))}
                    }
                }
            };
            let grid_fields = {
                let (x_choices, y_choices, counts_choices) =
                    (numeric_choices(vec![y, counts]), numeric_choices(vec![x, counts]), numeric_choices(vec![x, y]));
                move || {
                    view! {
                        {column_choice(tool, words(tool, dl::dcdX), x_choices, x.into(), move |c| x.set(c), false, None)}
                        {column_choice(tool, words(tool, dl::dcdY), y_choices, y.into(), move |c| y.set(c), false, None)}
                        {column_choice(tool, words(tool, dl::dcdCounts), counts_choices, counts.into(), move |c| counts.set(c), true, hint(tool, dl::dcdCountsHint))}
                        {whole_field(dl::dcdColumns, columns_text, columns_number, dl::dcdCellsHint)}
                        {whole_field(dl::dcdRows, rows_text, rows_number, dl::dcdCellsHint)}
                        {number_box(tool, dl::dcdXFrom, x_from_text, Signal::derive(move || x_from.with(|(_, e)| e.clone())), None)}
                        {number_box(tool, dl::dcdXTo, x_to_text, x_error, Some(dl::dcdExtentHint))}
                        {number_box(tool, dl::dcdYFrom, y_from_text, Signal::derive(move || y_from.with(|(_, e)| e.clone())), None)}
                        {number_box(tool, dl::dcdYTo, y_to_text, y_error, Some(dl::dcdExtentHint))}
                    }
                }
            };
            view! {
                {radios(tool, "concentration-layout", dl::dcdLayout, &[(false, dl::dcdZones), (true, dl::dcdGrid)], grid)}
                {move || if grid.get() { grid_fields().into_any() } else { zones_fields().into_any() }}
                {whole_field(dl::dcdSeed, seed_text, seed, dl::dcdSeedHint)}
                {whole_field(dl::dcdSimulations, simulations_text, simulations, dl::dcdSimulationsHint)}
                <p class="tool__note">{tool.t(dl::dcdNoPicture)}</p>
            }
            .into_any()
        }),
    }
}
