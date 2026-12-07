//! Time series plots (`src/charts/timeSeries.ts`): each series's values in worksheet order, joined
//! by lines, with a gap where a value is missing. The time axis counts 1, 2, 3… or shows a stamp
//! column's labels at round positions.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, frame, max_of, nice_ticks};
use super::shapes::{Anchor, ColorRole, Drawing, Point, SERIES, Shape};
use statlab_data::js;

pub struct TimeSeriesLine<'a> {
    pub name: String,
    pub values: Vec<Option<f64>>,
    /// Tooltip of a point: its position (or stamp) and value.
    pub tip: &'a dyn Fn(usize, f64) -> String,
}

pub struct TimeSeriesInput<'a> {
    pub title: String,
    pub subtitle: Option<String>,
    pub x_title: String,
    pub y_title: Option<String>,
    pub label: String,
    pub series: Vec<TimeSeriesLine<'a>>,
    /// Labels of the time axis, row by row; None to count 1, 2, 3…
    pub stamps: Option<Vec<String>>,
    pub decimal: Decimal,
}

/// Points get symbols up to this many per series; longer series are lines alone, which stay readable.
const SYMBOLS_UP_TO: usize = 150;

pub fn time_series_drawing(input: &TimeSeriesInput) -> Drawing {
    let width = 640.0;
    let plot_height = 360.0;
    let length = max_of(1.0, input.series.iter().map(|s| s.values.len() as f64));
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for s in &input.series {
        for value in s.values.iter().flatten() {
            if *value < lo {
                lo = *value;
            }
            if *value > hi {
                hi = *value;
            }
        }
    }
    if lo > hi {
        (lo, hi) = (0.0, 1.0);
    }
    let (d_lo, d_hi) = (1.0 - js::max(0.5, length * 0.02), length + js::max(0.5, length * 0.02));
    let x = match &input.stamps {
        Some(stamps) => {
            let ticks: Vec<Tick> = nice_ticks(1.0, length, js::max(3.0, js::round(width / 110.0)), true)
                .ticks
                .into_iter()
                .filter(|at| *at >= 1.0 && *at <= length)
                .map(|at| Tick {
                    at,
                    label: stamps.get(at as usize - 1).filter(|stamp| !stamp.is_empty()).cloned().unwrap_or_else(|| "*".to_owned()),
                })
                .collect();
            AxisSpec::Custom { lo: d_lo, hi: d_hi, ticks }
        }
        None => {
            let ticks: Vec<Tick> = nice_ticks(1.0, length, js::max(3.0, js::round(width / 80.0)), true)
                .ticks
                .into_iter()
                .filter(|at| *at >= 1.0 && *at <= length)
                .map(|at| Tick { at, label: js::number_to_string(at) })
                .collect();
            AxisSpec::Custom { lo: d_lo, hi: d_hi, ticks }
        }
    };
    let mut options = FrameOptions::new(width, plot_height, 12.0, x, AxisSpec::linear(lo, hi, 0.06), input.decimal);
    options.title = Some(input.title.clone());
    options.subtitle = input.subtitle.clone();
    options.x_title = Some(input.x_title.clone());
    options.y_title = input.y_title.clone();
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    for (k, s) in input.series.iter().enumerate() {
        let color = SERIES[k % SERIES.len()];
        let mut run: Vec<Point> = Vec::new();
        let flush = |run: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
            if run.len() > 1 {
                shapes.push(Shape::path(std::mem::take(run), color, 1.5).part("line"));
            }
            run.clear();
        };
        for (i, value) in s.values.iter().enumerate() {
            match value {
                None => flush(&mut run, &mut shapes),
                Some(value) => run.push([f.x((i + 1) as f64), f.y(*value)]),
            }
        }
        flush(&mut run, &mut shapes);
        let symbols = s.values.len() <= SYMBOLS_UP_TO;
        for (i, value) in s.values.iter().enumerate() {
            let Some(value) = value else { continue };
            // Long series: an invisible mark still carries the tooltip for single points between gaps.
            let before = if i == 0 { None } else { s.values[i - 1] };
            let after = s.values.get(i + 1).copied().flatten();
            let lone = before.is_none() && after.is_none();
            if symbols || lone {
                shapes.push(
                    Shape::circle(f.x((i + 1) as f64), f.y(*value), if symbols { 3.0 } else { 2.0 }, Some(color), ColorRole::Paper, 0.6)
                        .part("point")
                        .tip((s.tip)(i, *value)),
                );
            }
        }
    }
    let mut height = plot_height;
    if input.series.len() > 1 {
        // A key under the graph: a short line in each series's color, then its name.
        let mut cursor = f.left;
        let mut row = 0.0;
        for (k, s) in input.series.iter().enumerate() {
            let item_width = 30.0 + js::length(&s.name) as f64 * 12.0 * 0.56 + 18.0;
            if cursor + item_width > width - 8.0 && cursor > f.left {
                row += 1.0;
                cursor = f.left;
            }
            let y = plot_height + 8.0 + row * 20.0;
            let color = SERIES[k % SERIES.len()];
            shapes.push(Shape::line(cursor, y, cursor + 22.0, y, color, 2.0).part("legend"));
            shapes.push(Shape::circle(cursor + 11.0, y, 3.0, Some(color), ColorRole::Paper, 0.6));
            shapes.push(Shape::text(cursor + 28.0, y + 4.0, s.name.clone(), ColorRole::Text).anchor(Anchor::Start));
            cursor += item_width;
        }
        height = plot_height + 20.0 + (row + 1.0) * 20.0;
    }
    Drawing { width, height, label: input.label.clone(), font_size: 12.0, shapes }
}
