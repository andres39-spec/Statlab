//! Control charts (`src/charts/controlChart.ts`): a statistic per subgroup (or per observation) in
//! time order, joined by a line, with the center line and the control limits. Limits that change
//! from point to point (unequal subgroup sizes) are drawn as steps; stages start new limits after a
//! dashed line. Points that fail a test for special causes are drawn as red squares with the numbers
//! of the tests above them.

use super::axes::{AxisSpec, Decimal, FrameOptions, Tick, frame, max_of, nice_ticks, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Point, Shape};
use super::thin::{self, Dot};
use statlab_data::js;
use std::cmp::Ordering;

#[derive(Clone, Debug, Default)]
pub struct LineLabels {
    pub ucl: Option<String>,
    pub center: Option<String>,
    pub lcl: Option<String>,
}

pub struct ControlPanel<'a> {
    pub y_title: String,
    /// The plotted statistic, point by point; None where there is none (a missing value).
    pub values: Vec<Option<f64>>,
    pub center: Vec<Option<f64>>,
    /// None where a limit does not exist, such as a lower limit below zero for a count.
    pub ucl: Vec<Option<f64>>,
    pub lcl: Vec<Option<f64>>,
    /// The tests each point fails; empty for most. A 0 marks a point outside its limits with no test
    /// to name (the analysis of means' decision chart): its square is drawn without a number.
    pub failures: Vec<Vec<f64>>,
    /// Text at the right end of each line, such as "UCL=10.52"; None to leave a line unlabelled.
    pub labels: LineLabels,
    /// Tooltip of a point.
    pub tip: &'a dyn Fn(usize, f64) -> String,
    /// The values behind each point, such as a subgroup's observations under its mean (run charts), drawn as small marks.
    pub observations: Option<Vec<Vec<Option<f64>>>>,
    /// Values the statistic can take, drawn as light lines instead of the grid (the chunky-data check).
    pub levels: Option<Vec<f64>>,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub start: usize,
    pub name: String,
}

pub struct ControlChartInput<'a> {
    pub title: String,
    pub subtitle: Option<String>,
    pub label: String,
    pub x_title: String,
    /// One panel, or two that share the time axis (Xbar-R, Xbar-S, I-MR).
    pub panels: Vec<ControlPanel<'a>>,
    /// Where each stage starts (a point index) and its name; empty without stages.
    pub stages: Vec<Stage>,
    /// Labels of the time axis by point; None to count 1, 2, 3…
    pub x_labels: Option<Vec<String>>,
    pub decimal: Decimal,
}

/// How large a chart is drawn: its width, each panel's height without the title, and the text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartSize {
    pub width: f64,
    pub panel_height: f64,
    pub font: f64,
}

/// The size of a chart in the Output pane and in reports.
pub const USUAL_SIZE: ChartSize = ChartSize { width: 680.0, panel_height: 290.0, font: 12.0 };

/// Runs of consecutive points [from, to) inside one stage with a value for `at`.
fn runs(length: usize, stage_starts: &[usize], has: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from: Option<usize> = None;
    for i in 0..=length {
        let breaks = i == length || !has(i) || (stage_starts.contains(&i) && i > 0);
        if breaks && let Some(start) = from {
            out.push((start, i));
            from = None;
        }
        if i < length && has(i) && from.is_none() {
            from = Some(i);
        }
    }
    out
}

/// Moves labels apart so none overlaps the next, keeping their order.
fn spread(ys: &[f64], gap: f64) -> Vec<f64> {
    let mut order: Vec<(f64, usize)> = ys.iter().enumerate().map(|(i, y)| (*y, i)).collect();
    order.sort_by(|a, b| {
        let d = a.0 - b.0;
        if d < 0.0 {
            Ordering::Less
        } else if d > 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
    let mut out = ys.to_vec();
    let mut last = f64::NEG_INFINITY;
    for (y, i) in order {
        let at = js::max(y, last + gap);
        out[i] = at;
        last = at;
    }
    out
}

/// Room for a panel's labels: its y tick labels on the left, its limit labels on the right.
#[derive(Clone, Copy, Debug)]
struct Margins {
    left: f64,
    right: f64,
}

fn panel_drawing(
    input: &ControlChartInput,
    panel: &ControlPanel,
    first: bool,
    margins: Option<Margins>,
    size: ChartSize,
) -> (Drawing, Margins) {
    let ChartSize { width, panel_height, font } = size;
    let length = js::max(1.0, panel.values.len() as f64);
    let stage_starts: Vec<usize> = input.stages.iter().map(|stage| stage.start).collect();
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut lists: Vec<&Vec<Option<f64>>> = vec![&panel.values, &panel.center, &panel.ucl, &panel.lcl];
    if let Some(observations) = &panel.observations {
        lists.extend(observations.iter());
    }
    for list in lists {
        for value in list.iter().flatten() {
            if *value < lo {
                lo = *value;
            }
            if *value > hi {
                hi = *value;
            }
        }
    }
    if lo > hi {
        (lo, hi) = (0.0, 1.0);
    }
    let (d_lo, d_hi) = (0.5 - js::max(0.0, length * 0.01), length + 0.5 + js::max(0.0, length * 0.01));
    let count = js::max(3.0, js::round(width / (if input.x_labels.is_some() { 110.0 } else { 80.0 } * font / 12.0)));
    let ticks: Vec<Tick> = nice_ticks(1.0, length, count, true)
        .ticks
        .into_iter()
        .filter(|at| *at >= 1.0 && *at <= length)
        .map(|at| Tick {
            at,
            label: match &input.x_labels {
                Some(labels) => labels.get(at as usize - 1).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| "*".to_owned()),
                None => js::number_to_string(at),
            },
        })
        .collect();
    let labels: Vec<&String> = [&panel.labels.ucl, &panel.labels.center, &panel.labels.lcl].into_iter().flatten().collect();
    let right_room =
        if labels.is_empty() { 0.0 } else { max_of(f64::NEG_INFINITY, labels.iter().map(|text| text_width(text, font * 0.92))) + 12.0 };
    let subtitle = input.subtitle.as_deref().filter(|subtitle| !subtitle.is_empty());
    let height = panel_height + if first { font * 2.4 + if subtitle.is_some() { font * 1.3 } else { 0.0 } } else { 0.0 };
    let mut options = FrameOptions::new(
        width,
        height,
        font,
        AxisSpec::Custom { lo: d_lo, hi: d_hi, ticks },
        AxisSpec::linear(lo, hi, 0.08),
        input.decimal,
    );
    if first {
        options.title = Some(input.title.clone());
        options.subtitle = input.subtitle.clone();
    }
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(panel.y_title.clone());
    options.right_room = Some(js::max(right_room, margins.map_or(0.0, |margins| margins.right)));
    options.left_room = margins.map(|margins| margins.left);
    options.grid = panel.levels.is_none();
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    let x = |index: f64| f.x(index + 1.0);
    for level in panel.levels.iter().flatten() {
        shapes.push(Shape::line(f.left, f.y(*level), f.right, f.y(*level), ColorRole::Grid, 1.2).part("level").dash(true));
    }

    // Stage boundaries, and the stages' names on the top panel.
    for (k, stage) in input.stages.iter().enumerate() {
        let start = stage.start as f64;
        if k > 0 {
            shapes.push(Shape::line(x(start - 0.5), f.top, x(start - 0.5), f.bottom, ColorRole::Muted, 1.0).part("stage").dash(true));
        }
        if !first {
            continue;
        }
        let end = input.stages.get(k + 1).map_or(length, |next| next.start as f64);
        let middle = (x(start - 0.5) + x(end - 0.5)) / 2.0;
        shapes.push(
            Shape::text(middle, f.top + font, stage.name.clone(), ColorRole::Muted)
                .part("stage-name")
                .anchor(Anchor::Middle)
                .size(font * 0.92),
        );
    }

    // The center line and limits: one segment per point, merged while the value stays the same.
    let line = |shapes: &mut Vec<Shape>, values: &[Option<f64>], part: &str, color: ColorRole| {
        for (from, to) in runs(values.len(), &stage_starts, |i| values[i].is_some()) {
            let mut points: Vec<Point> = Vec::new();
            for (i, value) in values.iter().enumerate().take(to).skip(from) {
                let y = f.y(value.unwrap_or(f64::NAN));
                let i = i as f64;
                // A change of value steps up or down halfway between two points.
                match points.last_mut() {
                    Some(previous) if (previous[1] - y).abs() < 1e-9 => previous[0] = x(i + 0.5),
                    _ => {
                        points.push([x(i - 0.5), y]);
                        points.push([x(i + 0.5), y]);
                    }
                }
            }
            shapes.push(Shape::path(thin::line(&points), color, if color == ColorRole::Limit { 1.4 } else { 1.6 }).part(part));
        }
    };
    line(&mut shapes, &panel.ucl, "ucl", ColorRole::Limit);
    line(&mut shapes, &panel.lcl, "lcl", ColorRole::Limit);
    line(&mut shapes, &panel.center, "center", ColorRole::Center);

    // The observations behind each point, small and muted.
    if let Some(observations) = &panel.observations {
        let at = |(i, values): (usize, &Vec<Option<f64>>)| {
            let cx = x(i as f64);
            values.iter().flatten().map(|value| Dot { x: cx, y: f.y(*value), covers: 1.5, reach: 1.5 }).collect::<Vec<_>>()
        };
        let dots: Vec<Dot> = observations.iter().enumerate().flat_map(at).collect();
        for one in thin::seen(&dots, width, height) {
            let Dot { x, y, .. } = dots[one.dot];
            shapes.push(Shape::circle(x, y, 1.5, Some(ColorRole::Muted), ColorRole::Muted, 0.0).part("observation"));
        }
    }

    // The statistic: a line through the points, broken at missing values and between stages.
    for (from, to) in runs(panel.values.len(), &stage_starts, |i| panel.values[i].is_some()) {
        if to - from > 1 {
            let points: Vec<Point> = (from..to).map(|i| [x(i as f64), f.y(panel.values[i].unwrap_or(f64::NAN))]).collect();
            shapes.push(Shape::path(thin::line(&points), ColorRole::Muted, 1.0).part("line"));
        }
    }
    let r = js::max(1.6, js::min(3.2 * font / 12.0, ((f.right - f.left) / length) * 0.3));
    let shown: Vec<(usize, f64)> = panel.values.iter().enumerate().filter_map(|(i, value)| Some((i, (*value)?))).collect();
    let dots: Vec<Dot> =
        shown.iter().map(|&(i, value)| Dot { x: x(i as f64), y: f.y(value), covers: r, reach: 1.2 * (r + 0.8) }).collect();
    for one in thin::seen(&dots, width, height) {
        let (i, value) = shown[one.dot];
        let failed = panel.failures.get(i).map_or(&[][..], |failed| &failed[..]);
        let (cx, cy) = (dots[one.dot].x, dots[one.dot].y);
        let marks = one.stands_for.iter().map(|&other| (shown[other].0, dots[other].x, dots[other].y));
        if failed.is_empty() {
            shapes.push(
                Shape::circle(cx, cy, r, Some(ColorRole::Point), ColorRole::Paper, 0.6)
                    .part("point")
                    .tip((panel.tip)(i, value))
                    .stands_for(0, marks),
            );
            continue;
        }
        let s = r + 0.8;
        shapes.push(
            Shape::rect(cx - s, cy - s, 2.0 * s, 2.0 * s, Some(ColorRole::Limit), ColorRole::Paper, 0.6)
                .part("alarm")
                .tip((panel.tip)(i, value))
                .stands_for(0, marks),
        );
        let tests: Vec<String> = failed.iter().filter(|test| **test != 0.0).map(|test| js::number_to_string(*test)).collect();
        if !tests.is_empty() {
            shapes.push(
                Shape::text(cx, cy - s - 3.0, tests.join(","), ColorRole::Limit)
                    .part("alarm-tests")
                    .anchor(Anchor::Middle)
                    .size(font * 0.85),
            );
        }
    }

    // Labels at the right, for the limits that hold at the last point with a value.
    let last = |values: &[Option<f64>]| values.iter().rev().find_map(|value| *value);
    let ends: Vec<(&String, f64, ColorRole)> = [
        (&panel.labels.ucl, last(&panel.ucl), ColorRole::Limit),
        (&panel.labels.center, last(&panel.center), ColorRole::Center),
        (&panel.labels.lcl, last(&panel.lcl), ColorRole::Limit),
    ]
    .into_iter()
    .filter_map(|(text, value, color)| Some((text.as_ref()?, value?, color)))
    .collect();
    let ys = spread(&ends.iter().map(|(_, value, _)| f.y(*value) + font * 0.35).collect::<Vec<_>>(), font * 1.05);
    for (k, (text, _, color)) in ends.iter().enumerate() {
        shapes.push(Shape::text(f.right + 6.0, ys[k], (*text).clone(), *color).part("limit-label").anchor(Anchor::Start).size(font * 0.92));
    }
    (Drawing { width, height, label: input.label.clone(), font_size: font, shapes }, Margins { left: f.left, right: right_room })
}

/// Each panel as its own drawing, the first with the title; stack them for the whole chart.
pub fn control_chart_panels(input: &ControlChartInput) -> Vec<Drawing> {
    control_chart_panels_sized(input, USUAL_SIZE)
}

/// The same chart at another size, such as the plant floor's screen.
pub fn control_chart_panels_sized(input: &ControlChartInput, size: ChartSize) -> Vec<Drawing> {
    let drafts: Vec<(Drawing, Margins)> =
        input.panels.iter().enumerate().map(|(k, panel)| panel_drawing(input, panel, k == 0, None, size)).collect();
    if drafts.len() < 2 {
        return drafts.into_iter().map(|(drawing, _)| drawing).collect();
    }
    // Stacked panels share one time axis: the widest margins on each side for all of them.
    let margins = Margins {
        left: max_of(f64::NEG_INFINITY, drafts.iter().map(|(_, margins)| margins.left)),
        right: max_of(f64::NEG_INFINITY, drafts.iter().map(|(_, margins)| margins.right)),
    };
    input.panels.iter().enumerate().map(|(k, panel)| panel_drawing(input, panel, k == 0, Some(margins), size).0).collect()
}
