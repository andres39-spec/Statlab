//! Time series plots (`src/charts/timeSeries.ts`): each series's values in worksheet order, joined
//! by lines, with a gap where a value is missing. The time axis counts 1, 2, 3… or shows a stamp
//! column's labels at round positions.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, frame, max_of, nice_ticks};
use super::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Point, Shape};
use super::thin;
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

/// Series k's color, dash and width: the seven series colors solid, then the seven dashed, then
/// both again in a thicker line, so 28 series look different from each other.
fn line_style(k: usize) -> (ColorRole, bool, f64) {
    let round = k / CATEGORY_FILLS.len();
    (CATEGORY_FILLS[k % CATEGORY_FILLS.len()], round % 2 == 1, if (round / 2) % 2 == 1 { 2.8 } else { 1.5 })
}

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
        let (color, dashed, thickness) = line_style(k);
        let symbols = s.values.len() <= SYMBOLS_UP_TO;
        let mut run: Vec<Point> = Vec::new();
        // A run of values ends before the `end`th: a line, which stands for its values when they have no symbols.
        let flush = |run: &mut Vec<Point>, end: usize, shapes: &mut Vec<Shape>| {
            if run.len() > 1 {
                let path = Shape::path(thin::line(run), color, thickness).part("line");
                let path = if dashed { path.dash(true) } else { path };
                let first = end - run.len();
                let marks = run.iter().enumerate().filter(|_| !symbols).map(|(i, point)| (first + i, point[0], point[1]));
                shapes.push(path.stands_for(k, marks));
            }
            run.clear();
        };
        for (i, value) in s.values.iter().enumerate() {
            match value {
                None => flush(&mut run, i, &mut shapes),
                Some(value) => run.push([f.x((i + 1) as f64), f.y(*value)]),
            }
        }
        flush(&mut run, s.values.len(), &mut shapes);
        for (i, value) in s.values.iter().enumerate() {
            let Some(value) = value else { continue };
            // Long series: an invisible mark still carries the tooltip for single points between gaps.
            let before = if i == 0 { None } else { s.values[i - 1] };
            let after = s.values.get(i + 1).copied().flatten();
            let lone = before.is_none() && after.is_none();
            if symbols || lone {
                let (x, y) = (f.x((i + 1) as f64), f.y(*value));
                shapes.push(
                    Shape::circle(x, y, if symbols { 3.0 } else { 2.0 }, Some(color), ColorRole::Paper, 0.6)
                        .part("point")
                        .tip((s.tip)(i, *value))
                        .stands_for(k, [(i, x, y)]),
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
            let (color, dashed, thickness) = line_style(k);
            let line = Shape::line(cursor, y, cursor + 22.0, y, color, thickness + 0.5).part("legend");
            shapes.push(if dashed { line.dash(true) } else { line });
            shapes.push(Shape::circle(cursor + 11.0, y, 3.0, Some(color), ColorRole::Paper, 0.6));
            shapes.push(Shape::text(cursor + 28.0, y + 4.0, s.name.clone(), ColorRole::Text).anchor(Anchor::Start));
            cursor += item_width;
        }
        height = plot_height + 20.0 + (row + 1.0) * 20.0;
    }
    Drawing { width, height, label: input.label.clone(), font_size: 12.0, shapes }
}

#[cfg(test)]
mod tests {
    use super::super::shapes::Kind;
    use super::*;

    #[test]
    fn twenty_eight_series_all_look_different_seven_colors_then_dashes() {
        let styles: Vec<(ColorRole, bool, f64)> = (0..28).map(line_style).collect();
        for (k, style) in styles.iter().enumerate() {
            assert!(!styles[..k].contains(style), "series {} looks like an earlier one", k + 1);
        }
        assert!(styles[..7].iter().all(|(_, dashed, _)| !dashed) && styles[7..14].iter().all(|(_, dashed, _)| *dashed));
    }

    #[test]
    fn the_key_shows_each_series_as_it_is_drawn() {
        let tip = |_: usize, _: f64| String::new();
        let series =
            (0..9).map(|k| TimeSeriesLine { name: format!("S{k}"), values: vec![Some(1.0), Some(f64::from(k))], tip: &tip }).collect();
        let input = TimeSeriesInput {
            title: String::new(),
            subtitle: None,
            x_title: String::new(),
            y_title: None,
            label: String::new(),
            series,
            stamps: None,
            decimal: Decimal::Point,
        };
        let drawing = time_series_drawing(&input);
        let of = |part: &str| -> Vec<(ColorRole, bool)> {
            let shapes = drawing.shapes.iter().filter(|shape| shape.part.as_deref() == Some(part));
            shapes
                .filter_map(|shape| match &shape.kind {
                    Kind::Line { color, dash, .. } | Kind::Path { color, dash, .. } => Some((*color, *dash == Some(true))),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(of("line").len(), 9);
        assert_eq!(of("line"), of("legend"));
    }
}
