//! The effects plots of a 2-level factorial design: a Pareto chart of the effects' sizes (or of
//! the standardized effects), the largest bar on top with a dashed line where an effect becomes
//! significant; and the normal and half-normal plots of the effects against their scores, with
//! the line effects of pure noise would follow and the significant effects filled and named.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, frame};
use super::shapes::{Anchor, ColorRole, Drawing, Shape};

/// Which of the three plots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectsKind {
    Pareto,
    Normal,
    HalfNormal,
}

/// A point's or bar's tooltip, by its place among the effects.
pub type EffectsTip<'a> = &'a dyn Fn(usize) -> String;

pub struct EffectsInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    pub kind: EffectsKind,
    /// Each effect's name, such as "AB".
    pub labels: Vec<String>,
    /// Each effect, or its standardized value; the Pareto chart and the half-normal plot take its size.
    pub values: Vec<f64>,
    /// The normal or half-normal score of each (none for the Pareto chart).
    pub scores: Vec<f64>,
    pub significant: Vec<bool>,
    /// The Pareto chart's line where an effect becomes significant, with its label.
    pub reference: Option<(f64, String)>,
    /// The normal plots' line of effects of pure noise, value = scale × score.
    pub scale: Option<f64>,
    pub decimal: Decimal,
    pub tip: EffectsTip<'a>,
}

const WIDTH: f64 = 640.0;
const FONT: f64 = 12.0;

pub fn effects_drawing(input: &EffectsInput) -> Drawing {
    match input.kind {
        EffectsKind::Pareto => pareto(input),
        EffectsKind::Normal | EffectsKind::HalfNormal => normal(input),
    }
}

fn pareto(input: &EffectsInput) -> Drawing {
    let m = input.values.len();
    let mut order: Vec<usize> = (0..m).collect();
    // The largest on top; equal sizes in the terms' order.
    order.sort_by(|&a, &b| input.values[b].abs().total_cmp(&input.values[a].abs()).then(a.cmp(&b)));
    let mut hi = input.values.iter().fold(0.0f64, |most, v| most.max(v.abs()));
    if let Some((at, _)) = &input.reference {
        hi = hi.max(*at);
    }
    if hi.is_nan() || hi <= 0.0 {
        hi = 1.0;
    }
    let height = (110.0 + 24.0 * m as f64).max(240.0);
    // Row k (from the top) sits at m − k on the vertical axis.
    let ticks: Vec<Tick> = order.iter().enumerate().map(|(k, &i)| Tick { at: (m - k) as f64, label: input.labels[i].clone() }).collect();
    let mut options = FrameOptions::new(
        WIDTH,
        height,
        FONT,
        AxisSpec::Linear { lo: 0.0, hi, pad: Some(0.04), zero: true, integer: false },
        AxisSpec::Custom { lo: 0.4, hi: m as f64 + 0.6, ticks },
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.grid = false;
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    let band = (f.y(0.0) - f.y(1.0)).abs();
    let thick = (band * 0.66).max(2.0);
    for (k, &i) in order.iter().enumerate() {
        let y = f.y((m - k) as f64);
        let (x0, x1) = (f.x(0.0), f.x(input.values[i].abs()));
        let (fill, color) = if input.significant[i] { (ColorRole::Point, ColorRole::Point) } else { (ColorRole::BoxFill, ColorRole::Box) };
        shapes.push(Shape::rect(x0, y - thick / 2.0, (x1 - x0).max(0.5), thick, Some(fill), color, 1.0).part("bar").tip((input.tip)(i)));
    }
    if let Some((at, label)) = &input.reference {
        let x = f.x(*at);
        shapes.push(Shape::line(x, f.top, x, f.bottom, ColorRole::Limit, 1.5).dash(true).part("reference"));
        shapes.push(
            Shape::text(x + 4.0, f.top + 12.0, label.clone(), ColorRole::Limit).anchor(Anchor::Start).size(11.0).part("reference-label"),
        );
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}

fn normal(input: &EffectsInput) -> Drawing {
    let half = input.kind == EffectsKind::HalfNormal;
    let xs: Vec<f64> = input.values.iter().map(|v| if half { v.abs() } else { *v }).collect();
    let span = |values: &[f64]| values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    let (mut x_lo, mut x_hi) = span(&xs);
    let (mut y_lo, mut y_hi) = span(&input.scores);
    if half {
        x_lo = x_lo.min(0.0);
        y_lo = y_lo.min(0.0);
    }
    if x_lo.is_nan() || x_hi.is_nan() || x_lo > x_hi {
        (x_lo, x_hi) = (-1.0, 1.0);
    }
    if x_lo == x_hi {
        (x_lo, x_hi) = (x_lo - 1.0, x_hi + 1.0);
    }
    if y_lo.is_nan() || y_hi.is_nan() || y_lo > y_hi {
        (y_lo, y_hi) = (-1.0, 1.0);
    }
    let height = 400.0;
    let mut options =
        FrameOptions::new(WIDTH, height, FONT, AxisSpec::linear(x_lo, x_hi, 0.08), AxisSpec::linear(y_lo, y_hi, 0.06), input.decimal);
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    // The line of pure noise, across the scores drawn, clipped to the plot.
    if let Some(scale) = input.scale.filter(|s| s.is_finite() && *s > 0.0) {
        let (from, to) = (if half { 0.0 } else { y_lo }, y_hi);
        let clip = |y: f64| {
            let x = (scale * y).clamp(x_lo, x_hi);
            [f.x(x), f.y(x / scale)]
        };
        let (a, b) = (clip(from), clip(to));
        shapes.push(Shape::line(a[0], a[1], b[0], b[1], ColorRole::Curve, 1.5).part("line"));
    }
    for (i, (&x, &y)) in xs.iter().zip(&input.scores).enumerate() {
        let (cx, cy) = (f.x(x), f.y(y));
        if input.significant[i] {
            shapes.push(
                Shape::rect(cx - 4.0, cy - 4.0, 8.0, 8.0, Some(ColorRole::Limit), ColorRole::Limit, 1.0).part("point").tip((input.tip)(i)),
            );
            let right = cx < (f.left + f.right) / 2.0;
            let label_x = if right { cx + 8.0 } else { cx - 8.0 };
            shapes.push(
                Shape::text(label_x, cy + 4.0, input.labels[i].clone(), ColorRole::Text)
                    .anchor(if right { Anchor::Start } else { Anchor::End })
                    .size(11.0)
                    .part("point-label"),
            );
        } else {
            shapes.push(Shape::circle(cx, cy, 4.0, Some(ColorRole::Paper), ColorRole::Point, 1.5).part("point").tip((input.tip)(i)));
        }
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}
