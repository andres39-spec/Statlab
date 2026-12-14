//! Power curves: the power of a test across effects, a line for each sample size, on a vertical
//! axis from 0 to 1, with the points of the result's table marked on them. Lines past the series
//! colors come round again dashed, and a key under the graph names each.

use super::axes::{AxisSpec, Decimal, FrameOptions, frame};
use super::shapes::{Anchor, ColorRole, Drawing, Point, SERIES, Shape};
use statlab_data::js;

pub struct CurveLineInput {
    pub name: String,
    pub xs: Vec<f64>,
    pub ys: Vec<Option<f64>>,
}

/// A point's tooltip: its effect and power.
pub type CurveTip<'a> = &'a dyn Fn(f64, f64) -> String;

pub struct PowerCurveInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    pub lines: Vec<CurveLineInput>,
    /// The table's points, (effect, power).
    pub marks: Vec<(f64, f64)>,
    pub decimal: Decimal,
    pub tip: CurveTip<'a>,
}

const WIDTH: f64 = 640.0;
const PLOT_HEIGHT: f64 = 360.0;

pub fn power_curve_drawing(input: &PowerCurveInput) -> Drawing {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for x in input.lines.iter().flat_map(|line| line.xs.iter()).chain(input.marks.iter().map(|(x, _)| x)) {
        lo = lo.min(*x);
        hi = hi.max(*x);
    }
    if lo > hi {
        (lo, hi) = (0.0, 1.0);
    }
    let mut options =
        FrameOptions::new(WIDTH, PLOT_HEIGHT, 12.0, AxisSpec::linear(lo, hi, 0.02), AxisSpec::linear(0.0, 1.0, 0.04), input.decimal);
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    for (k, line) in input.lines.iter().enumerate() {
        let color = SERIES[k % SERIES.len()];
        let dashed = (k / SERIES.len()) % 2 == 1;
        let mut run: Vec<Point> = Vec::new();
        let flush = |run: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
            if run.len() > 1 {
                let path = Shape::path(std::mem::take(run), color, 2.0).part("line");
                shapes.push(if dashed { path.dash(true) } else { path });
            }
            run.clear();
        };
        for (x, y) in line.xs.iter().zip(&line.ys) {
            match y {
                Some(y) => run.push([f.x(*x), f.y(*y)]),
                None => flush(&mut run, &mut shapes),
            }
        }
        flush(&mut run, &mut shapes);
    }
    for (x, y) in &input.marks {
        shapes.push(
            Shape::circle(f.x(*x), f.y(*y), 4.0, Some(ColorRole::Text), ColorRole::Paper, 1.0).part("point").tip((input.tip)(*x, *y)),
        );
    }
    let mut height = PLOT_HEIGHT;
    if input.lines.len() > 1 {
        let mut cursor = f.left;
        let mut row = 0.0;
        for (k, line) in input.lines.iter().enumerate() {
            let item_width = 30.0 + js::length(&line.name) as f64 * 12.0 * 0.56 + 18.0;
            if cursor + item_width > WIDTH - 8.0 && cursor > f.left {
                row += 1.0;
                cursor = f.left;
            }
            let y = PLOT_HEIGHT + 8.0 + row * 20.0;
            let color = SERIES[k % SERIES.len()];
            let mark = Shape::line(cursor, y, cursor + 22.0, y, color, 2.0).part("legend");
            shapes.push(if (k / SERIES.len()) % 2 == 1 { mark.dash(true) } else { mark });
            shapes.push(Shape::text(cursor + 28.0, y + 4.0, line.name.clone(), ColorRole::Text).anchor(Anchor::Start));
            cursor += item_width;
        }
        height += 16.0 + (row + 1.0) * 20.0;
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: 12.0, shapes }
}
