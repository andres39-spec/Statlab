//! A probability plot (`src/charts/probabilityPlot.ts`): each value against the percent of a
//! distribution it sits at, on axes stretched so a sample from that distribution falls on a
//! straight line. Normal and lognormal plots use the normal score of the percent; Weibull and
//! exponential plots use ln(−ln(1 − p)). Lognormal, Weibull and exponential plots put the values on
//! a log scale. The fitted distribution's percentiles draw the line, with their confidence limits
//! when given.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, format_tick, frame, max_of, min_of, pow10};
use super::geometry::{Box, clip_line, clip_path};
use super::shapes::{ColorRole, Drawing, Point, Shape};
use super::thin::{self, Dot};
use statlab_core::distributions::normal_inv;
use statlab_data::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ProbabilityScale {
    #[default]
    Normal,
    Weibull,
}

/// Percents marked on the probability axis.
fn percents(scale: ProbabilityScale) -> &'static [f64] {
    match scale {
        ProbabilityScale::Normal => &[0.1, 1.0, 5.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 95.0, 99.0, 99.9],
        ProbabilityScale::Weibull => &[0.1, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 95.0, 99.0, 99.9],
    }
}

#[derive(Clone, Debug)]
pub struct FittedLine {
    pub percent: Vec<f64>,
    pub fit: Vec<f64>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

pub struct ProbabilityPlotInput<'a> {
    pub title: String,
    pub subtitle: String,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    /// The values in order and the percent each is plotted at.
    pub sorted: Vec<f64>,
    pub percent: Vec<f64>,
    /// The probability scale; normal unless said.
    pub scale: ProbabilityScale,
    /// Values on a log scale (all must be above 0).
    pub log_x: bool,
    /// The fitted normal, for a normal plot without a `line`.
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    /// The fitted percentiles by percent, with confidence limits when `band` is on.
    pub line: Option<FittedLine>,
    pub band: bool,
    /// A tooltip for each point.
    pub tip: &'a dyn Fn(f64, f64) -> String,
    pub decimal: Decimal,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

fn score(scale: ProbabilityScale, percent: f64) -> f64 {
    match scale {
        ProbabilityScale::Normal => normal_inv(percent / 100.0, 0.0, 1.0).unwrap_or(0.0),
        ProbabilityScale::Weibull => libm::log(-libm::log1p(-percent / 100.0)),
    }
}

/// `value.toExponential(0)`: one digit, rounded from the exact value (ties, which only 1.5 × 10ⁿ
/// with n ≥ 0 can give here, round up to 2 either way).
fn to_exponential0(value: f64) -> String {
    let text = format!("{value:.0e}");
    match text.split_once('e') {
        Some((digits, exponent)) if !exponent.starts_with('-') => format!("{digits}e+{exponent}"),
        _ => text,
    }
}

/// Ticks on a log axis: each power of ten, with 2 and 5 times it when there are few decades.
pub fn log_ticks(lo: f64, hi: f64, decimal: Decimal) -> Vec<Tick> {
    let decades = hi - lo;
    let steps: &[f64] = if decades <= 1.2 {
        &[1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 7.0]
    } else if decades <= 3.0 {
        &[1.0, 2.0, 5.0]
    } else if decades <= 6.0 {
        &[1.0]
    } else {
        &[]
    };
    let mut ticks = Vec::new();
    let every = if decades > 6.0 { (decades / 6.0).ceil() } else { 1.0 };
    let mut power = lo.floor();
    while power <= hi.ceil() {
        if !(steps.is_empty() && power % every != 0.0) {
            for step in if steps.is_empty() { &[1.0][..] } else { steps } {
                let value = step * pow10(power);
                let at = libm::log10(value);
                // 1.5e-7 would read 2e-7, as the next tick does.
                if at < lo || at > hi || (*step == 1.5 && power.abs() > 5.0) {
                    continue;
                }
                // 1.5 takes a decimal more than the others: 0.15 rounded to 0.2 would be there twice.
                let more = if *step == 1.5 { 1.0 } else { 0.0 };
                let decimals = js::max(0.0, more - (libm::log10(value) + 1e-9).floor());
                let label = if power.abs() > 5.0 { to_exponential0(value) } else { format_tick(value, decimals as usize, decimal) };
                ticks.push(Tick { at, label });
            }
        }
        power += 1.0;
    }
    ticks
}

pub fn probability_plot_drawing(input: &ProbabilityPlotInput) -> Drawing {
    let width = input.width.unwrap_or(560.0);
    let height = input.height.unwrap_or(400.0);
    let font_size = 12.0;
    let scale = input.scale;
    let y = |percent: f64| score(scale, percent);
    let ys: Vec<f64> = input.percent.iter().map(|p| y(*p)).collect();
    // Both lists are in order, so their ends are their extremes.
    let lo = js::min(y(1.0), ys.first().copied().unwrap_or(0.0)) - 0.15;
    let hi = js::max(y(99.0), ys.last().copied().unwrap_or(0.0)) + 0.15;
    let ticks: Vec<Tick> = percents(scale)
        .iter()
        .map(|p| Tick { at: y(*p), label: format_tick(*p, if *p < 1.0 || *p > 99.0 { 1 } else { 0 }, input.decimal) })
        .collect();

    // The line: the fitted percentiles or, for a plain normal plot, the normal with the data's mean and standard deviation.
    let normal = match (input.line.is_none(), input.mean, input.stdev) {
        (true, Some(mean), Some(stdev)) if stdev > 0.0 => Some((mean, stdev)),
        _ => None,
    };
    // The values shown: the data, and the fitted line and limits within the percents plotted.
    let mut seen: Vec<f64> = vec![input.sorted.first().copied().unwrap_or(0.0), input.sorted.last().copied().unwrap_or(1.0)];
    if let Some(line) = &input.line {
        for (i, p) in line.percent.iter().enumerate() {
            let at = y(*p);
            if at < lo || at > hi {
                continue;
            }
            seen.push(line.fit.get(i).copied().unwrap_or(f64::NAN));
            if input.band {
                for limit in [line.lower.get(i).copied().flatten(), line.upper.get(i).copied().flatten()].into_iter().flatten() {
                    seen.push(limit);
                }
            }
        }
    }
    let to_x = |value: f64| if input.log_x { libm::log10(value) } else { value };
    let shown: Vec<f64> = seen.into_iter().filter(|value| value.is_finite() && (!input.log_x || *value > 0.0)).map(to_x).collect();
    let mut first = min_of(f64::INFINITY, shown.iter().copied());
    let mut last = max_of(f64::NEG_INFINITY, shown.iter().copied());
    if input.log_x {
        let pad = js::max((last - first) * 0.04, 0.02);
        first -= pad;
        last += pad;
    }
    let x_axis = if input.log_x {
        AxisSpec::Custom { lo: first, hi: last, ticks: log_ticks(first, last, input.decimal) }
    } else {
        AxisSpec::Linear { lo: first, hi: last, pad: None, zero: false, integer: false }
    };
    let mut options = FrameOptions::new(width, height, font_size, x_axis, AxisSpec::Custom { lo, hi, ticks }, input.decimal);
    options.title = Some(input.title.clone());
    options.subtitle = Some(input.subtitle.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    let f = frame(&options);
    let area = Box { left: f.left, right: f.right, top: f.top, bottom: f.bottom };
    let mut shapes = f.shapes.clone();
    if let Some((mean, stdev)) = normal {
        // The fitted normal's percentiles: value = mean + stdev · z, across the whole plot.
        if let Some((a, b)) = clip_line([f.x(mean + stdev * lo), f.y(lo)], [f.x(mean + stdev * hi), f.y(hi)], &area) {
            shapes.push(Shape::line(a[0], a[1], b[0], b[1], ColorRole::Curve, 1.5).part("fit"));
        }
    } else if let Some(fitted) = &input.line {
        let trace = |shapes: &mut Vec<Shape>, values: &[Option<f64>], part: &str, dash: bool, line_width: f64| {
            let mut points: Vec<Point> = Vec::new();
            for (i, value) in values.iter().enumerate() {
                let Some(value) = *value else { continue };
                if !value.is_finite() || (input.log_x && value <= 0.0) {
                    continue;
                }
                points.push([f.x(to_x(value)), f.y(y(fitted.percent.get(i).copied().unwrap_or(f64::NAN)))]);
            }
            for piece in clip_path(&points, &area) {
                shapes.push(Shape::path(piece, ColorRole::Curve, line_width).part(part).dash(dash));
            }
        };
        if input.band {
            trace(&mut shapes, &fitted.lower, "lower", true, 1.0);
            trace(&mut shapes, &fitted.upper, "upper", true, 1.0);
        }
        let fit: Vec<Option<f64>> = fitted.fit.iter().map(|value| Some(*value)).collect();
        trace(&mut shapes, &fit, "fit", false, 1.5);
    }
    let plotted = |value: &f64| !input.log_x || value.partial_cmp(&0.0) == Some(std::cmp::Ordering::Greater);
    let places: Vec<usize> = (0..input.sorted.len()).filter(|&i| plotted(&input.sorted[i])).collect();
    let dots: Vec<Dot> = places
        .iter()
        .map(|&i| Dot { x: f.x(to_x(input.sorted[i])), y: f.y(ys.get(i).copied().unwrap_or(f64::NAN)), covers: 3.2, reach: 3.2 })
        .collect();
    for one in thin::seen(&dots, width, height) {
        let i = places[one.dot];
        let percent = input.percent.get(i).copied().unwrap_or(f64::NAN);
        shapes.push(
            Shape::circle(dots[one.dot].x, dots[one.dot].y, 3.2, Some(ColorRole::Point), ColorRole::Paper, 0.75)
                .part("point")
                .tip((input.tip)(input.sorted[i], percent))
                .stands_for(0, one.stands_for.iter().map(|&other| (places[other], dots[other].x, dots[other].y))),
        );
    }
    Drawing { width, height, label: input.label.clone(), font_size, shapes }
}
