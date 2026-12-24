//! The concentration chart's map (P5): a grid of cells over the part, X across and Y up, each cell
//! filled with its step of the sequential ramp by its count, the count written in it, and a key
//! that names each step's range of counts. The densest cells are the darkest, so where defects pile
//! up shows at a glance.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, frame};
use super::shapes::{Anchor, ColorRole, Drawing, RAMP, Shape};

/// A cell's tooltip, by its column and row.
pub type CellTip<'a> = &'a dyn Fn(usize, usize) -> String;

pub struct HeatmapInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub key_title: String,
    pub label: String,
    /// The cells' edges along X and along Y, rising.
    pub x_edges: &'a [f64],
    pub y_edges: &'a [f64],
    /// counts[j][i]: the cell in column i and row j (row 0 at the bottom).
    pub counts: &'a [Vec<f64>],
    pub decimal: Decimal,
    pub tip: CellTip<'a>,
}

const WIDTH: f64 = 640.0;
const FONT: f64 = 12.0;
const KEY_ROOM: f64 = 120.0;

/// The ramp's step for a count: 0 in the lightest, the largest in the darkest, the rest spread
/// evenly between.
pub fn step_of(count: f64, most: f64) -> usize {
    let last = RAMP.len() - 1;
    if most <= 0.0 || count <= 0.0 {
        return 0;
    }
    (1 + ((count / most) * (last as f64 - 1.0)).round() as usize).min(last)
}

fn count_text(count: f64) -> String {
    statlab_data::js::number_to_string(count)
}

pub fn heatmap_drawing(input: &HeatmapInput) -> Drawing {
    let (nx, ny) = (input.x_edges.len().saturating_sub(1), input.y_edges.len().saturating_sub(1));
    let height = 440.0;
    let (x_lo, x_hi) = (input.x_edges[0], input.x_edges[nx]);
    let (y_lo, y_hi) = (input.y_edges[0], input.y_edges[ny]);
    let mut options =
        FrameOptions::new(WIDTH, height, FONT, AxisSpec::linear(x_lo, x_hi, 0.0), AxisSpec::linear(y_lo, y_hi, 0.0), input.decimal);
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.grid = false;
    options.right_room = Some(KEY_ROOM);
    let f = frame(&options);
    let most = input.counts.iter().flatten().copied().fold(0.0f64, f64::max);
    let mut shapes = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let count = input.counts.get(j).and_then(|row| row.get(i)).copied().unwrap_or(0.0);
            let (left, right) = (f.x(input.x_edges[i]), f.x(input.x_edges[i + 1]));
            let (top, bottom) = (f.y(input.y_edges[j + 1]), f.y(input.y_edges[j]));
            let step = step_of(count, most);
            shapes.push(
                Shape::rect(left, top, right - left, bottom - top, Some(RAMP[step]), ColorRole::Paper, 1.0)
                    .part("cell")
                    .tip((input.tip)(i, j)),
            );
            // The count, light on the dark steps; left out when the cells are too small to hold it.
            if right - left >= 18.0 && bottom - top >= 14.0 {
                let ink = if step >= 4 { ColorRole::Paper } else { ColorRole::Text };
                shapes.push(
                    Shape::text((left + right) / 2.0, (top + bottom) / 2.0 + FONT * 0.35, count_text(count), ink)
                        .anchor(Anchor::Middle)
                        .size(FONT * 0.92)
                        .part("count"),
                );
            }
        }
    }
    shapes.extend(f.shapes.iter().cloned());

    // The key: each step with the counts it holds, darkest on top.
    let (left, top) = (f.right + 16.0, f.top);
    let small = FONT * 0.92;
    shapes.push(
        Shape::text(left, top + small, clip(&input.key_title, KEY_ROOM - 8.0, small), ColorRole::Text)
            .anchor(Anchor::Start)
            .size(small)
            .part("key-title"),
    );
    let last = RAMP.len() - 1;
    let mut row = 0.0;
    for step in (0..=last).rev() {
        // The counts that fall in this step.
        let name = if step == 0 {
            "0".to_owned()
        } else if most <= 0.0 {
            continue;
        } else {
            let span = most / (last as f64 - 1.0);
            let lo = ((step as f64 - 1.5) * span).max(0.0);
            let hi = ((step as f64 - 0.5) * span).min(most);
            if hi <= lo || hi <= 0.0 {
                continue;
            }
            let digits = if most >= 20.0 { 0 } else { 1 };
            let f = |v: f64| statlab_data::js::to_fixed(v, digits);
            if step == last { format!("{} – {}", f(lo), count_text(most)) } else { format!("{} – {}", f(lo), f(hi)) }
        };
        let y = top + small * 1.6 + row * 20.0;
        shapes.push(Shape::rect(left, y, 14.0, 14.0, Some(RAMP[step]), ColorRole::Axis, 0.5).part("key-swatch").tip(name.clone()));
        shapes.push(Shape::text(left + 20.0, y + 11.0, name, ColorRole::Muted).anchor(Anchor::Start).size(small).part("key-label"));
        row += 1.0;
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}
