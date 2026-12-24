//! Charts of variation by nested or crossed factors (P5's multi-vari and variability charts): one
//! slot along the bottom for each combination of the factors' levels, every value drawn as a dot
//! in its slot, lines of centers joined across the slots (a line breaks where a center is missing),
//! and the factors' levels written in rows under the axis, the innermost factor first, each label
//! spanning the slots it holds. A lower panel on the same slots may follow (the variability chart's
//! standard deviations). Lines past the series colors come round again dashed, and a key under the
//! chart names each line that has a name.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, frame, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Point, SERIES, Shape};
use statlab_data::js;

/// A label of a row under the axis: its text and the first and last slot it spans.
pub struct SpanInput {
    pub text: String,
    pub from: usize,
    pub to: usize,
}

/// A row of labels under the axis: a factor's name and its levels.
pub struct LevelRowInput {
    pub name: String,
    pub labels: Vec<SpanInput>,
}

/// A line across the slots, at fractional slot positions; a y missing where it breaks.
pub struct VariationLineInput {
    /// Left out of the key when empty.
    pub name: String,
    pub xs: Vec<f64>,
    pub ys: Vec<Option<f64>>,
    pub color: Option<usize>,
    pub dashed: bool,
    /// Each point drawn as a mark.
    pub marks: bool,
}

/// A panel's lines and its dashed reference line.
pub struct VariationPanelInput {
    pub y_title: String,
    pub lines: Vec<VariationLineInput>,
    pub reference: Option<(f64, String)>,
}

/// A point's tooltip: the slot's labels joined, and the value.
pub type SlotTip<'a> = &'a dyn Fn(usize, f64) -> String;

pub struct VariationPlotInput<'a> {
    pub title: String,
    pub label: String,
    pub slots: usize,
    pub rows: Vec<LevelRowInput>,
    /// Every value of each slot, drawn as dots in the upper panel; may be empty.
    pub points: Vec<Vec<f64>>,
    pub upper: VariationPanelInput,
    pub lower: Option<VariationPanelInput>,
    pub decimal: Decimal,
    pub tip: SlotTip<'a>,
}

const WIDTH: f64 = 640.0;
const UPPER_HEIGHT: f64 = 300.0;
const LOWER_HEIGHT: f64 = 170.0;
const ROW: f64 = 18.0;

fn style(k: usize, line: &VariationLineInput) -> (ColorRole, bool) {
    let place = line.color.unwrap_or(k);
    (SERIES[place % SERIES.len()], line.dashed || (place / SERIES.len()) % 2 == 1)
}

fn extent(values: impl Iterator<Item = f64>) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for value in values {
        lo = lo.min(value);
        hi = hi.max(value);
    }
    if lo > hi { (0.0, 1.0) } else { (lo, hi) }
}

/// One panel: its frame on the slots, the reference line and the lines; the rows of labels when
/// it is the last panel.
fn panel(input: &VariationPlotInput, panel: &VariationPanelInput, first: bool, last: bool, left_room: f64) -> Drawing {
    let small = 12.0 * 0.92;
    let points = if first { input.points.iter().flatten().copied().collect() } else { Vec::new() };
    let ys = panel.lines.iter().flat_map(|line| line.ys.iter().flatten().copied());
    let (lo, hi) = extent(ys.chain(points).chain(panel.reference.as_ref().map(|(at, _)| *at)));
    let slots = input.slots.max(1) as f64;
    let x = AxisSpec::Custom { lo: -0.5, hi: slots - 0.5, ticks: Vec::new() };
    let base = if first { UPPER_HEIGHT } else { LOWER_HEIGHT };
    let rows = if last { input.rows.len() as f64 } else { 0.0 };
    let mut options = FrameOptions::new(
        WIDTH,
        base + rows * ROW + if first { 24.0 } else { 0.0 },
        12.0,
        x,
        AxisSpec::linear(lo, hi, 0.08),
        input.decimal,
    );
    if first {
        options.title = Some(input.title.clone());
    }
    options.y_title = Some(panel.y_title.clone());
    options.left_room = Some(left_room);
    options.bottom_room = last.then_some(rows * ROW + 10.0 - 12.0 * 1.9);
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    if let Some((at, label)) = &panel.reference {
        let y = f.y(*at);
        shapes.push(Shape::line(f.left, y, f.right, y, ColorRole::Muted, 1.0).dash(true).part("reference"));
        shapes.push(
            Shape::text(f.right - 4.0, y - 5.0, label.clone(), ColorRole::Muted).anchor(Anchor::End).size(11.0).part("reference-label"),
        );
    }
    // Light separators between the outermost groups, so the families read apart.
    if let Some(outer) = input.rows.last().filter(|row| row.labels.len() > 1) {
        for span in &outer.labels[1..] {
            let at = f.x(span.from as f64 - 0.5);
            shapes.push(Shape::line(at, f.top, at, f.bottom, ColorRole::Grid, 1.0).part("separator"));
        }
    }
    if first {
        for (i, values) in input.points.iter().enumerate() {
            for value in values {
                shapes.push(
                    Shape::circle(f.x(i as f64), f.y(*value), 2.5, Some(ColorRole::Muted), ColorRole::Paper, 0.5)
                        .part("value")
                        .tip((input.tip)(i, *value)),
                );
            }
        }
    }
    for (k, line) in panel.lines.iter().enumerate() {
        let (color, dashed) = style(k, line);
        let mut run: Vec<Point> = Vec::new();
        let flush = |run: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
            if run.len() > 1 {
                shapes.push(Shape::path(std::mem::take(run), color, 2.0).dash(dashed).part("line"));
            }
            run.clear();
        };
        for (x, y) in line.xs.iter().zip(&line.ys) {
            match y {
                Some(y) => run.push([f.x(*x), f.y(*y)]),
                None => flush(&mut run, &mut shapes),
            }
        }
        flush(&mut run, &mut shapes);
        if line.marks {
            for (x, y) in line.xs.iter().zip(&line.ys) {
                let Some(y) = y else { continue };
                let slot = x.round().clamp(0.0, slots - 1.0) as usize;
                shapes.push(
                    Shape::circle(f.x(*x), f.y(*y), 4.0, Some(color), ColorRole::Paper, 1.0).part("point").tip((input.tip)(slot, *y)),
                );
            }
        }
    }
    let mut height = options.height;
    if last {
        for (r, row) in input.rows.iter().enumerate() {
            let y = f.bottom + 4.0 + (r as f64 + 1.0) * ROW - 5.0;
            shapes.push(
                Shape::text(f.left - 7.0, y, clip(&row.name, left_room - 10.0, small), ColorRole::Text)
                    .part("level-name")
                    .anchor(Anchor::End)
                    .size(small),
            );
            // A row whose labels do not fit their slots keeps its name alone; the tooltips name each slot.
            let crowded = row.labels.iter().any(|span| {
                let (a, b) = (f.x(span.from as f64 - 0.5), f.x(span.to as f64 + 0.5));
                text_width(&span.text, small) > b - a - 4.0
            });
            for span in row.labels.iter().filter(|_| !crowded) {
                let (a, b) = (f.x(span.from as f64 - 0.5), f.x(span.to as f64 + 0.5));
                shapes.push(Shape::line(a, y - ROW + 7.0, a, y + 3.0, ColorRole::Grid, 1.0));
                shapes.push(
                    Shape::text((a + b) / 2.0, y, clip(&span.text, b - a - 4.0, small), ColorRole::Muted)
                        .part("level")
                        .anchor(Anchor::Middle)
                        .size(small),
                );
            }
            shapes.push(Shape::line(f.right, y - ROW + 7.0, f.right, y + 3.0, ColorRole::Grid, 1.0));
        }
        // The key of the named lines of every panel.
        let named: Vec<(usize, &VariationLineInput)> = input
            .upper
            .lines
            .iter()
            .chain(input.lower.iter().flat_map(|lower| lower.lines.iter()))
            .enumerate()
            .filter(|(_, l)| !l.name.is_empty())
            .collect();
        if named.len() > 1 {
            let mut cursor = f.left;
            let mut row = 0.0;
            for (k, line) in named {
                let k = if k < input.upper.lines.len() { k } else { k - input.upper.lines.len() };
                let item_width = 30.0 + js::length(&line.name) as f64 * 12.0 * 0.56 + 18.0;
                if cursor + item_width > WIDTH - 8.0 && cursor > f.left {
                    row += 1.0;
                    cursor = f.left;
                }
                let y = height + 8.0 + row * 20.0;
                let (color, dashed) = style(k, line);
                shapes.push(Shape::line(cursor, y, cursor + 22.0, y, color, 2.0).dash(dashed).part("legend"));
                shapes.push(Shape::text(cursor + 28.0, y + 4.0, line.name.clone(), ColorRole::Text).anchor(Anchor::Start));
                cursor += item_width;
            }
            height += 16.0 + (row + 1.0) * 20.0;
        }
    }
    let name = if first { input.label.clone() } else { format!("{}: {}", input.label, panel.y_title) };
    Drawing { width: WIDTH, height, label: name, font_size: 12.0, shapes }
}

/// The chart's panels, the upper first, all on the same slots.
pub fn variation_plot_panels(input: &VariationPlotInput) -> Vec<Drawing> {
    let small = 12.0 * 0.92;
    let names = input.rows.iter().map(|row| text_width(&row.name, small) + 14.0);
    let left_room = names.fold(60.0f64, f64::max).min(160.0);
    let mut drawings = vec![panel(input, &input.upper, true, input.lower.is_none(), left_room)];
    if let Some(lower) = &input.lower {
        drawings.push(panel(input, lower, false, true, left_room));
    }
    drawings
}
