//! The correlogram (P9): the autocorrelation, partial autocorrelation or cross correlation at each
//! lag as a spike from 0, with the limits beyond which a spike stands out from chance as dashed
//! lines (stepping with the lag where Bartlett's standard error widens them); the spikes beyond
//! the limits end in the limits' red.

use super::axes::{AxisSpec, Decimal, FrameOptions, frame, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Point, Shape};

/// A spike's tooltip, from its place in the list.
pub type SpikeTip<'a> = &'a dyn Fn(usize) -> String;

pub struct CorrelogramInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    /// Each lag, in order (negative ones for cross correlation).
    pub lags: Vec<f64>,
    /// The correlation at each lag, None where there is none.
    pub values: Vec<Option<f64>>,
    /// The upper and lower limit at each lag.
    pub upper: Vec<f64>,
    pub lower: Vec<f64>,
    /// The limits' label, drawn at their right end.
    pub limit_label: String,
    pub decimal: Decimal,
    pub tip: SpikeTip<'a>,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 360.0;

/// Whether a value lies beyond its limits.
pub fn beyond(value: f64, lower: f64, upper: f64) -> bool {
    value > upper || value < lower
}

pub fn correlogram_drawing(input: &CorrelogramInput) -> Drawing {
    let count = input.lags.len();
    let mut reach = input.values.iter().flatten().chain(&input.upper).chain(&input.lower).fold(0.0_f64, |m, v| m.max(v.abs()));
    if reach.is_nan() || reach <= 0.0 || !reach.is_finite() {
        reach = 1.0;
    }
    let reach = reach.min(1.0);
    let (first, last) = match (input.lags.first(), input.lags.last()) {
        (Some(a), Some(b)) => (*a, *b),
        _ => (0.0, 1.0),
    };
    let (first, last) = if first == last { (first - 1.0, last + 1.0) } else { (first, last) };
    let mut options = FrameOptions::new(
        WIDTH,
        HEIGHT,
        12.0,
        AxisSpec::Linear { lo: first, hi: last, pad: Some(0.04), zero: false, integer: true },
        AxisSpec::linear(-reach, reach, 0.08),
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.right_room = Some(text_width(&input.limit_label, 11.0) + 10.0);
    let f = frame(&options);
    let mut shapes = f.shapes.clone();

    // The line of no correlation.
    let zero = f.y(0.0);
    shapes.push(Shape::line(f.left, zero, f.right, zero, ColorRole::Axis, 1.0).part("zero"));

    // The limits, stepping half a lag either side of each lag.
    let half = if count > 1 { (input.lags[count - 1] - input.lags[0]) / (count - 1) as f64 / 2.0 } else { 0.5 };
    let steps = |levels: &[f64]| -> Vec<Point> {
        let mut points = Vec::with_capacity(2 * levels.len());
        for (i, level) in levels.iter().enumerate() {
            let at = input.lags[i];
            let y = f.y(level.clamp(-reach * 1.08, reach * 1.08));
            points.push([f.x(at - half).max(f.left), y]);
            points.push([f.x(at + half).min(f.right), y]);
        }
        points
    };
    if input.upper.len() == count && input.lower.len() == count && count > 0 {
        shapes.push(Shape::path(steps(&input.upper), ColorRole::Limit, 1.25).dash(true).part("limit"));
        shapes.push(Shape::path(steps(&input.lower), ColorRole::Limit, 1.25).dash(true).part("limit"));
        let y = f.y(input.upper[count - 1].min(reach * 1.08));
        shapes.push(
            Shape::text(f.right + 4.0, y + 4.0, input.limit_label.clone(), ColorRole::Limit)
                .anchor(Anchor::Start)
                .size(11.0)
                .part("line-label"),
        );
    }

    // The spikes.
    let width = if count > 120 { 1.0 } else { 2.0 };
    let radius = if count > 120 { 1.5 } else { 3.0 };
    for (i, value) in input.values.iter().enumerate() {
        let Some(value) = value else { continue };
        let x = f.x(input.lags[i]);
        let y = f.y(*value);
        let out = input.upper.get(i).zip(input.lower.get(i)).is_some_and(|(u, l)| beyond(*value, *l, *u));
        let color = if out { ColorRole::Limit } else { ColorRole::Box };
        shapes.push(Shape::line(x, zero, x, y, color, width).part("spike"));
        shapes.push(
            Shape::circle(x, y, radius, Some(color), ColorRole::Paper, 1.0).part(if out { "beyond" } else { "point" }).tip((input.tip)(i)),
        );
    }
    Drawing { width: WIDTH, height: HEIGHT, label: input.label.clone(), font_size: 12.0, shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_the_spikes_beyond_their_limits() {
        let tip = |i: usize| format!("{i}");
        let drawing = correlogram_drawing(&CorrelogramInput {
            title: "ACF".into(),
            x_title: "Lag".into(),
            y_title: "r".into(),
            label: "ACF".into(),
            lags: vec![1.0, 2.0, 3.0],
            values: vec![Some(0.7), Some(0.2), Some(-0.5)],
            upper: vec![0.3, 0.4, 0.45],
            lower: vec![-0.3, -0.4, -0.45],
            limit_label: "95%".into(),
            decimal: Decimal::Point,
            tip: &tip,
        });
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("spike")).count(), 3);
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("beyond")).count(), 2);
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("limit")).count(), 2);
    }
}
