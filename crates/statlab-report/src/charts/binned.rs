//! The binned scatterplot (P10): the rectangles or hexagons that hold points, colored by how many
//! on the sequential ramp, evenly or by the counts' logarithms, the empty ones blank; with the
//! least-squares line and, when asked, the mean of Y in each X bin with its standard error.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, frame, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, RAMP, Shape};

/// A bin's tooltip, by its place among the cells; a mean's, by its place among the means.
pub type Tip<'a> = &'a dyn Fn(usize) -> String;

pub struct BinnedInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub key_title: String,
    pub label: String,
    pub hexagons: bool,
    /// Whether the colors follow the counts' logarithms.
    pub log: bool,
    pub x_width: f64,
    pub y_width: f64,
    /// Each bin's centre and count.
    pub cells: &'a [(f64, f64, f64)],
    /// The least-squares line's intercept and slope.
    pub line: Option<(f64, f64)>,
    /// Each X bin's middle, the mean of Y in it and its standard error.
    pub means: &'a [(f64, f64, Option<f64>)],
    pub decimal: Decimal,
    pub tip: Tip<'a>,
    pub mean_tip: Tip<'a>,
}

const WIDTH: f64 = 680.0;
const HEIGHT: f64 = 460.0;
const FONT: f64 = 12.0;
const SMALL: f64 = 11.0;
const KEY_ROOM: f64 = 118.0;

/// The ramp's step for a count from 1 to the most, evenly or by its logarithm.
pub fn count_step(count: f64, most: f64, log: bool) -> usize {
    let last = RAMP.len();
    if most <= 1.0 {
        return last - 1;
    }
    let share = if log { count.ln() / most.ln() } else { count / most };
    ((share * last as f64 - 1e-9).ceil().max(1.0) as usize).min(last) - 1
}

/// The counts each step of the ramp holds, lowest step first; none for a step no count takes.
pub fn step_counts(most: f64, log: bool) -> Vec<Option<(f64, f64)>> {
    let mut from = 1.0;
    (0..RAMP.len())
        .map(|step| {
            if from > most || count_step(from, most, log) != step {
                return None;
            }
            // The largest whole count still in this step, by halving.
            let (mut low, mut high) = (from, most);
            while low < high {
                let middle = ((low + high) / 2.0).ceil();
                if count_step(middle, most, log) <= step { low = middle } else { high = middle - 1.0 }
            }
            let found = Some((from, low));
            from = low + 1.0;
            found
        })
        .collect()
}

fn whole(value: f64) -> String {
    statlab_data::js::number_to_string(value)
}

pub fn binned_drawing(input: &BinnedInput) -> Drawing {
    let (half_x, half_y) = (input.x_width / 2.0, if input.hexagons { input.y_width * 2.0 / 3.0 } else { input.y_width / 2.0 });
    let ends = |at: fn(&(f64, f64, f64)) -> f64, half: f64| {
        let low = input.cells.iter().map(at).fold(f64::INFINITY, f64::min);
        let high = input.cells.iter().map(at).fold(f64::NEG_INFINITY, f64::max);
        (low - half, high + half)
    };
    let ((x_lo, x_hi), (y_lo, y_hi)) = (ends(|c| c.0, half_x), ends(|c| c.1, half_y));
    let mut options =
        FrameOptions::new(WIDTH, HEIGHT, FONT, AxisSpec::linear(x_lo, x_hi, 0.02), AxisSpec::linear(y_lo, y_hi, 0.02), input.decimal);
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.right_room = Some(KEY_ROOM);
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    let most = input.cells.iter().map(|c| c.2).fold(1.0, f64::max);
    let (w, h) = ((f.x(input.x_width) - f.x(0.0)).abs(), (f.y(0.0) - f.y(input.y_width)).abs());
    // A thin outline keeps neighbours of one step apart, until the bins are too small for it.
    let edge = if w.min(h) >= 9.0 { 0.8 } else { 0.0 };
    for (k, &(x, y, count)) in input.cells.iter().enumerate() {
        let step = count_step(count, most, input.log);
        let (cx, cy) = (f.x(x), f.y(y));
        let shape = if input.hexagons {
            let (a, b) = (w / 2.0, h / 3.0);
            let corners =
                vec![[cx, cy - 2.0 * b], [cx + a, cy - b], [cx + a, cy + b], [cx, cy + 2.0 * b], [cx - a, cy + b], [cx - a, cy - b]];
            Shape::polygon(corners, RAMP[step], ColorRole::Paper, edge)
        } else {
            Shape::rect(cx - w / 2.0, cy - h / 2.0, w, h, Some(RAMP[step]), ColorRole::Paper, edge)
        };
        shapes.push(shape.part("bin").tip((input.tip)(k)));
        let text = whole(count);
        if w >= text_width(&text, SMALL) + 4.0 && h >= SMALL + 4.0 && input.means.is_empty() {
            let ink = if step >= 4 { ColorRole::Paper } else { ColorRole::Text };
            shapes.push(Shape::text(cx, cy + SMALL * 0.35, text, ink).anchor(Anchor::Middle).size(SMALL).part("count"));
        }
    }

    if let Some((intercept, slope)) = input.line {
        // The part of the line inside the bins' region.
        let (mut from, mut to) = (x_lo, x_hi);
        if slope != 0.0 {
            let (a, b) = ((y_lo - intercept) / slope, (y_hi - intercept) / slope);
            (from, to) = (from.max(a.min(b)), to.min(a.max(b)));
        }
        if from < to {
            let at = |x: f64| f.y((intercept + slope * x).clamp(y_lo, y_hi));
            shapes.push(Shape::line(f.x(from), at(from), f.x(to), at(to), ColorRole::Curve, 2.0).dash(true).part("fit"));
        }
    }
    if !input.means.is_empty() {
        let points: Vec<_> = input.means.iter().map(|m| [f.x(m.0), f.y(m.1)]).collect();
        if points.len() > 1 {
            shapes.push(Shape::path(points.clone(), ColorRole::Text, 1.4).part("means"));
        }
        for (k, (mean, point)) in input.means.iter().zip(&points).enumerate() {
            if let Some(se) = mean.2 {
                shapes.push(Shape::line(point[0], f.y(mean.1 - se), point[0], f.y(mean.1 + se), ColorRole::Text, 1.4).part("mean-se"));
            }
            shapes.push(
                Shape::circle(point[0], point[1], 3.6, Some(ColorRole::Paper), ColorRole::Text, 1.6).part("mean").tip((input.mean_tip)(k)),
            );
        }
    }

    // The key: each step with the counts it holds, the most on top.
    let left = f.right + 14.0;
    shapes.push(
        Shape::text(left, f.top + SMALL, clip(&input.key_title, KEY_ROOM - 16.0, SMALL), ColorRole::Text)
            .anchor(Anchor::Start)
            .size(SMALL)
            .part("key-title"),
    );
    for (row, (step, held)) in
        step_counts(most, input.log).into_iter().enumerate().rev().filter_map(|(step, held)| Some((step, held?))).enumerate()
    {
        let y = f.top + SMALL * 1.7 + row as f64 * 20.0;
        let name = if held.0 == held.1 { whole(held.0) } else { format!("{} – {}", whole(held.0), whole(held.1)) };
        shapes.push(Shape::rect(left, y, 14.0, 14.0, Some(RAMP[step]), ColorRole::Axis, 0.5).part("key-swatch").tip(name.clone()));
        shapes.push(Shape::text(left + 20.0, y + 11.0, name, ColorRole::Muted).anchor(Anchor::Start).size(SMALL).part("key-label"));
    }
    Drawing { width: WIDTH, height: HEIGHT, label: input.label.clone(), font_size: FONT, shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_names_each_count_once() {
        for log in [false, true] {
            for most in [1.0, 2.0, 5.0, 7.0, 8.0, 660.0, 123_457.0] {
                let steps = step_counts(most, log);
                let mut next = 1.0;
                for (low, high) in steps.iter().flatten() {
                    assert_eq!(*low, next, "{most} {log}");
                    next = high + 1.0;
                }
                assert_eq!(next, most + 1.0, "{most} {log}");
                assert_eq!(count_step(most, most, log), 6);
            }
        }
        assert_eq!(count_step(1.0, 700.0, false), 0);
        assert_eq!(count_step(1.0, 700.0, true), 0);
        // 100 of 700 are in the first seventh by count, and near the top by the logarithm.
        assert_eq!((count_step(100.0, 700.0, false), count_step(100.0, 700.0, true)), (0, 4));
    }
}
