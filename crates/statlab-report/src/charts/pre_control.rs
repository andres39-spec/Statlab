//! The Pre-Control chart (P5): each reading in production order over its zones, the green zone
//! between the pre-control lines (dashed, in the center line's green), yellow from a line to its
//! specification limit (solid, in the limits' red), red beyond; each reading filled by its zone,
//! the readings that brought a signal ringed, and a dashed line where qualification ended.

use super::axes::{AxisSpec, Decimal, FrameOptions, frame, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Point, Shape};

/// A reading's zone, as the engine names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneKind {
    Green,
    Yellow,
    Red,
}

impl ZoneKind {
    pub fn of(name: &str) -> Option<ZoneKind> {
        match name {
            "green" => Some(ZoneKind::Green),
            "yellowLow" | "yellowHigh" => Some(ZoneKind::Yellow),
            "redLow" | "redHigh" => Some(ZoneKind::Red),
            _ => None,
        }
    }
    fn color(self) -> ColorRole {
        match self {
            ZoneKind::Green => ColorRole::Center,
            ZoneKind::Yellow => ColorRole::Series5,
            ZoneKind::Red => ColorRole::Limit,
        }
    }
}

/// A reading's tooltip, from its place in the order.
pub type ZoneTip<'a> = &'a dyn Fn(usize) -> String;

pub struct PreControlInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    /// Each reading, None where one is missing.
    pub values: Vec<Option<f64>>,
    pub zones: Vec<Option<ZoneKind>>,
    /// The limits and lines, each with its label, where the zones have them.
    pub lsl: Option<(f64, String)>,
    pub usl: Option<(f64, String)>,
    pub lower_line: Option<(f64, String)>,
    pub upper_line: Option<(f64, String)>,
    /// The zones' names: green, yellow and red.
    pub zone_names: [String; 3],
    /// The readings after which production started (qualification ended).
    pub qualified: Vec<usize>,
    /// The readings that brought a signal (an adjustment or a stop).
    pub signals: Vec<usize>,
    pub decimal: Decimal,
    pub tip: ZoneTip<'a>,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 380.0;

pub fn pre_control_drawing(input: &PreControlInput) -> Drawing {
    let levels: Vec<f64> =
        [&input.lsl, &input.usl, &input.lower_line, &input.upper_line].iter().filter_map(|l| l.as_ref().map(|l| l.0)).collect();
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for v in input.values.iter().flatten().chain(&levels) {
        lo = lo.min(*v);
        hi = hi.max(*v);
    }
    if lo > hi {
        (lo, hi) = (0.0, 1.0);
    }
    if lo == hi {
        (lo, hi) = (lo - 1.0, hi + 1.0);
    }
    let count = input.values.len().max(1);
    let label_room = [&input.lsl, &input.usl, &input.lower_line, &input.upper_line]
        .iter()
        .filter_map(|l| l.as_ref().map(|l| text_width(&l.1, 11.0)))
        .fold(0.0, f64::max);
    let mut options = FrameOptions::new(
        WIDTH,
        HEIGHT,
        12.0,
        AxisSpec::Linear { lo: 1.0, hi: count as f64, pad: Some(0.03), zero: false, integer: true },
        AxisSpec::linear(lo, hi, 0.08),
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.right_room = Some(label_room + 10.0);
    options.grid = false;
    let f = frame(&options);
    let mut shapes = f.shapes.clone();

    // The zones' names, each at the left of its band.
    let band = |a: f64, b: f64, name: &str, kind: ZoneKind, shapes: &mut Vec<Shape>| {
        let (top, bottom) = (f.y(a.max(b)).max(f.top), f.y(a.min(b)).min(f.bottom));
        if bottom - top >= 14.0 {
            shapes.push(
                Shape::text(f.left + 6.0, (top + bottom) / 2.0 + 4.0, name.to_owned(), kind.color())
                    .anchor(Anchor::Start)
                    .size(11.0)
                    .part("zone"),
            );
        }
    };
    let [green, yellow, red] = &input.zone_names;
    let (y_lo, y_hi) = (lo - (hi - lo) * 0.08, hi + (hi - lo) * 0.08);
    let low_line = input.lower_line.as_ref().map(|l| l.0);
    let high_line = input.upper_line.as_ref().map(|l| l.0);
    band(low_line.unwrap_or(y_lo), high_line.unwrap_or(y_hi), green, ZoneKind::Green, &mut shapes);
    if let Some(line) = low_line {
        band(input.lsl.as_ref().map_or(y_lo, |l| l.0), line, yellow, ZoneKind::Yellow, &mut shapes);
    }
    if let Some(line) = high_line {
        band(line, input.usl.as_ref().map_or(y_hi, |l| l.0), yellow, ZoneKind::Yellow, &mut shapes);
    }
    if let Some((at, _)) = &input.lsl {
        band(y_lo, *at, red, ZoneKind::Red, &mut shapes);
    }
    if let Some((at, _)) = &input.usl {
        band(*at, y_hi, red, ZoneKind::Red, &mut shapes);
    }

    // The limits and lines, each labelled at its right end.
    let level = |line: &Option<(f64, String)>, color: ColorRole, dashed: bool, part: &str, shapes: &mut Vec<Shape>| {
        if let Some((at, label)) = line {
            let y = f.y(*at);
            shapes.push(Shape::line(f.left, y, f.right, y, color, 1.5).dash(dashed).part(part));
            shapes.push(Shape::text(f.right + 4.0, y + 4.0, label.clone(), color).anchor(Anchor::Start).size(11.0).part("line-label"));
        }
    };
    level(&input.usl, ColorRole::Limit, false, "limit", &mut shapes);
    level(&input.upper_line, ColorRole::Center, true, "pc-line", &mut shapes);
    level(&input.lower_line, ColorRole::Center, true, "pc-line", &mut shapes);
    level(&input.lsl, ColorRole::Limit, false, "limit", &mut shapes);

    // Where production started.
    for &i in &input.qualified {
        let x = f.x(i as f64 + 1.5);
        shapes.push(Shape::line(x, f.top, x, f.bottom, ColorRole::Muted, 1.0).dash(true).part("qualified"));
    }

    // The readings, joined in order and filled by their zone.
    let mut run: Vec<Point> = Vec::new();
    for (i, v) in input.values.iter().enumerate() {
        match v {
            Some(v) => run.push([f.x(i as f64 + 1.0), f.y(*v)]),
            None => {
                if run.len() > 1 {
                    shapes.push(Shape::path(std::mem::take(&mut run), ColorRole::Muted, 1.0).part("line"));
                }
                run.clear();
            }
        }
    }
    if run.len() > 1 {
        shapes.push(Shape::path(run, ColorRole::Muted, 1.0).part("line"));
    }
    let radius = if count > 200 { 2.0 } else { 3.5 };
    for (i, v) in input.values.iter().enumerate() {
        let (Some(v), Some(zone)) = (v, input.zones.get(i).copied().flatten()) else { continue };
        let (x, y) = (f.x(i as f64 + 1.0), f.y(*v));
        if input.signals.contains(&i) {
            shapes.push(Shape::circle(x, y, radius + 3.0, None, ColorRole::Text, 1.5).part("signal"));
        }
        shapes.push(Shape::circle(x, y, radius, Some(zone.color()), ColorRole::Paper, 1.0).part("point").tip((input.tip)(i)));
    }
    Drawing { width: WIDTH, height: HEIGHT, label: input.label.clone(), font_size: 12.0, shapes }
}
