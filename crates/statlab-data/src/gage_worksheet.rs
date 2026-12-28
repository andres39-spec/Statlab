//! Stat › Quality Tools › Gage study › Create gage R&R study worksheet (P3c): the run sheet of a
//! crossed study, one row per reading, saying in which order which operator measures which part in
//! which trial, with an empty column for the reading.
//!
//! The standard order takes the trials in turn, each operator in turn within a trial and the parts
//! in turn within an operator. The run order is that order, or with the parts shuffled within each
//! operator and trial (so no operator can tell which part comes next, and the operators still take
//! turns), or with every run shuffled; the shuffles are Fisher and Yates's on StatLab's seeded
//! generator, so a seed gives the same sheet again.

use statlab_core::random::{Random, create_random};

use crate::operations::store_column;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};

/// The most runs one worksheet may hold.
pub const MOST_RUNS: usize = 100_000;
/// The most parts, operators and trials, as the studies take them.
pub const MOST_PARTS: usize = 500;
pub const MOST_OPERATORS: usize = 50;
pub const MOST_TRIALS: usize = 20;

/// How the runs are ordered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunOrder {
    /// The parts shuffled within each operator and trial.
    WithinOperators,
    /// Every run shuffled.
    All,
    /// The standard order.
    Standard,
}

/// One run: its place in the standard order and its trial, operator and part, each from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GageRun {
    pub standard: usize,
    pub trial: usize,
    pub operator: usize,
    pub part: usize,
}

/// Whether a study of this size can be written: at least two parts, one operator and one trial,
/// each within its limit, and at most `MOST_RUNS` runs.
pub fn study_size_ok(parts: usize, operators: usize, trials: usize) -> bool {
    (2..=MOST_PARTS).contains(&parts)
        && (1..=MOST_OPERATORS).contains(&operators)
        && (1..=MOST_TRIALS).contains(&trials)
        && parts * operators * trials <= MOST_RUNS
}

/// Fisher and Yates's shuffle, from the last item down.
fn shuffle<T>(items: &mut [T], random: &mut impl Random) {
    for i in (1..items.len()).rev() {
        let j = ((random.next() * (i + 1) as f64).floor() as usize).min(i);
        items.swap(i, j);
    }
}

/// The runs in the order they are to be taken.
pub fn gage_runs(parts: usize, operators: usize, trials: usize, order: RunOrder, seed: u32) -> Vec<GageRun> {
    let mut runs = Vec::with_capacity(parts * operators * trials);
    for trial in 0..trials {
        for operator in 0..operators {
            for part in 0..parts {
                runs.push(GageRun { standard: runs.len(), trial, operator, part });
            }
        }
    }
    let mut random = create_random(seed);
    match order {
        RunOrder::Standard => {}
        RunOrder::All => shuffle(&mut runs, &mut random),
        RunOrder::WithinOperators => {
            for block in runs.chunks_mut(parts) {
                shuffle(block, &mut random);
            }
        }
    }
    runs
}

/// Operators named A, B, … Z, then AA, AB and on, as columns are lettered.
pub fn operator_letters(operators: usize) -> Vec<String> {
    (0..operators)
        .map(|mut index| {
            let mut name = Vec::new();
            loop {
                name.push(b'A' + (index % 26) as u8);
                if index < 26 {
                    break;
                }
                index = index / 26 - 1;
            }
            name.reverse();
            String::from_utf8(name).unwrap_or_default()
        })
        .collect()
}

/// The names of the six columns the worksheet gets: the run order, the standard order, the part, the
/// operator, the trial and the reading.
pub struct GageColumnNames<'a> {
    pub run: &'a str,
    pub standard: &'a str,
    pub part: &'a str,
    pub operator: &'a str,
    pub trial: &'a str,
    pub measurement: &'a str,
}

/// The worksheet with the runs in six new columns after its last used one: the run order, the
/// standard order, the part (numbered from 1), the operator (by name), the trial (from 1) and an
/// empty column for the readings.
pub fn add_gage_worksheet(worksheet: &Worksheet, runs: &[GageRun], operator_names: &[String], names: &GageColumnNames) -> Worksheet {
    let number = |value: usize| Some(Value::Number(value as f64));
    let numeric = |name: &str, values: Vec<Option<Value>>| Column { name: name.to_owned(), kind: ColumnType::Numeric, values };
    let operator = |index: usize| operator_names.get(index).cloned().unwrap_or_else(|| (index + 1).to_string());
    let columns = [
        numeric(names.run, (1..=runs.len()).map(number).collect()),
        numeric(names.standard, runs.iter().map(|run| number(run.standard + 1)).collect()),
        numeric(names.part, runs.iter().map(|run| number(run.part + 1)).collect()),
        Column {
            name: names.operator.to_owned(),
            kind: ColumnType::Text,
            values: runs.iter().map(|run| Some(Value::Text(operator(run.operator)))).collect(),
        },
        numeric(names.trial, runs.iter().map(|run| number(run.trial + 1)).collect()),
        numeric(names.measurement, vec![None; runs.len()]),
    ];
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}
