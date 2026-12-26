//! The correlogram (P10): every pair of variables' correlation as a grid of colored cells, blue for
//! two that move in opposite ways, orange for two that move together, pale near 0; as one triangle,
//! each pair once, or as the whole square with each variable's 1 against itself. A pair the test
//! finds is written in bold.
//!
//! (The correlogram of a time series against its own past is `correlogram.rs`.)

use super::category_map::{CategoryMapInput, MapCell, category_map_drawing};
use super::shapes::Drawing;

/// The breaks between the bands of r: a neutral one within ±0.2 and four each way.
pub const BREAKS: [f64; 8] = [-0.8, -0.6, -0.4, -0.2, 0.2, 0.4, 0.6, 0.8];

pub struct CorrelationMapInput<'a> {
    pub title: String,
    pub label: String,
    pub key_title: String,
    pub names: &'a [String],
    /// r[i][j] of the variables in the order drawn, the diagonal and pairs with no r left out.
    pub r: &'a [Vec<Option<f64>>],
    /// One triangle, below the diagonal, rather than the whole square.
    pub triangle: bool,
    pub bands: Vec<String>,
    /// How r is written.
    pub text: &'a dyn Fn(f64) -> String,
    pub bold: &'a dyn Fn(usize, usize) -> bool,
    /// Whether a pair takes a dot in its corner.
    pub dotted: &'a dyn Fn(usize, usize) -> bool,
    pub tip: &'a dyn Fn(usize, usize) -> String,
}

pub fn correlation_map_drawing(input: &CorrelationMapInput) -> Option<Drawing> {
    let k = input.names.len();
    if k < 2 || input.r.len() != k || input.r.iter().any(|row| row.len() != k) {
        return None;
    }
    // The triangle leaves out the first variable's row and the last one's column, which would be empty.
    let (rows, columns) = if input.triangle { (1..k, 0..k - 1) } else { (0..k, 0..k) };
    let cells = rows
        .clone()
        .map(|i| {
            columns
                .clone()
                .map(|j| {
                    if input.triangle && j >= i {
                        return MapCell { blank: true, ..MapCell::default() };
                    }
                    if i == j {
                        return MapCell { value: Some(1.0), text: "1".to_owned(), tip: Some(input.names[i].clone()), ..MapCell::default() };
                    }
                    let r = input.r[i][j];
                    MapCell {
                        value: r,
                        text: r.map(input.text).unwrap_or_default(),
                        bold: (input.bold)(i, j),
                        dotted: (input.dotted)(i, j),
                        tip: Some((input.tip)(i, j)),
                        ..MapCell::default()
                    }
                })
                .collect()
        })
        .collect();
    category_map_drawing(&CategoryMapInput {
        title: input.title.clone(),
        label: input.label.clone(),
        row_title: String::new(),
        column_title: String::new(),
        key_title: input.key_title.clone(),
        rows: &input.names[rows],
        columns: &input.names[columns],
        cells,
        breaks: &BREAKS,
        diverging: true,
        bands: input.bands.clone(),
    })
}
