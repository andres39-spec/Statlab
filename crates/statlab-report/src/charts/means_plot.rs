//! Plots of means, the main effects and interaction plots: a panel per factor (or pair of factors),
//! stacked on one vertical axis so their slopes compare, each with the factor's levels along the
//! bottom and a line or more of means across them, and a dashed reference line at the overall mean.
//! A line breaks where a mean is missing (an empty cell). Lines past the seven category colors come
//! round again dashed, and a key under the panel names each.

use super::axes::{AxisSpec, Decimal, FrameOptions, frame};
use super::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Point, Shape};
use statlab_data::js;

pub struct MeansLineInput {
    /// The line's name in the key; none for a panel of one line.
    pub name: Option<String>,
    pub values: Vec<Option<f64>>,
}

pub struct MeansPanelInput {
    pub title: String,
    pub x_title: String,
    pub labels: Vec<String>,
    pub lines: Vec<MeansLineInput>,
}

/// A point's tooltip: the panel, the line's name, the level and the mean.
pub type PointTip<'a> = &'a dyn Fn(usize, Option<&str>, &str, f64) -> String;

pub struct MeansPlotInput<'a> {
    pub title: String,
    pub y_title: String,
    pub label: String,
    /// The overall mean, and its label beside its line.
    pub reference: Option<(f64, String)>,
    pub panels: Vec<MeansPanelInput>,
    pub decimal: Decimal,
    pub tip: PointTip<'a>,
}

const WIDTH: f64 = 640.0;
const PLOT_HEIGHT: f64 = 250.0;

/// The color and dash of the k-th line.
fn style(k: usize) -> (ColorRole, bool) {
    (CATEGORY_FILLS[k % CATEGORY_FILLS.len()], (k / CATEGORY_FILLS.len()) % 2 == 1)
}

/// One drawing per panel, the first with the plot's title, all on the same vertical axis.
pub fn means_plot_panels(input: &MeansPlotInput) -> Vec<Drawing> {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let values = input.panels.iter().flat_map(|panel| panel.lines.iter().flat_map(|line| line.values.iter().flatten()));
    for value in values.chain(input.reference.as_ref().map(|(at, _)| at)) {
        lo = lo.min(*value);
        hi = hi.max(*value);
    }
    if lo > hi {
        (lo, hi) = (0.0, 1.0);
    }
    let mut drawings = Vec::new();
    for (index, panel) in input.panels.iter().enumerate() {
        let several = panel.lines.len() > 1;
        // The key's rows, laid out before the frame so the panel is tall enough for them.
        let mut items: Vec<(f64, f64, usize)> = Vec::new();
        let mut rows = 0.0;
        if several {
            let mut cursor = 0.0;
            for (k, line) in panel.lines.iter().enumerate() {
                let name = line.name.as_deref().unwrap_or("");
                let width = 30.0 + js::length(name) as f64 * 12.0 * 0.56 + 18.0;
                if cursor + width > WIDTH - 80.0 && cursor > 0.0 {
                    rows += 1.0;
                    cursor = 0.0;
                }
                items.push((cursor, rows, k));
                cursor += width;
            }
            rows += 1.0;
        }
        let mut options = FrameOptions::new(
            WIDTH,
            PLOT_HEIGHT,
            12.0,
            AxisSpec::Band { labels: panel.labels.clone() },
            AxisSpec::linear(lo, hi, 0.08),
            input.decimal,
        );
        if index == 0 {
            options.title = Some(input.title.clone());
        }
        options.subtitle = Some(panel.title.clone());
        options.x_title = Some(panel.x_title.clone());
        options.y_title = Some(input.y_title.clone());
        options.height = PLOT_HEIGHT + if index == 0 { 24.0 } else { 0.0 };
        let f = frame(&options);
        let mut shapes = f.shapes.clone();
        if let Some((at, label)) = &input.reference {
            let y = f.y(*at);
            shapes.push(Shape::line(f.left, y, f.right, y, ColorRole::Muted, 1.0).dash(true).part("reference"));
            shapes.push(
                Shape::text(f.right - 4.0, y - 5.0, label.clone(), ColorRole::Muted).anchor(Anchor::End).size(11.0).part("reference-label"),
            );
        }
        for (k, line) in panel.lines.iter().enumerate() {
            let (color, dashed) = style(k);
            let mut run: Vec<Point> = Vec::new();
            let flush = |run: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
                if run.len() > 1 {
                    shapes.push(Shape::path(std::mem::take(run), color, 2.0).dash(dashed).part("line"));
                }
                run.clear();
            };
            for (i, value) in line.values.iter().enumerate() {
                match value {
                    None => flush(&mut run, &mut shapes),
                    Some(value) => run.push([f.x(i as f64), f.y(*value)]),
                }
            }
            flush(&mut run, &mut shapes);
            for (i, value) in line.values.iter().enumerate() {
                let Some(value) = value else { continue };
                let tip = (input.tip)(index, line.name.as_deref(), panel.labels.get(i).map_or("", String::as_str), *value);
                shapes.push(Shape::circle(f.x(i as f64), f.y(*value), 4.0, Some(color), ColorRole::Paper, 1.0).part("point").tip(tip));
            }
        }
        let mut height = options.height;
        if several {
            for (x, row, k) in &items {
                let (color, dashed) = style(*k);
                let (left, y) = (f.left + x, options.height + 8.0 + row * 20.0);
                shapes.push(Shape::line(left, y, left + 22.0, y, color, 2.0).dash(dashed).part("legend"));
                shapes.push(Shape::circle(left + 11.0, y, 3.0, Some(color), ColorRole::Paper, 0.6));
                let name = panel.lines[*k].name.clone().unwrap_or_default();
                shapes.push(Shape::text(left + 28.0, y + 4.0, name, ColorRole::Text).anchor(Anchor::Start));
            }
            height = options.height + 12.0 + rows * 20.0;
        }
        drawings.push(Drawing { width: WIDTH, height, label: format!("{}: {}", input.label, panel.title), font_size: 12.0, shapes });
    }
    drawings
}
