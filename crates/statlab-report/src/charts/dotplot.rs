//! A dotplot (`src/charts/dotplot.ts`): one dot per value, stacked in narrow intervals along a
//! shared horizontal scale, one row of stacks per variable or group. When the tallest stack would
//! not fit, each dot stands for several values, and the drawing says how many.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, frame, max_of, min_of, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Shape};
use statlab_data::js;

pub struct DotStacks<'a> {
    /// The row's name, shown left of it when there are several rows.
    pub name: String,
    pub centers: Vec<f64>,
    pub counts: Vec<f64>,
    /// What one stack shows: its interval and count.
    pub tip: &'a dyn Fn(f64, f64) -> String,
}

pub struct DotplotInput<'a> {
    pub title: String,
    pub x_title: String,
    pub label: String,
    /// The width of the intervals.
    pub width: f64,
    pub rows: Vec<DotStacks<'a>>,
    pub decimal: Decimal,
}

const FONT: f64 = 12.0;
const WIDTH: f64 = 640.0;

pub fn dotplot_drawing(input: &DotplotInput) -> (Drawing, f64) {
    let several = input.rows.len() > 1;
    let centers = || input.rows.iter().flat_map(|row| row.centers.iter().copied());
    let lo = min_of(f64::INFINITY, centers()) - input.width / 2.0;
    let hi = max_of(f64::NEG_INFINITY, centers()) + input.width / 2.0;
    let label_room = if several {
        js::min(150.0, max_of(f64::NEG_INFINITY, input.rows.iter().map(|row| text_width(&row.name, FONT * 0.92))) + 14.0)
    } else {
        0.0
    };
    let layout = |height: f64| {
        let mut options = FrameOptions::new(
            WIDTH,
            height,
            FONT,
            AxisSpec::linear(lo, hi, 0.03),
            AxisSpec::Custom { lo: 0.0, hi: 1.0, ticks: Vec::new() },
            input.decimal,
        );
        options.title = Some(input.title.clone());
        options.x_title = Some(input.x_title.clone());
        options.grid = false;
        options.left_room = Some(if several { label_room + 6.0 } else { 14.0 });
        frame(&options)
    };
    // Dots as wide as an interval, between 3 and 10 units across; the horizontal scale does not
    // depend on the height, so a first layout gives their size.
    let probe = layout(400.0);
    let step = (probe.x(input.width) - probe.x(0.0)).abs();
    let d = js::max(3.0, js::min(10.0, step * 0.92));
    // Rows as tall as the tallest stack needs, within limits; past the limit each dot stands for several values.
    let tallest = max_of(1.0, input.rows.iter().flat_map(|row| row.counts.iter().copied()));
    let most = if several { js::max(44.0, js::min(150.0, 460.0 / input.rows.len() as f64)) } else { 240.0 };
    let per_dot = (tallest / js::max(1.0, ((most - 6.0) / d).floor())).ceil();
    let wanted = js::max(if several { 36.0 } else { 90.0 }, js::min(most, (tallest / per_dot).ceil() * d + 16.0));
    let margins = probe.top + (400.0 - probe.bottom);
    let height = js::round(margins + wanted * input.rows.len() as f64);
    let f = layout(height);
    let mut shapes = f.shapes.clone();
    let row_height = (f.bottom - f.top) / input.rows.len() as f64;

    for (r, row) in input.rows.iter().enumerate() {
        let base = f.top + row_height * (r + 1) as f64;
        if several {
            if r < input.rows.len() - 1 {
                shapes.push(Shape::line(f.left, base, f.right, base, ColorRole::Grid, 1.0).part("row-line"));
            }
            // The name level with the bottom dots, where the eye starts reading the row.
            shapes.push(
                Shape::text(f.left - 8.0, base - d / 2.0 - 1.0 + FONT * 0.32, clip(&row.name, label_room, FONT * 0.92), ColorRole::Text)
                    .part("row-label")
                    .anchor(Anchor::End)
                    .size(FONT * 0.92),
            );
        }
        // The values are counted stack by stack, each stack from the bottom up.
        let mut first = 0;
        for (i, center) in row.centers.iter().enumerate() {
            let count = row.counts.get(i).copied().unwrap_or(f64::NAN);
            let dots = (count / per_dot).ceil();
            let tip = (row.tip)(*center, count);
            let mut k = 0.0;
            while k < dots {
                let (x, y) = (f.x(*center), base - d / 2.0 - 1.0 - k * d);
                let values = (k * per_dot) as usize..(js::min((k + 1.0) * per_dot, count)) as usize;
                shapes.push(
                    Shape::circle(x, y, d / 2.0 - 0.4, Some(ColorRole::Point), ColorRole::Paper, 0.4)
                        .part("dot")
                        .tip(tip.clone())
                        .stands_for(r, values.map(|value| (first + value, x, y))),
                );
                k += 1.0;
            }
            first += count as usize;
        }
    }
    (Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }, per_dot)
}
