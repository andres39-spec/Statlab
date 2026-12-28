//! Probability plots up to four to a graph, two to a row (P11): distribution identification's and
//! the Johnson transformation's. Each plot puts the values against a distribution's own scale, so
//! that data from it fall on a straight line, with the fitted line and its limits; values of
//! distributions of logarithms run on a log scale.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, format_tick, frame, max_of, min_of};
use super::geometry::{Box, clip_path};
use super::probability_plot::log_ticks;
use super::shapes::{Anchor, ColorRole, Drawing, Point, Shape, moved};
use super::thin::{self, Dot};
use statlab_data::js;

pub struct FitPlotInput {
    pub title: String,
    /// The smaller line under the title: the statistic and its p-value.
    pub note: String,
    pub x_title: String,
    /// Values on a log scale (those above 0 are drawn).
    pub log_x: bool,
    /// The values drawn and their places on the distribution's scale.
    pub xs: Vec<f64>,
    pub scores: Vec<f64>,
    /// The line's places on that scale, with its value and limits at each.
    pub heights: Vec<f64>,
    pub line: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
    /// Percents and their places.
    pub ticks: Vec<(f64, f64)>,
}

pub struct FitPanelsInput<'a> {
    pub title: String,
    pub label: String,
    pub y_title: String,
    pub plots: Vec<FitPlotInput>,
    /// The percent each point stands for.
    pub shares: &'a [f64],
    /// A point's tooltip, from the plot's title, the value and its percent.
    pub tip: &'a dyn Fn(&str, f64, f64) -> String,
    pub decimal: Decimal,
}

const WIDTH: f64 = 340.0;
const HEIGHT: f64 = 280.0;
const HEAD: f64 = 30.0;

fn one(input: &FitPanelsInput, plot: &FitPlotInput) -> Vec<Shape> {
    let to_x = |v: f64| if plot.log_x { libm::log10(v) } else { v };
    let shown = |v: f64| v.is_finite() && (!plot.log_x || v > 0.0);
    let places: Vec<usize> = (0..plot.xs.len().min(plot.scores.len())).filter(|i| shown(plot.xs[*i])).collect();
    let height_at = |percent: f64| plot.ticks.iter().find(|(p, _)| *p == percent).map_or(0.0, |(_, h)| *h);
    let of = |i: usize| plot.scores[i];
    let lo = min_of(height_at(1.0), places.iter().map(|i| of(*i)));
    let hi = max_of(height_at(99.0), places.iter().map(|i| of(*i)));
    let pad = 0.04 * (hi - lo);
    let (lo, hi) = (lo - pad, hi + pad);
    // Percents that would write over each other are left out, the middle ones first kept.
    let mut kept: Vec<(f64, f64)> = Vec::new();
    let room = (hi - lo) / 15.0;
    for percent in [50.0, 1.0, 99.0, 10.0, 90.0, 25.0, 75.0, 5.0, 95.0, 0.1, 99.9] {
        let at = height_at(percent);
        if plot.ticks.iter().any(|(p, _)| *p == percent) && at >= lo && at <= hi && kept.iter().all(|(_, h)| (h - at).abs() >= room) {
            kept.push((percent, at));
        }
    }
    kept.sort_by(|a, b| a.1.total_cmp(&b.1));
    let ticks = kept
        .into_iter()
        .map(|(p, at)| Tick { at, label: format_tick(p, usize::from(!(1.0..=99.0).contains(&p)), input.decimal) })
        .collect();
    // The horizontal axis holds the values, and the line and its limits within the percents shown,
    // though never more than the values' own range beyond them on either side.
    let xs: Vec<f64> = places.iter().map(|i| to_x(plot.xs[*i])).collect();
    let (from, to) = (min_of(f64::INFINITY, xs.iter().copied()), max_of(f64::NEG_INFINITY, xs.iter().copied()));
    let reach = js::max(to - from, if plot.log_x { 0.04 } else { 0.0 });
    let (mut first, mut last) = (from, to);
    for values in [&plot.line, &plot.lower, &plot.upper] {
        for (v, h) in values.iter().zip(&plot.heights) {
            if let Some(v) = v.filter(|v| shown(*v))
                && *h >= lo
                && *h <= hi
            {
                first = js::min(first, js::max(to_x(v), from - 0.5 * reach));
                last = js::max(last, js::min(to_x(v), to + 0.5 * reach));
            }
        }
    }
    let x_axis = if plot.log_x {
        let pad = js::max((last - first) * 0.04, 0.01);
        AxisSpec::Custom { lo: first - pad, hi: last + pad, ticks: log_ticks(first - pad, last + pad, input.decimal) }
    } else {
        AxisSpec::linear(first, last, 0.04)
    };
    let mut options = FrameOptions::new(WIDTH, HEIGHT, 11.0, x_axis, AxisSpec::Custom { lo, hi, ticks }, input.decimal);
    options.title = Some(plot.title.clone());
    options.subtitle = Some(plot.note.clone());
    options.x_title = Some(plot.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    let f = frame(&options);
    let area = Box { left: f.left, right: f.right, top: f.top, bottom: f.bottom };
    let mut shapes = f.shapes.clone();
    for (values, part, dash, width) in
        [(&plot.lower, "lower", true, 1.0), (&plot.upper, "upper", true, 1.0), (&plot.line, "fit", false, 1.5)]
    {
        let points: Vec<Point> = values
            .iter()
            .zip(&plot.heights)
            .filter_map(|(v, h)| Some([f.x(to_x(v.filter(|v| shown(*v))?)), f.y(*h)]))
            .filter(|point| point.iter().all(|v| v.is_finite()))
            .collect();
        for piece in clip_path(&points, &area) {
            shapes.push(Shape::path(piece, ColorRole::Curve, width).part(part).dash(dash));
        }
    }
    let dots: Vec<Dot> = places.iter().map(|i| Dot { x: f.x(to_x(plot.xs[*i])), y: f.y(of(*i)), covers: 2.6, reach: 2.6 }).collect();
    for one in thin::seen(&dots, WIDTH, HEIGHT) {
        let i = places[one.dot];
        let share = input.shares.get(i).copied().unwrap_or(f64::NAN);
        shapes.push(
            Shape::circle(dots[one.dot].x, dots[one.dot].y, 2.6, Some(ColorRole::Point), ColorRole::Paper, 0.6).part("point").tip((input
                .tip)(
                &plot.title,
                plot.xs[i],
                share,
            )),
        );
    }
    shapes
}

pub fn fit_panels_drawing(input: &FitPanelsInput) -> Drawing {
    let columns = input.plots.len().min(2) as f64;
    let rows = input.plots.len().div_ceil(2) as f64;
    let width = WIDTH * columns;
    let mut shapes =
        vec![Shape::text(width / 2.0, 19.0, input.title.clone(), ColorRole::Text).anchor(Anchor::Middle).size(14.0).bold(true)];
    for (k, plot) in input.plots.iter().enumerate() {
        let (dx, dy) = ((k % 2) as f64 * WIDTH, HEAD + (k / 2) as f64 * HEIGHT);
        shapes.extend(one(input, plot).iter().map(|shape| moved(shape, dx, dy)));
    }
    Drawing { width, height: HEAD + rows * HEIGHT, label: input.label.clone(), font_size: 11.0, shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plot(log_x: bool) -> FitPlotInput {
        FitPlotInput {
            title: "Weibull".to_owned(),
            note: "AD = 0.3".to_owned(),
            x_title: "Hours".to_owned(),
            log_x,
            xs: vec![1.0, 2.0, 4.0, 8.0],
            scores: vec![-1.5, -0.4, 0.4, 1.5],
            heights: vec![-3.0, 0.0, 3.0],
            line: vec![None, Some(3.0), Some(20.0)],
            lower: vec![Some(-1.0), Some(2.0), Some(9.0)],
            upper: vec![Some(1.0), Some(4.0), Some(1e9)],
            ticks: vec![(1.0, -2.33), (50.0, 0.0), (99.0, 2.33)],
        }
    }

    #[test]
    fn draws_two_to_a_row() {
        for (count, width, height) in [(1, 340.0, 310.0), (2, 680.0, 310.0), (3, 680.0, 590.0), (4, 680.0, 590.0)] {
            let drawing = fit_panels_drawing(&FitPanelsInput {
                title: "Plots".to_owned(),
                label: "Plots".to_owned(),
                y_title: "Percent".to_owned(),
                plots: (0..count).map(|k| plot(k % 2 == 0)).collect(),
                shares: &[16.0, 39.0, 61.0, 84.0],
                tip: &|title, value, share| format!("{title} {value} {share}"),
                decimal: Decimal::Point,
            });
            assert_eq!((drawing.width, drawing.height), (width, height));
            let svg = format!("{:?}", drawing.shapes);
            assert!(!svg.contains("NaN") && svg.contains("Weibull 8 84"), "{svg}");
        }
    }

    /// 0.15 once read 0.2, beside the tick at 0.2 itself.
    #[test]
    fn no_two_ticks_of_a_log_axis_read_the_same() {
        for power in -9..=9 {
            for (low, high) in [(0.0, 1.0), (0.15, 0.95), (0.0, 2.5), (0.0, 5.0)] {
                let labels: Vec<String> =
                    log_ticks(f64::from(power) + low, f64::from(power) + high, Decimal::Point).into_iter().map(|tick| tick.label).collect();
                let mut once = labels.clone();
                once.dedup();
                assert_eq!(labels, once, "from 10^{} to 10^{}", f64::from(power) + low, f64::from(power) + high);
            }
        }
        let labels = |lo: f64, hi: f64| log_ticks(lo, hi, Decimal::Point).into_iter().map(|tick| tick.label).collect::<Vec<_>>();
        assert_eq!(labels(-1.01, -0.69), ["0.1", "0.15", "0.2"]);
        assert_eq!(labels(-0.01, 0.31), ["1", "1.5", "2"]);
        assert_eq!(labels(0.99, 1.31), ["10", "15", "20"]);
    }
}
