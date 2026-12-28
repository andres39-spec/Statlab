//! Stat › Reliability/Survival › Create stability study worksheet (P11): the sheet of a study of
//! batches in storage, one row per value to be measured, time by time, with an empty column for the
//! response. The tests of one time can be shuffled (Fisher and Yates's shuffle on StatLab's seeded
//! generator), so no batch is always measured first.

use statlab_core::random::{Random, create_random};

use crate::operations::store_column;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};

/// The most a study takes, as its analysis does.
pub const MOST_BATCHES: usize = 100;
pub const MOST_TIMES: usize = 100;
pub const MOST_TESTS: usize = 20;

/// Whether a study can be written: a batch, two times at least in rising order from 0 on, and a
/// test of each batch at each of them.
pub fn study_ok(batches: usize, times: &[f64], tests: usize) -> bool {
    (1..=MOST_BATCHES).contains(&batches)
        && (2..=MOST_TIMES).contains(&times.len())
        && times.iter().all(|time| time.is_finite() && *time >= 0.0)
        && times.windows(2).all(|pair| pair[0] < pair[1])
        && (1..=MOST_TESTS).contains(&tests)
}

/// The rows, as places of the batch and of the time: the times in turn, and at each one every
/// batch's tests, in the batches' order or shuffled.
pub fn stability_rows(batches: usize, times: usize, tests: usize, shuffled: Option<u32>) -> Vec<(usize, usize)> {
    let mut random = shuffled.map(create_random);
    let mut rows = Vec::with_capacity(batches * times * tests);
    for time in 0..times {
        let mut here: Vec<(usize, usize)> = (0..batches).flat_map(|batch| std::iter::repeat_n((batch, time), tests)).collect();
        if let Some(random) = &mut random {
            for i in (1..here.len()).rev() {
                let j = ((random.next() * (i + 1) as f64).floor() as usize).min(i);
                here.swap(i, j);
            }
        }
        rows.extend(here);
    }
    rows
}

/// The names of the four columns the worksheet gets.
pub struct StabilityNames<'a> {
    pub run: &'a str,
    pub batch: &'a str,
    pub time: &'a str,
    pub response: &'a str,
}

/// The worksheet with the study's rows in four new columns after its last used one.
pub fn add_stability_worksheet(
    worksheet: &Worksheet,
    rows: &[(usize, usize)],
    batches: &[String],
    times: &[f64],
    names: &StabilityNames,
) -> Worksheet {
    let numeric = |name: &str, values: Vec<Option<Value>>| Column { name: name.to_owned(), kind: ColumnType::Numeric, values };
    let columns = [
        numeric(names.run, (1..=rows.len()).map(|k| Some(Value::Number(k as f64))).collect()),
        Column {
            name: names.batch.to_owned(),
            kind: ColumnType::Text,
            values: rows.iter().map(|(batch, _)| batches.get(*batch).cloned().map(Value::Text)).collect(),
        },
        numeric(names.time, rows.iter().map(|(_, time)| times.get(*time).copied().map(Value::Number)).collect()),
        numeric(names.response, vec![None; rows.len()]),
    ];
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}
