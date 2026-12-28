//! A map of values over two sets of categories (P10): the heatmap, and the grid the correlogram
//! wraps. One cell for each pairing, filled by the band its value falls in, a sequential ramp for
//! low to high or a diverging one about a center; the value written in it when every value fits;
//! and a key that names each band's range. A value set in bold stands out from the rest, and a dot
//! in a cell's corner marks one that rests on few rows.

use super::axes::{clip, text_width};
use super::shapes::{Anchor, ColorRole, DIVERGING, Drawing, Shape};
use super::surface_plot::band_color;

/// One cell: its value, as drawn and as written, and its marks.
#[derive(Clone, Debug, Default)]
pub struct MapCell {
    pub value: Option<f64>,
    pub text: String,
    pub bold: bool,
    /// A dot in the corner.
    pub dotted: bool,
    pub tip: Option<String>,
    /// Left out altogether, as the correlogram's upper triangle is.
    pub blank: bool,
}

pub struct CategoryMapInput<'a> {
    pub title: String,
    pub label: String,
    pub row_title: String,
    pub column_title: String,
    pub key_title: String,
    pub rows: &'a [String],
    pub columns: &'a [String],
    /// cells[i][j]: row i from the top, column j from the left.
    pub cells: Vec<Vec<MapCell>>,
    pub breaks: &'a [f64],
    /// Whether the bands diverge from the middle one.
    pub diverging: bool,
    /// Each band's range in words, lowest first: one more than the breaks.
    pub bands: Vec<String>,
}

const WIDTH: f64 = 640.0;
const FONT: f64 = 12.0;
const SMALL: f64 = 11.0;
const KEY_ROOM: f64 = 122.0;
/// The cells' height, and the most the grid takes.
const TALLEST: f64 = 34.0;
const MOST_HEIGHT: f64 = 600.0;

/// The band a value falls in: how many breaks it reaches.
pub fn band_of(value: f64, breaks: &[f64]) -> usize {
    breaks.iter().filter(|b| value >= **b).count()
}

/// A band's color: spread over the sequential ramp, or over each arm of the diverging one.
pub fn color_of(band: usize, breaks: usize, diverging: bool) -> ColorRole {
    if !diverging {
        return band_color(band, breaks + 1);
    }
    let arm = breaks / 2;
    if arm == 0 {
        return ColorRole::Div5;
    }
    let steps = |k: usize| ((k * 4 + arm / 2) / arm).min(4);
    if band >= arm { DIVERGING[4 + steps(band - arm)] } else { DIVERGING[4 - steps(arm - band)] }
}

/// The color text takes on a band's color, readable in light and dark mode.
pub fn ink_on(color: ColorRole) -> ColorRole {
    match color {
        ColorRole::Ramp4 => ColorRole::RampInk,
        ColorRole::Ramp5 | ColorRole::Ramp6 | ColorRole::Ramp7 => ColorRole::Paper,
        ColorRole::Div1 | ColorRole::Div2 | ColorRole::Div8 | ColorRole::Div9 => ColorRole::Paper,
        _ => ColorRole::Text,
    }
}

/// Which labels are written when they stand closer than `room`: one in every so many.
fn every(step: f64, room: f64) -> usize {
    (room / step).ceil().max(1.0) as usize
}

pub fn category_map_drawing(input: &CategoryMapInput) -> Option<Drawing> {
    let (nr, nc) = (input.rows.len(), input.columns.len());
    if nr == 0 || nc == 0 || input.cells.len() != nr || input.cells.iter().any(|row| row.len() != nc) {
        return None;
    }
    let mut shapes = Vec::new();
    // Room for the row names on the left, the row title beside them and the key on the right.
    let longest = |names: &[String]| names.iter().map(|name| text_width(name, SMALL)).fold(0.0, f64::max);
    let name_room = longest(input.rows).min(150.0);
    let left = 26.0 + name_room + 8.0;
    let right = WIDTH - KEY_ROOM - 14.0;
    let w = ((right - left) / nc as f64).min(110.0);
    let h = (MOST_HEIGHT / nr as f64).min(TALLEST);
    let right = left + w * nc as f64;
    let top = 34.0;
    let bottom = top + h * nr as f64;

    shapes.push(
        Shape::text(WIDTH / 2.0, 18.0, clip(&input.title, WIDTH - 16.0, FONT * 1.1), ColorRole::Text)
            .anchor(Anchor::Middle)
            .bold(true)
            .size(FONT * 1.1)
            .part("title"),
    );

    // The values are written only when every one of them fits its cell.
    let widest = |bold: bool| {
        input
            .cells
            .iter()
            .flatten()
            .filter(|cell| cell.bold == bold && !cell.blank)
            .map(|cell| text_width(&cell.text, SMALL))
            .fold(0.0, f64::max)
    };
    let written = widest(false).max(widest(true) * 1.06) <= w - 4.0 && h >= 14.0;
    let gap = if w.min(h) >= 6.0 { 1.0 } else { 0.0 };
    for (i, row) in input.cells.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if cell.blank {
                continue;
            }
            let (x, y) = (left + w * j as f64, top + h * i as f64);
            let color = cell.value.map(|value| color_of(band_of(value, input.breaks), input.breaks.len(), input.diverging));
            shapes.push(match color {
                Some(color) => Shape::rect(x, y, w, h, Some(color), ColorRole::Paper, gap).part("cell").maybe_tip(cell.tip.clone()),
                None => {
                    Shape::rect(x + gap, y + gap, (w - 2.0 * gap).max(0.0), (h - 2.0 * gap).max(0.0), None, ColorRole::Grid, gap.max(0.25))
                        .part("empty")
                        .maybe_tip(cell.tip.clone())
                }
            });
            let ink = color.map_or(ColorRole::Muted, ink_on);
            if written && !cell.text.is_empty() {
                shapes.push(
                    Shape::text(x + w / 2.0, y + h / 2.0 + SMALL * 0.35, cell.text.clone(), ink)
                        .anchor(Anchor::Middle)
                        .size(SMALL)
                        .bold(cell.bold)
                        .part("value"),
                );
            }
            if cell.dotted && w.min(h) >= 9.0 {
                shapes.push(Shape::circle(x + w - 4.5, y + 4.5, 1.8, Some(ink), ink, 0.0).part("few"));
            }
        }
    }

    // The row names, thinned when the rows are closer than a line of text.
    let step = every(h, SMALL * 1.15);
    for (i, name) in input.rows.iter().enumerate().step_by(step) {
        shapes.push(
            Shape::text(left - 6.0, top + h * (i as f64 + 0.5) + SMALL * 0.35, clip(name, name_room, SMALL), ColorRole::Text)
                .anchor(Anchor::End)
                .size(SMALL)
                .part("row-name"),
        );
    }
    // The column names, upright when they fit, else written upward.
    let level = longest(input.columns) <= w - 4.0;
    let column_room = if level { SMALL * 1.4 } else { longest(input.columns).min(120.0) + 6.0 };
    let step = if level { 1 } else { every(w, SMALL * 1.15) };
    for (j, name) in input.columns.iter().enumerate().step_by(step) {
        let x = left + w * (j as f64 + 0.5);
        shapes.push(
            if level {
                Shape::text(x, bottom + SMALL * 1.3, name.clone(), ColorRole::Text).anchor(Anchor::Middle)
            } else {
                Shape::text(x + SMALL * 0.35, bottom + 6.0, clip(name, 120.0, SMALL), ColorRole::Text).anchor(Anchor::End).rotate(-90.0)
            }
            .size(SMALL)
            .part("column-name"),
        );
    }
    let mut height = bottom + column_room + 6.0;
    if !input.column_title.is_empty() {
        height += FONT * 1.4;
        shapes.push(
            Shape::text((left + right) / 2.0, height - 4.0, clip(&input.column_title, (right - left).max(160.0), FONT), ColorRole::Text)
                .anchor(Anchor::Middle)
                .part("column-title"),
        );
    }
    if !input.row_title.is_empty() {
        shapes.push(
            Shape::text(15.0, (top + bottom) / 2.0, clip(&input.row_title, (bottom - top).max(60.0), FONT), ColorRole::Text)
                .anchor(Anchor::Middle)
                .rotate(-90.0)
                .part("row-title"),
        );
    }

    // The key, the highest band on top.
    let key = right.max(left) + 16.0;
    shapes.push(
        Shape::text(key, top + SMALL, clip(&input.key_title, WIDTH - key - 4.0, SMALL), ColorRole::Text)
            .anchor(Anchor::Start)
            .size(SMALL)
            .part("key-title"),
    );
    let last = input.breaks.len();
    for (at, band) in (0..=last).rev().enumerate() {
        let name = input.bands.get(band).cloned().unwrap_or_default();
        let y = top + SMALL * 1.7 + at as f64 * 19.0;
        shapes.push(
            Shape::rect(key, y, 14.0, 14.0, Some(color_of(band, last, input.diverging)), ColorRole::Axis, 0.5)
                .part("key-swatch")
                .tip(name.clone()),
        );
        shapes.push(
            Shape::text(key + 20.0, y + 11.0, clip(&name, WIDTH - key - 24.0, SMALL), ColorRole::Muted)
                .anchor(Anchor::Start)
                .size(SMALL)
                .part("key-label"),
        );
    }
    let key_bottom = top + SMALL * 1.7 + (last + 1) as f64 * 19.0;
    Some(Drawing { width: WIDTH, height: height.max(key_bottom + 6.0), label: input.label.clone(), font_size: FONT, shapes })
}
