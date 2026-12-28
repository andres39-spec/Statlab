//! Graphs of several groups side by side on one value axis: boxplots and individual value plots
//! (`src/charts/groups.ts`).

use super::axes::{AxisSpec, Decimal, Frame, FrameOptions, frame};
use super::shapes::{ColorRole, Drawing, Shape};
use super::thin::{self, Dot};
use statlab_data::js;

pub struct GroupFrameInput {
    pub title: String,
    pub subtitle: Option<String>,
    /// The name of the group column under the axis, when the groups come from one.
    pub x_title: Option<String>,
    pub y_title: Option<String>,
    pub label: String,
    /// Under each box or column of points.
    pub labels: Vec<String>,
    /// The values the axis must show.
    pub lo: f64,
    pub hi: f64,
    pub decimal: Decimal,
}

/// Wide enough for every group to get some room: 560 wide, more for many groups.
fn width_for(groups: usize) -> f64 {
    js::min(1100.0, js::max(560.0, 90.0 + groups as f64 * 56.0))
}

fn group_frame(input: &GroupFrameInput) -> (Frame, f64, f64) {
    let width = width_for(input.labels.len());
    let height = 380.0;
    let mut options = FrameOptions::new(
        width,
        height,
        12.0,
        AxisSpec::Band { labels: input.labels.clone() },
        AxisSpec::linear(input.lo, input.hi, 0.06),
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.subtitle = input.subtitle.clone();
    options.x_title = input.x_title.clone();
    options.y_title = input.y_title.clone();
    (frame(&options), width, height)
}

/// A diamond at the mean, as the summary plot draws it.
pub fn mean_mark(cx: f64, cy: f64, tip: &str) -> Shape {
    let r = 5.0;
    Shape::polygon(vec![[cx, cy - r], [cx + r, cy], [cx, cy + r], [cx - r, cy]], ColorRole::Mean, ColorRole::Paper, 1.0)
        .part("mean")
        .tip(tip)
}

pub struct VerticalBox<'a> {
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub low: f64,
    pub high: f64,
    pub mean: Option<f64>,
    pub outliers: Vec<f64>,
    /// For the box: its quartiles and count.
    pub tip: String,
    pub outlier_tip: &'a dyn Fn(f64) -> String,
    pub mean_tip: String,
}

/// The colors a group's marks take: their lines and what fills a box.
#[derive(Clone, Copy)]
pub struct Paint {
    pub line: ColorRole,
    pub fill: Option<ColorRole>,
}

/// The one-color look of boxes and intervals.
pub const PLAIN: Paint = Paint { line: ColorRole::Box, fill: Some(ColorRole::BoxFill) };

/// Where a group's points belong: its place among the graph's series, and the size of the drawing.
#[derive(Clone, Copy)]
pub struct Place {
    pub series: usize,
    pub width: f64,
    pub height: f64,
}

/// A box about x = cx, as wide as twice `half`, with its whiskers, outliers and mean.
pub fn box_marks(f: &Frame, cx: f64, half: f64, b: &VerticalBox, paint: Paint, place: Place) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let cap = half / 2.0;
    let color = paint.line;
    shapes.push(Shape::line(cx, f.y(b.low), cx, f.y(b.q1), color, 1.5).part("whisker"));
    shapes.push(Shape::line(cx, f.y(b.q3), cx, f.y(b.high), color, 1.5).part("whisker"));
    shapes.push(Shape::line(cx - cap, f.y(b.low), cx + cap, f.y(b.low), color, 1.5));
    shapes.push(Shape::line(cx - cap, f.y(b.high), cx + cap, f.y(b.high), color, 1.5));
    shapes.push(
        Shape::rect(cx - half, f.y(b.q3), 2.0 * half, js::max(1.0, f.y(b.q1) - f.y(b.q3)), paint.fill, color, 1.5)
            .part("box")
            .tip(b.tip.clone()),
    );
    shapes.push(Shape::line(cx - half, f.y(b.median), cx + half, f.y(b.median), color, 2.5).part("median"));
    let dots: Vec<Dot> = b.outliers.iter().map(|value| Dot { x: cx, y: f.y(*value), covers: 0.0, reach: 4.0 }).collect();
    for one in thin::seen(&dots, place.width, place.height) {
        shapes.push(
            Shape::circle(cx, dots[one.dot].y, 3.5, None, ColorRole::Mean, 1.5)
                .part("outlier")
                .tip((b.outlier_tip)(b.outliers[one.dot]))
                .stands_for(place.series, one.stands_for.iter().map(|&k| (k, cx, dots[k].y))),
        );
    }
    if let Some(mean) = b.mean {
        shapes.push(mean_mark(cx, f.y(mean), &b.mean_tip));
    }
    shapes
}

/// Boxes side by side; a group with no values gets an empty slot.
pub fn boxplot_drawing(input: &GroupFrameInput, boxes: &[Option<VerticalBox>]) -> Drawing {
    let (f, width, height) = group_frame(input);
    let mut shapes = f.shapes.clone();
    let half = js::min(f.x_band * 0.3, 34.0);
    for (i, b) in boxes.iter().enumerate() {
        if let Some(b) = b {
            shapes.extend(box_marks(&f, f.x(i as f64), half, b, PLAIN, Place { series: i, width, height }));
        }
    }
    Drawing { width, height, label: input.label.clone(), font_size: 12.0, shapes }
}

/// Horizontal offsets, in drawing units, that keep points with the same or nearly the same height
/// from hiding each other: points closer than `size` vertically are set side by side, centred on
/// the group, no wider than `room`. `heights` must be sorted.
pub fn side_by_side(heights: &[f64], size: f64, room: f64) -> Vec<f64> {
    let mut offsets = vec![0.0; heights.len()];
    let mut start = 0;
    while start < heights.len() {
        let mut end = start + 1;
        while end < heights.len() && (heights[end] - heights[start]).abs() < size {
            end += 1;
        }
        let count = end - start;
        let step = if count > 1 { js::min(size, room / (count - 1) as f64) } else { 0.0 };
        for j in 0..count {
            offsets[start + j] = (j as f64 - (count - 1) as f64 / 2.0) * step;
        }
        start = end;
    }
    offsets
}

pub struct PointGroup<'a> {
    /// Sorted.
    pub values: Vec<f64>,
    pub mean: Option<f64>,
    pub tip: &'a dyn Fn(f64) -> String,
    pub mean_tip: String,
}

/// A group's values as points of radius r about x = cx, equal ones side by side within `room`, with
/// its mean.
pub fn point_marks(f: &Frame, cx: f64, room: f64, r: f64, group: &PointGroup, color: ColorRole, place: Place) -> Vec<Shape> {
    let mut shapes = Vec::with_capacity(group.values.len() + 1);
    let heights: Vec<f64> = group.values.iter().map(|value| f.y(*value)).collect();
    // Sorted values give heights in reverse order; offsets only need them in order either way.
    let offsets = side_by_side(&heights, 2.0 * r + 0.6, room);
    let dots: Vec<Dot> = heights.iter().zip(&offsets).map(|(y, offset)| Dot { x: cx + offset, y: *y, covers: r, reach: r }).collect();
    for one in thin::seen(&dots, place.width, place.height) {
        shapes.push(
            Shape::circle(dots[one.dot].x, dots[one.dot].y, r, Some(color), ColorRole::Paper, 0.6)
                .part("point")
                .tip((group.tip)(group.values[one.dot]))
                .stands_for(place.series, one.stands_for.iter().map(|&k| (k, dots[k].x, dots[k].y))),
        );
    }
    if let Some(mean) = group.mean {
        shapes.push(mean_mark(cx, f.y(mean), &group.mean_tip));
    }
    shapes
}

/// Every value as a point over its group; equal values side by side.
pub fn individual_value_drawing(input: &GroupFrameInput, groups: &[PointGroup]) -> Drawing {
    let (f, width, height) = group_frame(input);
    let mut shapes = f.shapes.clone();
    let r = 3.2;
    let room = js::max(0.0, f.x_band * 0.8 - 2.0 * r);
    for (i, group) in groups.iter().enumerate() {
        shapes.extend(point_marks(&f, f.x(i as f64), room, r, group, ColorRole::Point, Place { series: i, width, height }));
    }
    Drawing { width, height, label: input.label.clone(), font_size: 12.0, shapes }
}

pub struct IntervalMark<'a> {
    pub mean: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The values behind the interval, sorted, drawn faintly beside it.
    pub values: Option<Vec<f64>>,
    /// For the mean and interval: their values.
    pub tip: String,
    pub value_tip: Option<&'a dyn Fn(f64) -> String>,
}

/// A mean as a dot about x = cx, with its interval as a bar whose caps reach `cap` to each side.
pub fn interval_marks(
    f: &Frame,
    cx: f64,
    cap: f64,
    (mean, lower, upper): (f64, Option<f64>, Option<f64>),
    tip: &str,
    color: ColorRole,
) -> Vec<Shape> {
    let mut shapes = Vec::new();
    if let (Some(lower), Some(upper)) = (lower, upper) {
        let top = f.y(upper);
        let bottom = f.y(lower);
        shapes.push(Shape::line(cx, top, cx, bottom, color, 2.0).part("interval").tip(tip));
        shapes.push(Shape::line(cx - cap, top, cx + cap, top, color, 2.0).part("cap"));
        shapes.push(Shape::line(cx - cap, bottom, cx + cap, bottom, color, 2.0).part("cap"));
    }
    shapes.push(Shape::circle(cx, f.y(mean), 4.5, Some(color), ColorRole::Paper, 1.2).part("mean").tip(tip));
    shapes
}

/// Each group's mean as a dot with its interval as a bar with caps; optionally the data beside it.
pub fn interval_drawing(input: &GroupFrameInput, marks: &[Option<IntervalMark>]) -> Drawing {
    let (f, width, height) = group_frame(input);
    let mut shapes = f.shapes.clone();
    let cap = js::min(f.x_band * 0.18, 14.0);
    let r = 2.6;
    for (i, mark) in marks.iter().enumerate() {
        let Some(mark) = mark else { continue };
        let values = mark.values.as_deref().filter(|values| !values.is_empty());
        // With the data shown, the points sit left of center and the interval right of it.
        let cx = f.x(i as f64) + if values.is_some() { js::min(f.x_band * 0.14, 16.0) } else { 0.0 };
        if let Some(values) = values {
            let px = f.x(i as f64) - js::min(f.x_band * 0.14, 16.0);
            let heights: Vec<f64> = values.iter().map(|value| f.y(*value)).collect();
            let offsets = side_by_side(&heights, 2.0 * r + 0.4, js::max(0.0, f.x_band * 0.22));
            let dots: Vec<Dot> =
                heights.iter().zip(&offsets).map(|(y, offset)| Dot { x: px + offset, y: *y, covers: r, reach: r + 0.4 }).collect();
            for one in thin::seen(&dots, width, height) {
                shapes.push(
                    Shape::circle(dots[one.dot].x, dots[one.dot].y, r, Some(ColorRole::BoxFill), ColorRole::Muted, 0.8)
                        .part("value")
                        .maybe_tip(mark.value_tip.map(|tip| tip(values[one.dot])))
                        .stands_for(i, one.stands_for.iter().map(|&k| (k, dots[k].x, dots[k].y))),
                );
            }
        }
        shapes.extend(interval_marks(&f, cx, cap, (mark.mean, mark.lower, mark.upper), &mark.tip, ColorRole::Box));
    }
    Drawing { width, height, label: input.label.clone(), font_size: 12.0, shapes }
}
