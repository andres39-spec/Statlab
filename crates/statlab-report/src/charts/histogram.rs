//! Histograms (`src/charts/histogram.ts`): bars of counts over equal-width bins, with an optional
//! normal curve scaled to the counts (density × n × bar width), and the horizontal box strip that
//! the graphical summary puts under one.

use super::axes::{AxisSpec, Decimal, Frame, FrameOptions, frame};
use super::shapes::{ColorRole, Drawing, Point, Shape};
use statlab_core::distributions::normal_pdf;
use statlab_data::js;

pub struct Bins<'a> {
    pub edges: &'a [f64],
    pub counts: &'a [f64],
}

#[derive(Clone, Copy, Debug)]
pub struct NormalFit {
    pub mean: f64,
    pub stdev: f64,
    pub n: f64,
}

pub struct HistogramInput<'a> {
    pub title: String,
    pub subtitle: Option<String>,
    /// None when a title already names the column, as in the graphical summary.
    pub x_title: Option<String>,
    pub y_title: String,
    pub label: String,
    pub bins: Bins<'a>,
    /// Draw the normal with this mean and standard deviation over the bars.
    pub fit: Option<NormalFit>,
    /// A curve already in counts per bar, drawn over the bars (a fitted distribution's density).
    pub curve: Option<&'a [[f64; 2]]>,
    /// Tooltip of a bar: its range and count.
    pub tip: &'a dyn Fn(f64, f64, f64) -> String,
    pub decimal: Decimal,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

/// The normal curve's height at x, in counts per bar of the given width.
fn curve(fit: &NormalFit, width: f64, x: f64) -> f64 {
    normal_pdf(x, fit.mean, fit.stdev).unwrap_or(0.0) * fit.n * width
}

pub struct Panel {
    pub frame: Frame,
    pub shapes: Vec<Shape>,
    pub width: f64,
    pub height: f64,
}

/// The histogram's frame and shapes, so other drawings can line up with its horizontal axis.
pub fn histogram_panel(input: &HistogramInput) -> Panel {
    let width = input.width.unwrap_or(560.0);
    let height = input.height.unwrap_or(340.0);
    let (edges, counts) = (input.bins.edges, input.bins.counts);
    let bar_width = if edges.len() > 1 { edges[1] - edges[0] } else { 1.0 };
    let fit = input.fit.filter(|fit| fit.stdev > 0.0);
    let mut top = 0.0;
    for count in counts {
        top = js::max(top, *count);
    }
    if let Some(fit) = &fit {
        top = js::max(top, curve(fit, bar_width, fit.mean));
    }
    for point in input.curve.unwrap_or_default() {
        if point[1].is_finite() {
            top = js::max(top, point[1]);
        }
    }
    let lo = edges.first().copied().unwrap_or(0.0);
    let hi = edges.last().copied().unwrap_or(1.0);
    // `top || 1`: zero and NaN are false.
    let y_hi = if top == 0.0 || top.is_nan() { 1.0 } else { top };
    let mut options = FrameOptions::new(
        width,
        height,
        12.0,
        AxisSpec::linear(lo, hi, 0.02),
        AxisSpec::Linear {
            lo: 0.0,
            hi: y_hi,
            pad: Some(0.06),
            zero: true,
            integer: (fit.is_none() && input.curve.is_none()) || top >= 4.0,
        },
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.subtitle = input.subtitle.clone();
    options.x_title = input.x_title.clone();
    options.y_title = Some(input.y_title.clone());
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    for (i, count) in counts.iter().enumerate() {
        if *count == 0.0 {
            continue;
        }
        let x1 = f.x(edges[i]);
        let x2 = f.x(edges.get(i + 1).copied().unwrap_or(f64::NAN));
        shapes.push(
            Shape::rect(x1, f.y(*count), x2 - x1, f.y(0.0) - f.y(*count), Some(ColorRole::BoxFill), ColorRole::Box, 1.0)
                .part("bar")
                .tip((input.tip)(edges[i], edges.get(i + 1).copied().unwrap_or(f64::NAN), *count)),
        );
    }
    if let Some(fit) = &fit {
        let points: Vec<Point> = (0..121)
            .map(|i| {
                let x = lo + ((hi - lo) * i as f64) / 120.0;
                [f.x(x), f.y(curve(fit, bar_width, x))]
            })
            .collect();
        shapes.push(Shape::path(points, ColorRole::Curve, 2.0).part("fit"));
    }
    if let Some(points) = input.curve.filter(|points| points.len() > 1) {
        let points: Vec<Point> = points.iter().filter(|p| p[1].is_finite()).map(|p| [f.x(p[0]), f.y(p[1])]).collect();
        shapes.push(Shape::path(points, ColorRole::Curve, 2.0).part("fit"));
    }
    Panel { frame: f, shapes, width, height }
}

pub fn histogram_drawing(input: &HistogramInput) -> Drawing {
    let panel = histogram_panel(input);
    Drawing { width: panel.width, height: panel.height, label: input.label.clone(), font_size: 12.0, shapes: panel.shapes }
}

pub struct BoxValues<'a> {
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub low: f64,
    pub high: f64,
    pub mean: Option<f64>,
    pub outliers: &'a [f64],
}

/// A horizontal box, whiskers to `low` and `high`, outliers as open circles, centred at y.
pub fn horizontal_box(x: &dyn Fn(f64) -> f64, y: f64, half: f64, values: &BoxValues, tip: &dyn Fn(f64) -> String) -> Vec<Shape> {
    let mut shapes = vec![
        Shape::line(x(values.low), y, x(values.q1), y, ColorRole::Box, 1.5).part("whisker"),
        Shape::line(x(values.q3), y, x(values.high), y, ColorRole::Box, 1.5).part("whisker"),
        Shape::line(x(values.low), y - half / 2.0, x(values.low), y + half / 2.0, ColorRole::Box, 1.5),
        Shape::line(x(values.high), y - half / 2.0, x(values.high), y + half / 2.0, ColorRole::Box, 1.5),
        Shape::rect(x(values.q1), y - half, x(values.q3) - x(values.q1), 2.0 * half, Some(ColorRole::BoxFill), ColorRole::Box, 1.5)
            .part("box"),
        Shape::line(x(values.median), y - half, x(values.median), y + half, ColorRole::Box, 2.5).part("median"),
    ];
    for (i, value) in values.outliers.iter().enumerate() {
        let circle = Shape::circle(x(*value), y, 3.5, None, ColorRole::Mean, 1.5).part("outlier").tip(tip(*value));
        shapes.push(circle.stands_for(0, [(i, x(*value), y)]));
    }
    shapes
}

pub struct Interval {
    pub label: String,
    pub center: f64,
    pub low: f64,
    pub high: f64,
    pub tip: String,
}

/// Confidence intervals one under the other on their own axis: a line between the limits, a mark
/// at the estimate.
pub fn interval_panel(title: &str, intervals: &[Interval], width: f64, decimal: Decimal) -> Drawing {
    let height = 46.0 + intervals.len() as f64 * 30.0;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for interval in intervals {
        lo = js::min(js::min(lo, interval.low), interval.center);
        hi = js::max(js::max(hi, interval.high), interval.center);
    }
    let mut options = FrameOptions::new(
        width,
        height,
        12.0,
        AxisSpec::linear(lo, hi, 0.08),
        AxisSpec::Band { labels: intervals.iter().rev().map(|interval| interval.label.clone()).collect() },
        decimal,
    );
    options.subtitle = Some(title.to_owned());
    options.grid = false;
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    for (i, interval) in intervals.iter().enumerate() {
        let y = f.y((intervals.len() - 1 - i) as f64);
        shapes
            .push(Shape::line(f.x(interval.low), y, f.x(interval.high), y, ColorRole::Box, 2.0).part("interval").tip(interval.tip.clone()));
        shapes.push(Shape::line(f.x(interval.low), y - 6.0, f.x(interval.low), y + 6.0, ColorRole::Box, 2.0));
        shapes.push(Shape::line(f.x(interval.high), y - 6.0, f.x(interval.high), y + 6.0, ColorRole::Box, 2.0));
        shapes.push(
            Shape::circle(f.x(interval.center), y, 4.0, Some(ColorRole::Mean), ColorRole::Paper, 1.0)
                .part("estimate")
                .tip(interval.tip.clone()),
        );
    }
    Drawing { width, height, label: title.to_owned(), font_size: 12.0, shapes }
}
