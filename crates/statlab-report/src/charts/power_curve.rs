//! Power curves: the power of a test across effects, a line for each sample size, on a vertical
//! axis from 0 to 1, with the points of the result's table marked on them. Lines past the series
//! colors come round again dashed, and a key under the graph names each. The same drawing serves
//! other lines on numeric axes (a gage's bias against the reference values, a type 1 study's
//! readings in order): the vertical axis then fits the data, a line may take another's color or be
//! dashed, and a dashed reference line may cross the graph.

use super::axes::{AxisSpec, Decimal, FrameOptions, frame};
use super::shapes::{Anchor, ColorRole, Drawing, Point, SERIES, Shape};
use super::thin::{self, Dot};
use statlab_data::js;

pub struct CurveLineInput {
    /// Left out of the key when empty.
    pub name: String,
    pub xs: Vec<f64>,
    pub ys: Vec<Option<f64>>,
    /// Drawn dashed, whatever its place.
    pub dashed: bool,
    /// The place of the series color it takes, if not its own.
    pub color: Option<usize>,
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
    /// A vertical axis that fits the lines and marks, rather than 0 to 1.
    pub fit_y: bool,
    /// A dashed horizontal line, with its label.
    pub reference: Option<(f64, String)>,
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
    let y_axis = if input.fit_y {
        let mut y_lo = f64::INFINITY;
        let mut y_hi = f64::NEG_INFINITY;
        let ys = input.lines.iter().flat_map(|line| line.ys.iter().flatten());
        for y in ys.chain(input.marks.iter().map(|(_, y)| y)).chain(input.reference.as_ref().map(|(at, _)| at)) {
            y_lo = y_lo.min(*y);
            y_hi = y_hi.max(*y);
        }
        if y_lo > y_hi {
            (y_lo, y_hi) = (0.0, 1.0);
        }
        AxisSpec::linear(y_lo, y_hi, 0.06)
    } else {
        AxisSpec::linear(0.0, 1.0, 0.04)
    };
    let mut options = FrameOptions::new(WIDTH, PLOT_HEIGHT, 12.0, AxisSpec::linear(lo, hi, 0.02), y_axis, input.decimal);
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    if let Some((at, label)) = &input.reference {
        let y = f.y(*at);
        shapes.push(Shape::line(f.left, y, f.right, y, ColorRole::Muted, 1.0).dash(true).part("reference"));
        shapes.push(
            Shape::text(f.right - 4.0, y - 5.0, label.clone(), ColorRole::Muted).anchor(Anchor::End).size(11.0).part("reference-label"),
        );
    }
    let style = |k: usize, line: &CurveLineInput| {
        let place = line.color.unwrap_or(k);
        (SERIES[place % SERIES.len()], line.dashed || (place / SERIES.len()) % 2 == 1)
    };
    for (k, line) in input.lines.iter().enumerate() {
        let (color, dashed) = style(k, line);
        let mut run: Vec<Point> = Vec::new();
        let flush = |run: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
            if run.len() > 1 {
                let path = Shape::path(thin::line(run), color, 2.0).part("line");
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
    let dots: Vec<Dot> = input.marks.iter().map(|(x, y)| Dot { x: f.x(*x), y: f.y(*y), covers: 4.0, reach: 4.0 }).collect();
    for one in thin::seen(&dots, WIDTH, PLOT_HEIGHT) {
        let (x, y) = input.marks[one.dot];
        shapes.push(
            Shape::circle(dots[one.dot].x, dots[one.dot].y, 4.0, Some(ColorRole::Text), ColorRole::Paper, 1.0)
                .part("point")
                .tip((input.tip)(x, y))
                .stands_for(0, one.stands_for.iter().map(|&k| (k, dots[k].x, dots[k].y))),
        );
    }
    let mut height = PLOT_HEIGHT;
    if input.lines.iter().filter(|line| !line.name.is_empty()).count() > 1 {
        let mut cursor = f.left;
        let mut row = 0.0;
        for (k, line) in input.lines.iter().enumerate().filter(|(_, line)| !line.name.is_empty()) {
            let item_width = 30.0 + js::length(&line.name) as f64 * 12.0 * 0.56 + 18.0;
            if cursor + item_width > WIDTH - 8.0 && cursor > f.left {
                row += 1.0;
                cursor = f.left;
            }
            let y = PLOT_HEIGHT + 8.0 + row * 20.0;
            let (color, dashed) = style(k, line);
            let mark = Shape::line(cursor, y, cursor + 22.0, y, color, 2.0).part("legend");
            shapes.push(if dashed { mark.dash(true) } else { mark });
            shapes.push(Shape::text(cursor + 28.0, y + 4.0, line.name.clone(), ColorRole::Text).anchor(Anchor::Start));
            cursor += item_width;
        }
        height += 16.0 + (row + 1.0) * 20.0;
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: 12.0, shapes }
}
