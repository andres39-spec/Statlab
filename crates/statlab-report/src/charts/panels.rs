//! Small multiples (P10, the Graph builder): one kind of picture in as many as 24 panels on a grid,
//! each with a frame of its own (`axes.rs`) and the marks the single graphs draw (`groups.rs`,
//! `scatter.rs`, `category_map.rs`). Panels that share a scale share it for the same Y column up and
//! down and for every panel across, so heights compare; a color's legend, or a map's bands, lie
//! beneath.

use serde::Deserialize;

use super::axes::{AxisSpec, Decimal, Frame, FrameOptions, Tick, clip, frame, max_of, text_width};
use super::category_map::{band_of, color_of, ink_on};
use super::geometry::{Box, clip_line};
use super::groups::{PLAIN, Paint, Place, PointGroup, VerticalBox, box_marks, interval_marks, mean_mark, point_marks};
use super::scatter::{LegendEntry, MarkerSymbol, SYMBOLS, legend_shapes, marker};
use super::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Point, Shape, moved};
use statlab_data::js;

/// A straight line over a stretch of the axis.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct PanelLine {
    pub intercept: f64,
    pub slope: f64,
    pub from: f64,
    pub to: f64,
}

/// One group of a panel: its places among X's labels and the colors, and what its marks need.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct PanelGroup {
    pub x: Option<usize>,
    pub color: Option<usize>,
    #[serde(rename = "N")]
    pub n: f64,
    pub mean: Option<f64>,
    pub median: Option<f64>,
    pub value: Option<f64>,
    pub q1: Option<f64>,
    pub q3: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub values: Vec<f64>,
    pub centers: Vec<f64>,
    pub counts: Vec<f64>,
    /// [x, y] or [x, y, size]; a missing y breaks a series.
    pub points: Vec<Vec<Option<f64>>>,
    pub line: Option<PanelLine>,
}

pub struct PanelInput<'a> {
    pub title: Option<String>,
    pub y_title: String,
    /// The Y column it draws: panels of the same one share their vertical scale.
    pub y: usize,
    pub edges: &'a [f64],
    pub width: f64,
    pub breaks: &'a [f64],
    pub groups: &'a [PanelGroup],
}

/// What a mark's tip tells about: a group's own mark, one of its values, a bar of a histogram or a
/// stack of dots (its place among the counts), a point, or its fitted line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Group,
    Mean,
    Value(f64),
    Bar(usize),
    Point(usize),
    Line,
}

pub struct PanelsInput<'a> {
    pub kind: &'a str,
    pub title: String,
    pub label: String,
    pub x_title: String,
    /// Before the colors' names in the legend; beside the rows of a map.
    pub color_title: String,
    pub labels: &'a [String],
    pub colors: &'a [String],
    /// What a histogram's bars count.
    pub count_title: String,
    pub shared: bool,
    /// The groups' means (or values) joined across X, or a scatterplot's points.
    pub connect: bool,
    pub means: bool,
    pub fit: bool,
    pub decimal: Decimal,
    /// A series' rows, and what its axis shows at some of them.
    pub length: f64,
    pub ticks: Option<Vec<Tick>>,
    pub panels: Vec<PanelInput<'a>>,
    /// A value as a map's cell and its key write it.
    pub text: &'a dyn Fn(usize, f64) -> String,
    pub tip: &'a dyn Fn(usize, &PanelGroup, Mark) -> String,
}

const FONT: f64 = 12.0;
const SMALL: f64 = 11.0;
const GAP: f64 = 10.0;
/// The radius of the largest point with a size of its own.
const LARGEST: f64 = 16.0;
/// The room under a map for X's title and the key of its bands.
const MAP_KEY: f64 = 46.0;
/// A series marks its points only while they are few enough to tell apart.
const MARKED: usize = 150;

/// The i-th color with its symbol: the seven colors as circles, then as squares, and so on.
pub fn style(i: usize) -> (ColorRole, MarkerSymbol) {
    (CATEGORY_FILLS[i % CATEGORY_FILLS.len()], SYMBOLS[(i / CATEGORY_FILLS.len()) % SYMBOLS.len()])
}

/// How many panels stand side by side: as `panels` need, or one row for each Y column.
fn columns_of(panels: &[PanelInput]) -> usize {
    let ys = panels.iter().map(|panel| panel.y).max().unwrap_or(0) + 1;
    let levels = panels.len().div_ceil(ys);
    if ys > 1 && levels > 1 {
        return levels.min(4);
    }
    match panels.len() {
        0 | 1 => 1,
        2 | 4 => 2,
        3 | 5 | 6 => 3,
        _ => 4,
    }
}

/// The scales of a set of panels: what the marks span across and up.
#[derive(Clone, Copy)]
struct Scales {
    x: (f64, f64),
    y: (f64, f64),
}

fn span(values: impl IntoIterator<Item = f64>) -> (f64, f64) {
    values.into_iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (js::min(lo, v), js::max(hi, v)))
}

/// The scales `panels` share up, and across with `every` panel.
fn scales(input: &PanelsInput, panels: &[&PanelInput], every: &[&PanelInput]) -> Scales {
    let groups = || panels.iter().flat_map(|panel| panel.groups.iter());
    match input.kind {
        "histogram" => {
            let top = max_of(0.0, groups().flat_map(|group| group.counts.iter().copied()));
            Scales { x: span(panels.iter().flat_map(|panel| panel.edges.iter().copied())), y: (0.0, if top > 0.0 { top } else { 1.0 }) }
        }
        "dotplot" => {
            let half = panels.first().map_or(0.0, |panel| panel.width / 2.0);
            let (lo, hi) = span(groups().flat_map(|group| group.centers.iter().copied()));
            Scales { x: (lo - half, hi + half), y: (lo - half, hi + half) }
        }
        "scatter" => {
            // Every panel of a shared picture spans the same X; its Y only with those of its column.
            let across = every.iter().flat_map(|panel| panel.groups.iter()).flat_map(|group| group.points.iter().filter_map(|p| p[0]));
            let ends = groups()
                .filter_map(|group| group.line.filter(|_| input.fit))
                .flat_map(|line| [line.intercept + line.slope * line.from, line.intercept + line.slope * line.to]);
            Scales { x: span(across), y: span(groups().flat_map(|group| group.points.iter().filter_map(|p| p[1])).chain(ends)) }
        }
        "series" => Scales {
            x: (1.0, js::max(2.0, input.length)),
            y: span(groups().flat_map(|group| group.points.iter().filter_map(|point| point[1]))),
        },
        "bar" | "means" | "map" => Scales { x: (0.0, 0.0), y: span(groups().filter_map(|group| group.value)) },
        _ => {
            let mean = |group: &PanelGroup| group.mean.filter(|_| input.means || input.connect || input.kind == "interval");
            let ends = groups().flat_map(|group| [group.low, group.high, group.q1, group.q3, mean(group)].into_iter().flatten());
            Scales { x: (0.0, 0.0), y: span(ends.chain(groups().flat_map(|group| group.values.iter().copied()))) }
        }
    }
}

/// Labels along the bottom of a band axis: level when they all fit their bands, else written upward
/// and thinned to stay apart; and the room they take under the frame's own line of labels.
struct BandLabels {
    level: bool,
    room: f64,
}

impl BandLabels {
    fn new(labels: &[String], band: f64) -> BandLabels {
        let widest = max_of(0.0, labels.iter().map(|label| text_width(label, SMALL)));
        let level = widest <= band - 6.0;
        BandLabels { level, room: if level { 0.0 } else { widest.min(110.0) - 4.0 } }
    }

    fn shapes(&self, labels: &[String], f: &Frame) -> Vec<Shape> {
        if self.level {
            return Vec::new();
        }
        let step = (SMALL * 1.2 / f.x_band).ceil().max(1.0) as usize;
        labels
            .iter()
            .enumerate()
            .step_by(step)
            .map(|(i, label)| {
                Shape::text(f.x(i as f64) + SMALL * 0.35, f.bottom + 8.0, clip(label, 110.0, SMALL), ColorRole::Muted)
                    .anchor(Anchor::End)
                    .rotate(-90.0)
                    .size(SMALL)
                    .part("x-tick")
            })
            .collect()
    }
}

/// The drawing, and how many values one dot of a dotplot stands for.
pub fn panels_drawing(input: &PanelsInput) -> Option<(Drawing, f64)> {
    if input.panels.is_empty() {
        return None;
    }
    let several = input.panels.len() > 1;
    let across = columns_of(&input.panels);
    let ys = input.panels.iter().map(|panel| panel.y).max().unwrap_or(0) + 1;
    // Several Y columns with several panels each: one or more rows of the grid for each column.
    let levels = input.panels.len().div_ceil(ys);
    let place = |i: usize| -> (usize, usize) {
        if ys > 1 && levels > 1 {
            let (y, level) = (i / levels, i % levels);
            (y * levels.div_ceil(across) + level / across, level % across)
        } else {
            (i / across, i % across)
        }
    };
    let width = match across {
        1 | 2 => 640.0,
        3 => 760.0,
        _ => 880.0,
    };
    let cell = (width - GAP * (across - 1) as f64) / across as f64;
    let base = match across {
        1 => 380.0,
        2 => 260.0,
        _ => 220.0,
    };
    let all: Vec<&PanelInput> = input.panels.iter().collect();
    let together: Vec<Scales> =
        (0..ys).map(|y| scales(input, &all.iter().copied().filter(|other| other.y == y).collect::<Vec<_>>(), &all)).collect();
    let scale = |i: usize| if input.shared { together[all[i].y] } else { scales(input, &all[i..=i], &all[i..=i]) };

    // The bands across: X's labels, or the colors' when there is no X.
    let named_colors = input.labels.is_empty() && !input.colors.is_empty();
    let bands: Vec<String> = if named_colors {
        input.colors.to_vec()
    } else if input.labels.is_empty() {
        vec![String::new()]
    } else {
        input.labels.to_vec()
    };
    let map = input.kind == "map";
    let banded = !matches!(input.kind, "histogram" | "scatter" | "series") && !(input.kind == "dotplot" && input.labels.is_empty());
    let subtitle_room = if several { FONT * 1.6 } else { 0.0 };

    // Two layouts: the first finds the room the widest vertical labels need, the second gives it to
    // every panel, so their plots line up.
    let layout = |i: usize, left: Option<f64>| -> (Frame, f64) {
        let panel = &input.panels[i];
        let s = scale(i);
        let labels =
            if banded { BandLabels::new(&bands, (cell - 60.0) / bands.len() as f64) } else { BandLabels { level: true, room: 0.0 } };
        let swatches = if map { MAP_KEY } else { 0.0 };
        let height = if map {
            60.0 + swatches + labels.room + (input.colors.len() as f64 * if several { 20.0 } else { 28.0 }).clamp(60.0, 520.0)
        } else {
            base + labels.room
        };
        let x = if banded {
            AxisSpec::Band { labels: if labels.level { bands.clone() } else { vec![String::new(); bands.len()] } }
        } else if input.kind == "series" {
            match &input.ticks {
                Some(ticks) => AxisSpec::Custom { lo: s.x.0 - 0.5, hi: s.x.1 + 0.5, ticks: apart(ticks, cell - 60.0, input.length) },
                None => AxisSpec::Linear { lo: s.x.0, hi: s.x.1, pad: Some(0.02), zero: false, integer: true },
            }
        } else {
            AxisSpec::linear(s.x.0, s.x.1, if input.kind == "histogram" { 0.02 } else { 0.05 })
        };
        let y = match input.kind {
            "map" => AxisSpec::Band { labels: input.colors.iter().rev().map(|name| clip(name, cell * 0.3, SMALL)).collect() },
            "histogram" => AxisSpec::Linear { lo: 0.0, hi: s.y.1, pad: Some(0.06), zero: true, integer: true },
            "bar" => AxisSpec::Linear { lo: s.y.0, hi: s.y.1, pad: Some(0.06), zero: true, integer: false },
            "dotplot" if !banded => AxisSpec::Custom { lo: 0.0, hi: 1.0, ticks: Vec::new() },
            _ => AxisSpec::linear(s.y.0, s.y.1, 0.06),
        };
        let mut options = FrameOptions::new(cell, height, FONT, x, y, input.decimal);
        let first = place(i).1 == 0 || !input.shared || (ys > 1 && levels == 1);
        options.y_title =
            (first && !(input.kind == "dotplot" && !banded)).then(|| if map { input.color_title.clone() } else { panel.y_title.clone() });
        // A dotplot lying down has its Y column across.
        options.x_title = match input.kind {
            "histogram" => Some(panel.y_title.clone()),
            "dotplot" if !banded => Some(panel.y_title.clone()),
            // A map writes its own, above its key.
            "map" => None,
            _ if !input.x_title.is_empty() => Some(input.x_title.clone()),
            _ => None,
        };
        if input.kind == "histogram" {
            options.y_title = (place(i).1 == 0).then(|| input.count_title.clone());
        }
        options.grid = !map && !(input.kind == "dotplot" && !banded);
        options.left_room = left;
        options.top_room = Some(subtitle_room);
        options.bottom_room = Some(labels.room + swatches);
        let mut f = frame(&options);
        if banded {
            f.shapes.extend(labels.shapes(&bands, &f));
        }
        (f, height)
    };
    let count = input.panels.len();
    let left = max_of(0.0, (0..count).map(|i| layout(i, None).0.left));
    let dotted = dots_per_mark(input, &layout(0, Some(left)).0, banded);

    let mut shapes: Vec<Shape> = Vec::new();
    let head = FONT * 2.4;
    shapes.push(
        Shape::text(width / 2.0, FONT * 1.4, clip(&input.title, width - 8.0, FONT * 1.1), ColorRole::Text)
            .anchor(Anchor::Middle)
            .bold(true)
            .size(FONT * 1.1)
            .part("title"),
    );
    let mut bottom = head;
    let mut tall = 0.0;
    for (i, panel) in input.panels.iter().enumerate() {
        let (f, height) = layout(i, Some(left));
        tall = js::max(tall, height);
        let (row, column) = place(i);
        let (dx, dy) = (column as f64 * (cell + GAP), head + row as f64 * (tall + GAP) - FONT * 0.5);
        let mut own = f.shapes.clone();
        if let Some(title) = &panel.title {
            own.push(
                Shape::text((f.left + f.right) / 2.0, f.top - 6.0, clip(title, f.right - f.left, FONT), ColorRole::Text)
                    .anchor(Anchor::Middle)
                    .bold(true)
                    .part("panel-title"),
            );
        }
        own.extend(marks(input, i, &f, &bands, banded, dotted));
        shapes.extend(own.iter().map(|shape| moved(shape, dx, dy)));
        bottom = js::max(bottom, dy + height);
    }
    // The legend of the colors, unless the axis already names them.
    if !map && !input.colors.is_empty() && !(named_colors && (banded || input.kind == "dotplot")) {
        let entries: Vec<LegendEntry> = input
            .colors
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let (color, symbol) = style(i);
                let symbol = if matches!(input.kind, "scatter" | "series" | "means") { symbol } else { MarkerSymbol::Square };
                LegendEntry { name: clip(name, 180.0, FONT), color, symbol }
            })
            .collect();
        let mut start = left;
        if !input.color_title.is_empty() {
            let title = clip(&input.color_title, 160.0, FONT);
            shapes.push(
                Shape::text(left, bottom + 8.0 + FONT * 0.35 + 2.0, title.clone(), ColorRole::Text)
                    .anchor(Anchor::Start)
                    .bold(true)
                    .part("legend-title"),
            );
            start += text_width(&title, FONT) * 1.08 + 12.0;
        }
        let (legend, height) = legend_shapes(&entries, start, width - 8.0, bottom + 2.0, FONT);
        shapes.extend(legend);
        bottom += height + 6.0;
    }
    Some((Drawing { width, height: js::round(bottom + 4.0), label: input.label.clone(), font_size: FONT, shapes }, dotted))
}

/// The ticks of a series' axis that stand clear of one another.
fn apart(ticks: &[Tick], room: f64, length: f64) -> Vec<Tick> {
    let widest = max_of(0.0, ticks.iter().map(|tick| text_width(&tick.label, SMALL))) + 10.0;
    let most = (room / widest).floor().max(1.0) as usize;
    let step = ticks.len().div_ceil(most).max(1);
    ticks.iter().filter(|tick| tick.at <= length).step_by(step).cloned().collect()
}

/// The size of a dotplot's dots: as wide as an interval, between 3 and 9 units.
fn dot_size(f: &Frame, width: f64, banded: bool) -> f64 {
    let step = if banded { (f.y(width) - f.y(0.0)).abs() } else { (f.x(width) - f.x(0.0)).abs() };
    js::max(3.0, js::min(9.0, step * 0.92))
}

/// How many values one dot stands for, so the tallest stack fits its room.
fn dots_per_mark(input: &PanelsInput, f: &Frame, banded: bool) -> f64 {
    if input.kind != "dotplot" {
        return 1.0;
    }
    let groups = || input.panels.iter().flat_map(|panel| panel.groups.iter());
    let tallest = max_of(1.0, groups().flat_map(|group| group.counts.iter().copied()));
    let d = dot_size(f, input.panels[0].width, banded);
    let room = if banded {
        f.x_band * 0.9 / if input.labels.is_empty() { 1.0 } else { input.colors.len().max(1) as f64 }
    } else {
        (f.bottom - f.top) / input.colors.len().max(1) as f64 - 6.0
    };
    (tallest / js::max(1.0, (room / d).floor())).ceil()
}

/// The marks of one panel.
fn marks(input: &PanelsInput, at: usize, f: &Frame, bands: &[String], banded: bool, per_dot: f64) -> Vec<Shape> {
    let panel = &input.panels[at];
    let colored = !input.colors.is_empty();
    let paint = |group: &PanelGroup| group.color.filter(|_| colored).map(style);
    let color = |group: &PanelGroup, plain: ColorRole| paint(group).map_or(plain, |(color, _)| color);
    let tip = |group: &PanelGroup, mark: Mark| (input.tip)(at, group, mark);
    // Where a group stands across: its band, and its place in it beside the other colors.
    let named_colors = input.labels.is_empty() && colored;
    let beside = if named_colors || !colored { 1.0 } else { input.colors.len() as f64 };
    let slot = f.x_band * 0.84 / beside;
    let center = |group: &PanelGroup| {
        let band = if named_colors { group.color } else { group.x }.unwrap_or(0) as f64;
        let place = if beside > 1.0 { group.color.unwrap_or(0) as f64 - (beside - 1.0) / 2.0 } else { 0.0 };
        f.x(band) + place * slot
    };
    let mut shapes = Vec::new();
    // Lines between the groups' means or values across X, one for each color, under the marks.
    let joined = |height: &dyn Fn(&PanelGroup) -> Option<f64>, x: &dyn Fn(&PanelGroup) -> f64| -> Vec<Shape> {
        let mut lines: Vec<(Option<usize>, Vec<Point>)> = Vec::new();
        for group in panel.groups {
            let Some(value) = height(group) else { continue };
            let point = [x(group), f.y(value)];
            let key = group.color.filter(|_| !named_colors);
            match lines.iter_mut().find(|(of, _)| *of == key) {
                Some((_, points)) => points.push(point),
                None => lines.push((key, vec![point])),
            }
        }
        lines
            .into_iter()
            .filter(|(_, points)| points.len() > 1)
            .map(|(key, points)| Shape::path(points, key.map_or(ColorRole::Box, |key| style(key).0), 1.5).part("connect"))
            .collect()
    };
    match input.kind {
        "histogram" => {
            for group in panel.groups {
                match paint(group) {
                    None => {
                        for (i, count) in group.counts.iter().enumerate().filter(|(_, count)| **count > 0.0) {
                            let (x1, x2) = (f.x(panel.edges[i]), f.x(panel.edges[i + 1]));
                            shapes.push(
                                Shape::rect(
                                    x1,
                                    f.y(*count),
                                    x2 - x1,
                                    f.y(0.0) - f.y(*count),
                                    Some(ColorRole::BoxFill),
                                    ColorRole::Box,
                                    1.0,
                                )
                                .part("bar")
                                .tip(tip(group, Mark::Bar(i))),
                            );
                        }
                    }
                    // Several colors: the outline of each one's bars, so none hides another.
                    Some((color, _)) => {
                        let Some(first) = panel.edges.first() else { continue };
                        let mut points = vec![[f.x(*first), f.y(0.0)]];
                        for (i, count) in group.counts.iter().enumerate() {
                            points.push([f.x(panel.edges[i]), f.y(*count)]);
                            points.push([f.x(panel.edges[i + 1]), f.y(*count)]);
                        }
                        points.push([f.x(panel.edges[panel.edges.len() - 1]), f.y(0.0)]);
                        shapes.push(Shape::path(points, color, 2.0).part("outline").tip(tip(group, Mark::Group)));
                    }
                }
            }
        }
        "dotplot" => {
            let d = dot_size(f, panel.width, banded);
            for group in panel.groups {
                let role = color(group, ColorRole::Point);
                let row = (f.bottom - f.top) / input.colors.len().max(1) as f64;
                let base = f.top + row * (group.color.unwrap_or(0) + 1) as f64;
                if !banded && colored {
                    let name = &bands[group.color.unwrap_or(0).min(bands.len() - 1)];
                    shapes.push(Shape::line(f.left, base, f.right, base, ColorRole::Grid, 1.0).part("row-line"));
                    shapes.push(
                        Shape::text(f.left + 4.0, base - row + SMALL * 1.2, clip(name, 160.0, SMALL), ColorRole::Muted)
                            .anchor(Anchor::Start)
                            .size(SMALL)
                            .part("row-label"),
                    );
                }
                for (i, (value, count)) in group.centers.iter().zip(&group.counts).enumerate() {
                    let dots = (count / per_dot).ceil() as usize;
                    let tip = tip(group, Mark::Bar(i));
                    for k in 0..dots {
                        // Standing up, a stack grows both ways from its group's middle.
                        let (cx, cy) = if banded {
                            (center(group) + (k as f64 - (dots - 1) as f64 / 2.0) * d, f.y(*value))
                        } else {
                            (f.x(*value), base - d / 2.0 - 1.0 - k as f64 * d)
                        };
                        shapes.push(Shape::circle(cx, cy, d / 2.0 - 0.3, Some(role), ColorRole::Paper, 0.3).part("dot").tip(tip.clone()));
                    }
                }
            }
            if banded && input.connect {
                shapes.splice(0..0, joined(&|group| group.mean, &center));
            }
            if input.means {
                for group in panel.groups {
                    let Some(mean) = group.mean.filter(|_| group.n > 1.0) else { continue };
                    let row = (f.bottom - f.top) / input.colors.len().max(1) as f64;
                    let (cx, cy) =
                        if banded { (center(group), f.y(mean)) } else { (f.x(mean), f.top + row * (group.color.unwrap_or(0) + 1) as f64) };
                    shapes.push(mean_mark(cx, cy, &tip(group, Mark::Mean)));
                }
            }
        }
        "boxplot" | "individual" | "interval" => {
            if input.connect {
                shapes.extend(joined(&|group| group.mean, &center));
            }
            for (series, group) in panel.groups.iter().enumerate() {
                let cx = center(group);
                let place = Place { series, width: f.right + SMALL, height: f.bottom + SMALL };
                // A single value is its own mean.
                let mean = group.mean.filter(|_| input.means && group.n > 1.0);
                match input.kind {
                    "boxplot" => {
                        let (Some(q1), Some(q3), Some(median), Some(low), Some(high)) =
                            (group.q1, group.q3, group.median, group.low, group.high)
                        else {
                            continue;
                        };
                        let look = paint(group).map_or(PLAIN, |(line, _)| Paint { line, fill: None });
                        let values = VerticalBox {
                            q1,
                            median,
                            q3,
                            low,
                            high,
                            mean,
                            outliers: group.values.clone(),
                            tip: tip(group, Mark::Group),
                            outlier_tip: &|value| tip(group, Mark::Value(value)),
                            mean_tip: tip(group, Mark::Mean),
                        };
                        shapes.extend(box_marks(f, cx, js::min(slot * 0.36, 34.0), &values, look, place));
                    }
                    "individual" => {
                        let r = if slot < 26.0 { 2.2 } else { 3.2 };
                        let points = PointGroup {
                            values: group.values.clone(),
                            mean,
                            tip: &|value| tip(group, Mark::Value(value)),
                            mean_tip: tip(group, Mark::Mean),
                        };
                        shapes.extend(point_marks(
                            f,
                            cx,
                            js::max(0.0, slot * 0.9 - 2.0 * r),
                            r,
                            &points,
                            color(group, ColorRole::Point),
                            place,
                        ));
                    }
                    _ => {
                        let Some(mean) = group.mean else { continue };
                        let ends = (mean, group.low, group.high);
                        shapes.extend(interval_marks(
                            f,
                            cx,
                            js::min(slot * 0.22, 14.0),
                            ends,
                            &tip(group, Mark::Group),
                            color(group, ColorRole::Box),
                        ));
                    }
                }
            }
        }
        "bar" => {
            for group in panel.groups {
                let Some(value) = group.value else { continue };
                let (from, to) = (f.y(0.0), f.y(value));
                let half = js::min(slot * 0.44, 40.0);
                let (fill, line) = match paint(group) {
                    Some((color, _)) => (color, ColorRole::Paper),
                    None => (ColorRole::BoxFill, ColorRole::Box),
                };
                shapes.push(
                    Shape::rect(
                        center(group) - half,
                        js::min(from, to),
                        2.0 * half,
                        js::max((from - to).abs(), 0.5),
                        Some(fill),
                        line,
                        1.0,
                    )
                    .part("bar")
                    .tip(tip(group, Mark::Group)),
                );
            }
        }
        "means" => {
            // The colors share each band's middle, so their lines compare point to point.
            let middle = |group: &PanelGroup| f.x(group.x.unwrap_or(0) as f64);
            if input.connect {
                shapes.extend(joined(&|group| group.value, &middle));
            }
            for group in panel.groups {
                let Some(value) = group.value else { continue };
                let (color, symbol) = paint(group).unwrap_or((ColorRole::Box, MarkerSymbol::Circle));
                shapes.push(marker(symbol, middle(group), f.y(value), 4.5, color, Some(tip(group, Mark::Group)), "point"));
            }
        }
        "map" => map_marks(input, at, f, &mut shapes),
        "scatter" => {
            let area = Box { left: f.left, right: f.right, top: f.top, bottom: f.bottom };
            for group in panel.groups {
                let at = |point: &Vec<Option<f64>>| Some([f.x(point[0]?), f.y(point[1]?)]);
                if input.connect {
                    let mut points: Vec<Point> = group.points.iter().filter_map(at).collect();
                    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
                    if points.len() > 1 {
                        shapes.push(Shape::path(points, color(group, ColorRole::Box), 1.5).part("connect"));
                    }
                }
                if let Some(line) = group.line.filter(|_| input.fit) {
                    let end = |x: f64| [f.x(x), f.y(line.intercept + line.slope * x)];
                    if let Some(([x1, y1], [x2, y2])) = clip_line(end(line.from), end(line.to), &area) {
                        shapes
                            .push(Shape::line(x1, y1, x2, y2, color(group, ColorRole::Curve), 2.0).part("fit").tip(tip(group, Mark::Line)));
                    }
                }
            }
            let size = |point: &Vec<Option<f64>>| point.get(2).copied().flatten();
            let largest = max_of(0.0, input.panels.iter().flat_map(|panel| panel.groups).flat_map(|group| &group.points).filter_map(size));
            let mut points: Vec<(&PanelGroup, usize)> =
                panel.groups.iter().flat_map(|group| (0..group.points.len()).map(move |i| (group, i))).collect();
            let sized = points.first().is_some_and(|(group, i)| group.points[*i].len() > 2);
            if sized {
                // Larger points first, so smaller ones stay on top.
                points.sort_by(|(a, i), (b, j)| size(&b.points[*j]).unwrap_or(0.0).total_cmp(&size(&a.points[*i]).unwrap_or(0.0)));
            }
            let small = if points.len() > 1500 { 2.2 } else { 3.4 };
            for (group, i) in points {
                let point = &group.points[i];
                let (Some(x), Some(y)) = (point[0], point[1]) else { continue };
                let said = tip(group, Mark::Point(i));
                if sized {
                    let share = if largest > 0.0 { js::max(0.0, size(point).unwrap_or(0.0)) / largest } else { 0.0 };
                    let r = js::max(1.5, LARGEST * share.sqrt());
                    let (line, fill) = paint(group).map_or((ColorRole::Box, Some(ColorRole::BoxFill)), |(color, _)| (color, None));
                    shapes.push(Shape::circle(f.x(x), f.y(y), r, fill, line, 1.5).part("point").tip(said));
                } else {
                    let (color, symbol) = paint(group).unwrap_or((ColorRole::Point, MarkerSymbol::Circle));
                    shapes.push(marker(symbol, f.x(x), f.y(y), small, color, Some(said), "point"));
                }
            }
        }
        _ => {
            for group in panel.groups {
                let mut run: Vec<Point> = Vec::new();
                let color = color(group, ColorRole::Box);
                let mut runs = Vec::new();
                for point in &group.points {
                    match (point[0], point[1]) {
                        (Some(x), Some(y)) => run.push([f.x(x), f.y(y)]),
                        _ => runs.push(std::mem::take(&mut run)),
                    }
                }
                runs.push(run);
                for run in runs.into_iter().filter(|run| run.len() > 1) {
                    shapes.push(Shape::path(run, color, 1.5).part("series").tip(tip(group, Mark::Group)));
                }
                if group.points.len() <= MARKED {
                    let symbol = paint(group).map_or(MarkerSymbol::Circle, |(_, symbol)| symbol);
                    for (i, point) in group.points.iter().enumerate() {
                        if let (Some(x), Some(y)) = (point[0], point[1]) {
                            shapes.push(marker(symbol, f.x(x), f.y(y), 2.6, color, Some(tip(group, Mark::Point(i))), "point"));
                        }
                    }
                }
            }
        }
    }
    shapes
}

/// A map's cells in their bands' colors, with their values where every one fits, and the bands' key
/// beneath: a strip of the colors with the breaks between them.
fn map_marks(input: &PanelsInput, at: usize, f: &Frame, shapes: &mut Vec<Shape>) {
    let panel = &input.panels[at];
    let rows = input.colors.len().max(1);
    let (w, h) = (f.x_band, (f.bottom - f.top) / rows as f64);
    let gap = if w.min(h) >= 6.0 { 1.0 } else { 0.0 };
    let bands = panel.breaks.len();
    let texts: Vec<String> = panel.groups.iter().map(|group| group.value.map_or(String::new(), |v| (input.text)(at, v))).collect();
    let written = max_of(0.0, texts.iter().map(|text| text_width(text, SMALL))) <= w - 4.0 && h >= 14.0;
    for (group, text) in panel.groups.iter().zip(texts) {
        let (Some(value), Some(column), Some(row)) = (group.value, group.x, group.color) else { continue };
        let (x, y) = (f.left + w * column as f64, f.top + h * row as f64);
        let color = color_of(band_of(value, panel.breaks), bands, false);
        shapes.push(Shape::rect(x, y, w, h, Some(color), ColorRole::Paper, gap).part("cell").tip((input.tip)(at, group, Mark::Group)));
        if written {
            shapes.push(
                Shape::text(x + w / 2.0, y + h / 2.0 + SMALL * 0.35, text, ink_on(color)).anchor(Anchor::Middle).size(SMALL).part("value"),
            );
        }
    }
    let step = js::min((f.right - f.left) / (bands + 1) as f64, 60.0);
    let top = f.bottom + 38.0 + BandLabels::new(input.labels, f.x_band).room;
    if !input.x_title.is_empty() {
        shapes.push(
            Shape::text((f.left + f.right) / 2.0, top - 7.0, clip(&input.x_title, f.right - f.left, FONT), ColorRole::Text)
                .anchor(Anchor::Middle)
                .part("x-title"),
        );
    }
    let mut clear = f64::NEG_INFINITY;
    for band in 0..=bands {
        let x = f.left + step * band as f64;
        shapes.push(Shape::rect(x, top, step, 9.0, Some(color_of(band, bands, false)), ColorRole::Axis, 0.5).part("key-swatch"));
        if band > 0 {
            let text = (input.text)(at, panel.breaks[band - 1]);
            let half = text_width(&text, SMALL * 0.9) / 2.0;
            if x - half > clear + 4.0 {
                clear = x + half;
                shapes.push(
                    Shape::text(x, top + 9.0 + SMALL, text, ColorRole::Muted).anchor(Anchor::Middle).size(SMALL * 0.9).part("key-label"),
                );
            }
        }
    }
    // Cells all alike have one color and no breaks: the key names their value.
    if let Some(value) = panel.groups.iter().find_map(|group| group.value).filter(|_| bands == 0) {
        let text = (input.text)(at, value);
        shapes.push(
            Shape::text(f.left + step / 2.0, top + 9.0 + SMALL, text, ColorRole::Muted)
                .anchor(Anchor::Middle)
                .size(SMALL * 0.9)
                .part("key-label"),
        );
    }
}
