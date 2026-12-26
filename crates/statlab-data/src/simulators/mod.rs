//! Help › Simulators (P10): virtual processes that write real readings into the worksheet, so
//! people practice with StatLab's own tools before they touch the real machine: a machining line
//! to watch with control charts (`line.rs`), a gauge to judge with a gage study (`gage.rs`) and a
//! catapult to learn with a designed experiment (`catapult.rs`).
//!
//! Each process is decided by its seed: what is hidden in it (when an insert chips, how an
//! operator reads, how strong the band is) and the noise of every part, reading and shot, whatever
//! the learner does and in whatever order. So a teacher gives a class one seed, everyone meets the
//! same process, and what differs is what each one did. What the learner did is a short list of
//! acts, and running them again gives the same state, which is how the interface keeps a run
//! between visits.

pub mod catapult;
pub mod gage;
pub mod line;
pub mod saved;

use statlab_core::pymath::normal_inv_cdf;
use statlab_core::random::{Random, SeededRandom, create_random};

use crate::operations::store_column;
use crate::worksheet::{Column, Worksheet, used_column_count};

/// Uniform and normal draws from a seed. Each simulator has its own stream, so the same seed does
/// not repeat one simulator's luck in another.
pub(crate) struct Draws(SeededRandom);

impl Draws {
    pub fn new(seed: u32, stream: u32) -> Draws {
        Draws(create_random(seed ^ stream))
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.0.next()
    }

    /// A standard normal value, by the inverse of its distribution, so each takes one uniform draw.
    pub fn normal(&mut self) -> f64 {
        normal_inv_cdf(self.0.next())
    }

    /// A whole number from `low` to `high`, both included.
    pub fn whole(&mut self, low: usize, high: usize) -> usize {
        low + ((self.0.next() * (high - low + 1) as f64) as usize).min(high - low)
    }

    pub fn sign(&mut self) -> f64 {
        if self.0.next() < 0.5 { -1.0 } else { 1.0 }
    }
}

/// `value` to the nearest `1 / parts` (a gauge that reads thousandths has 1000 parts to the unit),
/// as the double closest to that decimal.
pub(crate) fn to_parts(value: f64, parts: f64) -> f64 {
    (value * parts).round() / parts
}

/// The mean of some values.
pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The standard deviation of some values about their mean, dividing by one less than how many.
pub fn deviation(values: &[f64]) -> f64 {
    let center = mean(values);
    (values.iter().map(|x| (x - center).powi(2)).sum::<f64>() / (values.len() as f64 - 1.0)).sqrt()
}

/// Write a run's columns into the worksheet. `names` are the names its columns got when they were
/// first written, empty before that. While all of them are there the rows from `from` on are written
/// into them, so what the user did to the other rows stays; otherwise (the first time, or once a
/// column was renamed or deleted) the whole run goes into new columns after the last used one.
/// Gives the new worksheet and the columns' names in it.
pub fn write_run(worksheet: &Worksheet, columns: &[Column], names: &[String], from: usize) -> (Worksheet, Vec<String>) {
    let find = |name: &String| worksheet.columns.iter().position(|column| column.name == *name);
    let places: Vec<usize> = names.iter().filter_map(find).collect();
    let same_kinds = places.len() == columns.len()
        && places
            .iter()
            .zip(columns)
            .all(|(&at, column)| worksheet.columns[at].kind == column.kind || worksheet.columns[at].values.is_empty());
    if !names.is_empty() && same_kinds {
        let mut next = worksheet.clone();
        // Rows taken back with Undo come back with the next ones.
        let from = places.iter().map(|&at| worksheet.columns[at].values.len()).min().unwrap_or(0).min(from);
        for (&at, column) in places.iter().zip(columns) {
            let there = &mut next.columns[at];
            there.kind = column.kind;
            there.values.resize(there.values.len().max(column.values.len()), None);
            for (row, value) in column.values.iter().enumerate().skip(from) {
                there.values[row].clone_from(value);
            }
        }
        return (next, names.to_vec());
    }
    let at = used_column_count(worksheet);
    let next = columns.iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column.clone()));
    let names = (0..columns.len()).map(|j| next.columns[at + j].name.clone()).collect();
    (next, names)
}
