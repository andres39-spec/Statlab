//! Capability graphs (`src/charts/capability.ts`): the histogram against the specification limits
//! with the normal curves for σ within (dashed) and σ overall (solid); the capability plot, where
//! the process spread within and overall sits over the tolerance; and the plot of the latest
//! subgroups' values that the capability summary shows under its control charts.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, frame, max_of, min_of, nice_ticks, text_width};
use super::histogram::Bins;
use super::shapes::{Anchor, ColorRole, Drawing, Point, Shape};
use statlab_core::distributions::normal_pdf;
use statlab_data::js;

#[derive(Clone, Copy, Debug, Default)]
pub struct SpecLimits {
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub target: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct HistogramNames {
    pub lsl: String,
    pub usl: String,
    pub target: String,
    pub within: String,
    pub overall: String,
}

pub struct CapabilityHistogramInput<'a> {
    pub spec: SpecLimits,
    pub title: String,
    pub x_title: Option<String>,
    pub y_title: String,
    pub label: String,
    pub bins: Bins<'a>,
    /// The values counted, which scales the curves to the bars.
    pub n: f64,
    /// The mean the curves are centered on.
    pub mean: Option<f64>,
    pub within: Option<f64>,
    pub overall: Option<f64>,
    pub names: HistogramNames,
    pub tip: &'a dyn Fn(f64, f64, f64) -> String,
    pub decimal: Decimal,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

const FONT: f64 = 12.0;

struct LegendItem {
    text: String,
    color: ColorRole,
    dash: bool,
}

/// A legend in one row, centered at y: a short solid or dashed line before each name.
fn legend(items: &[LegendItem], center: f64, y: f64) -> Vec<Shape> {
    let small = FONT * 0.92;
    let widths: Vec<f64> = items.iter().map(|item| 30.0 + text_width(&item.text, small)).collect();
    let mut x = center - (widths.iter().fold(0.0, |a, b| a + b) + 18.0 * (items.len() as f64 - 1.0)) / 2.0;
    let mut shapes = Vec::new();
    for (i, item) in items.iter().enumerate() {
        shapes.push(Shape::line(x, y - 4.0, x + 24.0, y - 4.0, item.color, 2.0).part("legend").dash(item.dash));
        shapes.push(Shape::text(x + 30.0, y, item.text.clone(), ColorRole::Text).size(small));
        x += widths[i] + 18.0;
    }
    shapes
}

/// Vertical lines at the limits and target, named just inside the top of the plot.
fn spec_lines(spec: &SpecLimits, names: &HistogramNames, x: impl Fn(f64) -> f64, top: f64, bottom: f64) -> Vec<Shape> {
    let mut shapes = Vec::new();
    let marks = [
        (spec.lsl, &names.lsl, ColorRole::Limit),
        (spec.target, &names.target, ColorRole::Center),
        (spec.usl, &names.usl, ColorRole::Limit),
    ];
    for (value, name, color) in marks {
        let Some(value) = value else { continue };
        let at = x(value);
        shapes.push(Shape::line(at, top, at, bottom, color, 1.5).part("spec").dash(true));
        shapes.push(Shape::text(at, top - 4.0, name.clone(), color).part("spec-label").anchor(Anchor::Middle).size(FONT * 0.92).bold(true));
    }
    shapes
}

struct Curve {
    sigma: f64,
    color: ColorRole,
    dash: bool,
    text: String,
}

pub fn capability_histogram(input: &CapabilityHistogramInput) -> Drawing {
    let width = input.width.unwrap_or(560.0);
    let height = input.height.unwrap_or(360.0);
    let (edges, counts) = (input.bins.edges, input.bins.counts);
    let bar_width = if edges.len() > 1 { edges[1] - edges[0] } else { 1.0 };
    let mut curves: Vec<Curve> = Vec::new();
    if input.mean.is_some() {
        if let Some(overall) = input.overall.filter(|overall| *overall > 0.0) {
            curves.push(Curve { sigma: overall, color: ColorRole::Curve, dash: false, text: input.names.overall.clone() });
        }
        if let Some(within) = input.within.filter(|within| *within > 0.0) {
            curves.push(Curve { sigma: within, color: ColorRole::Text, dash: true, text: input.names.within.clone() });
        }
    }
    let mean = input.mean.unwrap_or(0.0);
    let height1 = |sigma: f64, x: f64| normal_pdf(x, mean, sigma).unwrap_or(0.0) * input.n * bar_width;
    // The axis covers the bars, the limits and target, and the curves to 3.5σ.
    let mut xs: Vec<f64> =
        [edges.first().copied(), edges.last().copied(), input.spec.lsl, input.spec.usl, input.spec.target].into_iter().flatten().collect();
    for curve in &curves {
        xs.push(mean - 3.5 * curve.sigma);
        xs.push(mean + 3.5 * curve.sigma);
    }
    let lo = if xs.is_empty() { 0.0 } else { min_of(f64::INFINITY, xs.iter().copied()) };
    let hi = if xs.is_empty() { 1.0 } else { max_of(f64::NEG_INFINITY, xs.iter().copied()) };
    let mut top = max_of(0.0, counts.iter().copied());
    for curve in &curves {
        top = js::max(top, height1(curve.sigma, mean));
    }
    let mut options = FrameOptions::new(
        width,
        height,
        FONT,
        AxisSpec::linear(lo, hi, 0.03),
        // Room above the bars for the limits' names.
        AxisSpec::Linear {
            lo: 0.0,
            hi: if top == 0.0 || top.is_nan() { 1.0 } else { top },
            pad: Some(0.16),
            zero: true,
            integer: top >= 4.0,
        },
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.x_title = input.x_title.clone();
    options.y_title = Some(input.y_title.clone());
    options.top_room = Some(if curves.is_empty() { 0.0 } else { FONT * 1.4 });
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    for (i, count) in counts.iter().enumerate() {
        if *count == 0.0 {
            continue;
        }
        let next = edges.get(i + 1).copied().unwrap_or(f64::NAN);
        let x1 = f.x(edges[i]);
        let x2 = f.x(next);
        shapes.push(
            Shape::rect(x1, f.y(*count), x2 - x1, f.y(0.0) - f.y(*count), Some(ColorRole::BoxFill), ColorRole::Box, 1.0)
                .part("bar")
                .tip((input.tip)(edges[i], next, *count)),
        );
    }
    let (from, to) = (lo - 0.03 * (hi - lo), hi + 0.03 * (hi - lo));
    for curve in &curves {
        let points: Vec<Point> = (0..161)
            .map(|i| {
                let x = from + ((to - from) * i as f64) / 160.0;
                [f.x(x), f.y(height1(curve.sigma, x))]
            })
            .collect();
        shapes.push(Shape::path(points, curve.color, 2.0).part(if curve.dash { "within" } else { "overall" }).dash(curve.dash));
    }
    shapes.extend(spec_lines(&input.spec, &input.names, |value| f.x(value), f.top + FONT + 2.0, f.bottom));
    if !curves.is_empty() {
        let items: Vec<LegendItem> =
            curves.iter().map(|curve| LegendItem { text: curve.text.clone(), color: curve.color, dash: curve.dash }).collect();
        shapes.extend(legend(&items, (f.left + f.right) / 2.0, f.top - FONT * 0.6));
    }
    Drawing { width, height, label: input.label.clone(), font_size: FONT, shapes }
}

#[derive(Clone, Debug, Default)]
pub struct PlotTexts {
    pub within: String,
    pub overall: String,
    pub specs: String,
}

pub struct CapabilityPlotInput {
    pub spec: SpecLimits,
    pub title: String,
    pub label: String,
    pub mean: Option<f64>,
    pub within: Option<f64>,
    pub overall: Option<f64>,
    /// The spread drawn on each side of the mean, in σ: half the tolerance setting (3 for 6σ).
    pub half: f64,
    pub names: PlotTexts,
    pub tip: PlotTexts,
    pub decimal: Decimal,
    pub width: Option<f64>,
}

/// The process spread within and overall (mean ± half·σ) above the specification, on one axis.
pub fn capability_plot(input: &CapabilityPlotInput) -> Drawing {
    let width = input.width.unwrap_or(560.0);
    struct Row {
        name: String,
        low: Option<f64>,
        high: Option<f64>,
        mark: Option<f64>,
        tip: String,
        color: ColorRole,
    }
    let spread = |sigma: Option<f64>| match (input.mean, sigma) {
        (Some(mean), Some(sigma)) if sigma > 0.0 => (Some(mean - input.half * sigma), Some(mean + input.half * sigma)),
        _ => (None, None),
    };
    let (within_low, within_high) = spread(input.within);
    let (overall_low, overall_high) = spread(input.overall);
    let rows = [
        Row {
            name: input.names.within.clone(),
            low: within_low,
            high: within_high,
            mark: input.mean,
            tip: input.tip.within.clone(),
            color: ColorRole::Text,
        },
        Row {
            name: input.names.overall.clone(),
            low: overall_low,
            high: overall_high,
            mark: input.mean,
            tip: input.tip.overall.clone(),
            color: ColorRole::Curve,
        },
        Row {
            name: input.names.specs.clone(),
            low: input.spec.lsl,
            high: input.spec.usl,
            mark: input.spec.target,
            tip: input.tip.specs.clone(),
            color: ColorRole::Limit,
        },
    ];
    let values: Vec<f64> = rows.iter().flat_map(|row| [row.low, row.high, row.mark]).flatten().collect();
    let lo = if values.is_empty() { 0.0 } else { min_of(f64::INFINITY, values.iter().copied()) };
    let hi = if values.is_empty() { 1.0 } else { max_of(f64::NEG_INFINITY, values.iter().copied()) };
    let height = 46.0 + rows.len() as f64 * 32.0;
    let mut options = FrameOptions::new(
        width,
        height,
        FONT,
        AxisSpec::linear(lo, hi, 0.06),
        AxisSpec::Band { labels: rows.iter().rev().map(|row| row.name.clone()).collect() },
        input.decimal,
    );
    options.subtitle = Some(input.title.clone());
    options.grid = false;
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    for (i, row) in rows.iter().enumerate() {
        let y = f.y((rows.len() - 1 - i) as f64);
        if row.low.is_none() && row.high.is_none() {
            continue;
        }
        // A one-sided specification runs off the plot on its open side.
        let x1 = row.low.map_or(f.left, |low| f.x(low));
        let x2 = row.high.map_or(f.right, |high| f.x(high));
        shapes.push(Shape::line(x1, y, x2, y, row.color, 2.5).part("interval").tip(row.tip.clone()));
        if row.low.is_some() {
            shapes.push(Shape::line(x1, y - 7.0, x1, y + 7.0, row.color, 2.5));
        }
        if row.high.is_some() {
            shapes.push(Shape::line(x2, y - 7.0, x2, y + 7.0, row.color, 2.5));
        }
        if let Some(mark) = row.mark {
            shapes.push(Shape::line(f.x(mark), y - 4.0, f.x(mark), y + 4.0, row.color, 2.0).part("mark"));
        }
    }
    Drawing { width, height, label: input.label.clone(), font_size: FONT, shapes }
}

pub struct LastSubgroupsInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    /// The number of the first subgroup shown, counting from 1.
    pub first: f64,
    pub subgroups: Vec<Vec<f64>>,
    /// Single values are joined by a line.
    pub individuals: bool,
    /// A reference line, such as the mean of all the data.
    pub center: Option<f64>,
    /// Names under the subgroups, by subgroup number counting from 1 (such as their IDs); None for the numbers.
    pub x_labels: Option<Vec<String>>,
    pub tip: &'a dyn Fn(f64, f64) -> String,
    pub decimal: Decimal,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub left_room: Option<f64>,
}

/// Each of the latest subgroups' values above its subgroup's number.
pub fn last_subgroups_plot(input: &LastSubgroupsInput) -> Drawing {
    let width = input.width.unwrap_or(560.0);
    let height = input.height.unwrap_or(260.0);
    let mut values: Vec<f64> = input.subgroups.iter().flatten().copied().collect();
    if let Some(center) = input.center {
        values.push(center);
    }
    let count = js::max(1.0, input.subgroups.len() as f64);
    let last = input.first + count - 1.0;
    let labels = input.x_labels.as_ref();
    let ticks: Vec<Tick> =
        nice_ticks(input.first, last, js::max(3.0, js::round(width / if labels.is_some() { 110.0 } else { 80.0 })), true)
            .ticks
            .into_iter()
            .filter(|at| *at >= input.first && *at <= last)
            .map(|at| Tick {
                at,
                label: match labels {
                    Some(labels) => {
                        let index = at - 1.0;
                        let label = if index >= 0.0 { labels.get(index as usize) } else { None };
                        label.filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| "*".to_owned())
                    }
                    None => js::number_to_string(at),
                },
            })
            .collect();
    let mut options = FrameOptions::new(
        width,
        height,
        FONT,
        AxisSpec::Custom { lo: input.first - 0.5, hi: last + 0.5, ticks },
        AxisSpec::linear(
            if values.is_empty() { 0.0 } else { min_of(f64::INFINITY, values.iter().copied()) },
            if values.is_empty() { 1.0 } else { max_of(f64::NEG_INFINITY, values.iter().copied()) },
            0.08,
        ),
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.left_room = input.left_room;
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    if let Some(center) = input.center {
        shapes.push(Shape::line(f.left, f.y(center), f.right, f.y(center), ColorRole::Center, 1.5).part("center").dash(true));
    }
    if input.individuals {
        // Runs of consecutive values, broken where one is missing.
        let mut run: Vec<Point> = Vec::new();
        let flush = |run: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
            if run.len() > 1 {
                shapes.push(Shape::path(std::mem::take(run), ColorRole::Point, 1.25).part("series"));
            }
            run.clear();
        };
        for (i, group) in input.subgroups.iter().enumerate() {
            match group.first() {
                None => flush(&mut run, &mut shapes),
                Some(value) => run.push([f.x(input.first + i as f64), f.y(*value)]),
            }
        }
        flush(&mut run, &mut shapes);
    }
    for (i, group) in input.subgroups.iter().enumerate() {
        for (j, value) in group.iter().enumerate() {
            let at = input.first + i as f64;
            shapes.push(
                Shape::circle(f.x(at), f.y(*value), 3.2, Some(ColorRole::Point), ColorRole::Paper, 0.75)
                    .part("point")
                    .tip((input.tip)(at, *value))
                    .stands_for(i, [(j, f.x(at), f.y(*value))]),
            );
        }
    }
    Drawing { width, height, label: input.label.clone(), font_size: FONT, shapes }
}
