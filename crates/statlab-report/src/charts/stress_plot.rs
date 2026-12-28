//! Lives, strengths and chances against a stress, or against the scale of a distribution (P11):
//! lines and points on axes stretched so that the model falls on a straight line. The horizontal
//! or vertical axis is plain, logarithmic, or Arrhenius's (temperatures in °C placed by
//! −1/(T + 273.15), so they still rise to the right); the vertical one may also be the percents of a
//! normal, logistic or extreme value distribution (a probability plot), or run from 0% to 100%.
//! Each series is a line, solid or dashed, with limits if it has them, or points, filled or (units
//! still running) open; a dashed guide may stand at a stress, such as the one in use.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, format_tick, frame, nice_ticks};
use super::geometry::{Box, clip_path};
use super::probability_plot::log_ticks;
use super::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Point, Shape};
use super::thin::{self, Dot};
use statlab_core::life::Base;
use statlab_data::js;

/// 0 °C in kelvin.
const KELVIN: f64 = 273.15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StressScale {
    Linear,
    Log,
    /// Temperatures in °C, placed by −1000/(T + 273.15).
    Inverse,
    /// Percents from 0 to 100, evenly.
    Share,
    /// Percents placed by a distribution's own scores.
    Percent(Base),
}

impl StressScale {
    /// The scale a saved result names.
    pub fn named(name: &str) -> Option<StressScale> {
        Some(match name {
            "linear" => StressScale::Linear,
            "log" => StressScale::Log,
            "inverse" => StressScale::Inverse,
            "share" => StressScale::Share,
            "normal" => StressScale::Percent(Base::Normal),
            "logistic" => StressScale::Percent(Base::Logistic),
            "smallest" => StressScale::Percent(Base::SmallestExtreme),
            "largest" => StressScale::Percent(Base::LargestExtreme),
            _ => return None,
        })
    }

    /// Where a value stands; none off the scale (0 on a logarithm, 0% or 100% of a distribution).
    pub fn place(self, value: f64) -> Option<f64> {
        let at = match self {
            StressScale::Linear | StressScale::Share => value,
            StressScale::Log => (value > 0.0).then(|| libm::log10(value))?,
            StressScale::Inverse => (value > -KELVIN).then(|| -1000.0 / (value + KELVIN))?,
            StressScale::Percent(base) => (value > 0.0 && value < 100.0).then(|| base.quantile(value / 100.0, (100.0 - value) / 100.0))?,
        };
        at.is_finite().then_some(at)
    }

    /// The axis over places `lo` to `hi`.
    fn axis(self, lo: f64, hi: f64, decimal: Decimal) -> AxisSpec {
        let (lo, hi) = if lo > hi { (0.0, 1.0) } else { (lo, hi) };
        let pad = ((hi - lo) * 0.05).max(match self {
            StressScale::Log => 0.02,
            StressScale::Inverse => 0.002,
            _ => 0.0,
        });
        match self {
            StressScale::Linear => AxisSpec::linear(lo, hi, 0.04),
            StressScale::Share => {
                let ticks =
                    (0..=5).map(|k| Tick { at: 20.0 * f64::from(k), label: format_tick(20.0 * f64::from(k), 0, decimal) }).collect();
                AxisSpec::Custom { lo: -3.0, hi: 103.0, ticks }
            }
            StressScale::Log => {
                let (lo, hi) = (lo - pad, hi + pad);
                AxisSpec::Custom { lo, hi, ticks: log_ticks(lo, hi, decimal) }
            }
            StressScale::Inverse => {
                let (lo, hi) = (lo - pad, hi + pad);
                let celsius = |at: f64| -1000.0 / at - KELVIN;
                let nice = nice_ticks(celsius(lo), celsius(hi), 6.0, false);
                let ticks = nice
                    .ticks
                    .iter()
                    .filter_map(|&t| Some(Tick { at: self.place(t)?, label: format_tick(t, nice.decimals, decimal) }))
                    .filter(|t| t.at >= lo && t.at <= hi)
                    .collect();
                AxisSpec::Custom { lo, hi, ticks }
            }
            StressScale::Percent(_) => {
                const PERCENTS: [f64; 15] = [0.1, 1.0, 5.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 95.0, 99.0, 99.9];
                let (lo, hi) = (lo - pad, hi + pad);
                let mut ticks: Vec<Tick> = Vec::new();
                for p in PERCENTS {
                    let at = self.place(p).unwrap_or(f64::NAN);
                    // A skewed distribution crowds the percents at one end: keep those with room.
                    let room = ticks.last().is_none_or(|last| at - last.at >= (hi - lo) * 0.045);
                    if at >= lo && at <= hi && room {
                        ticks.push(Tick { at, label: format_tick(p, usize::from(!(1.0..=99.0).contains(&p)), decimal) });
                    }
                }
                AxisSpec::Custom { lo, hi, ticks }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StressMark {
    Line,
    Dashed,
    Points,
    /// Hollow points: units still running, or tried without an answer.
    Open,
}

pub struct StressSeries {
    /// Left out of the key when empty.
    pub name: String,
    pub mark: StressMark,
    /// The place of its color.
    pub color: usize,
    pub xs: Vec<f64>,
    pub ys: Vec<Option<f64>>,
    /// A line's limits, as long as `ys`, or none.
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

pub struct StressPlotInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    pub x: StressScale,
    pub y: StressScale,
    pub series: Vec<StressSeries>,
    /// Dashed vertical lines, each with its name.
    pub guides: Vec<(f64, String)>,
    pub decimal: Decimal,
    /// A point's tooltip.
    pub tip: &'a dyn Fn(f64, f64) -> String,
}

const WIDTH: f64 = 640.0;
const PLOT_HEIGHT: f64 = 380.0;

pub fn stress_plot_drawing(input: &StressPlotInput) -> Drawing {
    let mut x_ends = (f64::INFINITY, f64::NEG_INFINITY);
    let mut y_ends = x_ends;
    let widen = |ends: &mut (f64, f64), at: Option<f64>| {
        if let Some(at) = at {
            *ends = (ends.0.min(at), ends.1.max(at));
        }
    };
    for series in &input.series {
        for (x, y) in series.xs.iter().zip(&series.ys) {
            if let (Some(x), Some(y)) = (input.x.place(*x), y.and_then(|y| input.y.place(y))) {
                widen(&mut x_ends, Some(x));
                widen(&mut y_ends, Some(y));
            }
        }
    }
    // Limits stretch the axis no further than the lines' and points' own height again, since those
    // of a stress far from the data can run off by many decades.
    let tall = (y_ends.1 - y_ends.0).max(0.0);
    let (floor, roof) = (y_ends.0 - tall, y_ends.1 + tall);
    if !matches!(input.y, StressScale::Percent(_)) {
        for series in &input.series {
            for limit in series.lower.iter().chain(&series.upper) {
                let at = limit.and_then(|v| input.y.place(v)).filter(|_| tall > 0.0).map(|at| at.clamp(floor, roof));
                widen(&mut y_ends, at);
            }
        }
    }
    for (at, _) in &input.guides {
        widen(&mut x_ends, input.x.place(*at));
    }
    let x_axis = input.x.axis(x_ends.0, x_ends.1, input.decimal);
    let y_axis = input.y.axis(y_ends.0, y_ends.1, input.decimal);
    let mut options = FrameOptions::new(WIDTH, PLOT_HEIGHT, 12.0, x_axis, y_axis, input.decimal);
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    let f = frame(&options);
    let area = Box { left: f.left, right: f.right, top: f.top, bottom: f.bottom };
    let mut shapes = f.shapes.clone();
    for (at, name) in &input.guides {
        let Some(at) = input.x.place(*at) else { continue };
        let x = f.x(at);
        shapes.push(Shape::line(x, f.top, x, f.bottom, ColorRole::Muted, 1.0).dash(true).part("guide"));
        // The name on the side with more room.
        let left = x > (f.left + f.right) / 2.0;
        let text = Shape::text(if left { x - 5.0 } else { x + 5.0 }, f.top + 13.0, name.clone(), ColorRole::Muted).size(11.0);
        shapes.push(text.anchor(if left { Anchor::End } else { Anchor::Start }).part("guide-label"));
    }
    let color = |series: &StressSeries| CATEGORY_FILLS[series.color % CATEGORY_FILLS.len()];
    let path = |xs: &[f64], ys: &[Option<f64>]| -> Vec<Vec<Point>> {
        let mut runs: Vec<Vec<Point>> = vec![Vec::new()];
        for (x, y) in xs.iter().zip(ys) {
            match (input.x.place(*x), y.and_then(|y| input.y.place(y))) {
                (Some(x), Some(y)) => runs.last_mut().expect("a run").push([f.x(x), f.y(y)]),
                _ => runs.push(Vec::new()),
            }
        }
        runs.into_iter().filter(|run| run.len() > 1).flat_map(|run| clip_path(&run, &area)).collect()
    };
    for series in input.series.iter().filter(|s| matches!(s.mark, StressMark::Line | StressMark::Dashed)) {
        for limits in [&series.lower, &series.upper] {
            for piece in path(&series.xs, limits) {
                shapes.push(Shape::path(piece, color(series), 1.0).dash(true).part("limit"));
            }
        }
        for piece in path(&series.xs, &series.ys) {
            shapes.push(Shape::path(piece, color(series), 2.0).dash(series.mark == StressMark::Dashed).part("line"));
        }
    }
    for series in input.series.iter().filter(|s| matches!(s.mark, StressMark::Points | StressMark::Open)) {
        let kept: Vec<(f64, f64, f64, f64)> = series
            .xs
            .iter()
            .zip(&series.ys)
            .filter_map(|(&x, &y)| Some((x, y?, f.x(input.x.place(x)?), f.y(input.y.place(y?)?))))
            .collect();
        let dots: Vec<Dot> = kept.iter().map(|&(_, _, x, y)| Dot { x, y, covers: 3.4, reach: 3.4 }).collect();
        let open = series.mark == StressMark::Open;
        for one in thin::seen(&dots, WIDTH, PLOT_HEIGHT) {
            let (x, y, at_x, at_y) = kept[one.dot];
            let circle = if open {
                Shape::circle(at_x, at_y, 3.6, Some(ColorRole::Paper), color(series), 1.4).part("open")
            } else {
                Shape::circle(at_x, at_y, 3.4, Some(color(series)), ColorRole::Paper, 0.75).part("point")
            };
            shapes.push(circle.tip((input.tip)(x, y)).stands_for(0, one.stands_for.iter().map(|&k| (k, dots[k].x, dots[k].y))));
        }
    }
    let mut height = PLOT_HEIGHT;
    let named: Vec<&StressSeries> = input.series.iter().filter(|s| !s.name.is_empty()).collect();
    if !named.is_empty() {
        let mut cursor = f.left;
        let mut row = 0.0;
        for series in named {
            let item_width = 30.0 + js::length(&series.name) as f64 * 12.0 * 0.56 + 18.0;
            if cursor + item_width > WIDTH - 8.0 && cursor > f.left {
                row += 1.0;
                cursor = f.left;
            }
            let y = PLOT_HEIGHT + 8.0 + row * 20.0;
            shapes.push(match series.mark {
                StressMark::Points => Shape::circle(cursor + 11.0, y, 3.4, Some(color(series)), ColorRole::Paper, 0.75).part("legend"),
                StressMark::Open => Shape::circle(cursor + 11.0, y, 3.6, Some(ColorRole::Paper), color(series), 1.4).part("legend"),
                mark => Shape::line(cursor, y, cursor + 22.0, y, color(series), 2.0).dash(mark == StressMark::Dashed).part("legend"),
            });
            shapes.push(Shape::text(cursor + 28.0, y + 4.0, series.name.clone(), ColorRole::Text).anchor(Anchor::Start));
            cursor += item_width;
        }
        height += 16.0 + (row + 1.0) * 20.0;
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: 12.0, shapes }
}
