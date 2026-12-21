//! The contour plot, 3D surface plot and 3D wireframe plot of a grid of Z over X and Y.
//!
//! - Contour: the plot seen from above, X across and Y up, each band between two contour levels
//!   filled with its step of a sequential ramp, the contour lines over them and, when the grid was
//!   interpolated, the rows it was spread from; a key names each band's range.
//! - Surface: the grid in a fixed oblique view (35° round from the front, 25° above), each cell a
//!   patch filled by the band of its mean height and drawn from the back to the front, so nearer
//!   patches cover farther ones; the same key.
//! - Wireframe: the same view with the grid's lines along X and along Y alone, so the back shows
//!   through.
//!
//! The 3D views sit in a box: the floor at the lowest Z tick with X along its front-right edge and
//! Y along its front-left edge, Z up its left corner, and grid lines on the floor and the two back
//! walls.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, format_tick, frame, nice_ticks, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Point, RAMP, Shape};

/// Which of the three plots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceKind {
    Contour,
    Surface,
    Wireframe,
}

/// A data point's tooltip, by its place among the points.
pub type PointTip<'a> = &'a dyn Fn(usize) -> String;

pub struct SurfaceChartInput<'a> {
    pub kind: SurfaceKind,
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub z_title: String,
    pub label: String,
    pub xs: &'a [f64],
    pub ys: &'a [f64],
    /// z[j][i] at (xs[i], ys[j]).
    pub z: &'a [Vec<f64>],
    pub levels: &'a [f64],
    /// The rows an interpolated grid was spread from.
    pub points: &'a [[f64; 3]],
    pub decimal: Decimal,
    pub tip: PointTip<'a>,
}

const WIDTH: f64 = 640.0;
const FONT: f64 = 12.0;
/// Room right of the plot for the key.
const KEY_ROOM: f64 = 132.0;

pub fn surface_drawing(input: &SurfaceChartInput) -> Drawing {
    match input.kind {
        SurfaceKind::Contour => contour(input),
        SurfaceKind::Surface | SurfaceKind::Wireframe => three_d(input),
    }
}

/// The band a value falls in: how many levels lie at or below it.
fn band_of(levels: &[f64], value: f64) -> usize {
    levels.iter().filter(|level| **level <= value).count()
}

/// The ramp's color for a band, the bands spread over the ramp when there are fewer than its steps.
pub fn band_color(band: usize, bands: usize) -> ColorRole {
    if bands <= 1 {
        return RAMP[RAMP.len() / 2];
    }
    let last = RAMP.len() - 1;
    let at = if bands >= RAMP.len() { band.min(last) } else { (band * last + (bands - 1) / 2) / (bands - 1) };
    RAMP[at.min(last)]
}

/// The decimals that write every level exactly, up to 10; otherwise about four digits of the range.
fn level_decimals(levels: &[f64], range: f64) -> usize {
    for decimals in 0..=10 {
        if levels.iter().all(|v| (js_round_to(*v, decimals) - v).abs() <= 1e-9 * range.abs().max(f64::MIN_POSITIVE)) {
            return decimals;
        }
    }
    let magnitude = if range > 0.0 { range.log10().floor() as i32 } else { 0 };
    (3 - magnitude).clamp(0, 12) as usize
}

fn js_round_to(value: f64, decimals: usize) -> f64 {
    statlab_data::js::number(&statlab_data::js::to_fixed(value, decimals))
}

/// Each band's name in the key: below the first level, between two, above the last.
pub fn band_names(levels: &[f64], range: f64, decimal: Decimal) -> Vec<String> {
    let decimals = level_decimals(levels, range);
    let f = |v: f64| format_tick(v, decimals, decimal);
    if levels.is_empty() {
        return vec!["—".to_owned()];
    }
    let mut names = vec![format!("< {}", f(levels[0]))];
    for pair in levels.windows(2) {
        names.push(format!("{} – {}", f(pair[0]), f(pair[1])));
    }
    names.push(format!("≥ {}", f(levels[levels.len() - 1])));
    names
}

/// The key: a swatch and a name for each band, highest on top, under the Z title.
fn key(shapes: &mut Vec<Shape>, input: &SurfaceChartInput, left: f64, top: f64, range: f64) {
    let names = band_names(input.levels, range, input.decimal);
    let bands = names.len();
    let small = FONT * 0.92;
    shapes.push(
        Shape::text(left, top + small, clip(&input.z_title, KEY_ROOM - 8.0, small), ColorRole::Text)
            .anchor(Anchor::Start)
            .size(small)
            .part("key-title"),
    );
    for (row, band) in (0..bands).rev().enumerate() {
        let y = top + small * 1.6 + row as f64 * 20.0;
        shapes.push(
            Shape::rect(left, y, 14.0, 14.0, Some(band_color(band, bands)), ColorRole::Axis, 0.5)
                .part("key-swatch")
                .tip(names[band].clone()),
        );
        shapes.push(
            Shape::text(left + 20.0, y + 11.0, names[band].clone(), ColorRole::Muted).anchor(Anchor::Start).size(small).part("key-label"),
        );
    }
}

/// The part of a polygon whose interpolated value lies within [lo, hi]: Sutherland and Hodgman's
/// clipping against each bound in turn, the value linear along each edge.
fn clip_band(polygon: &[(Point, f64)], lo: f64, hi: f64) -> Vec<(Point, f64)> {
    let cut = |points: Vec<(Point, f64)>, inside: &dyn Fn(f64) -> bool, bound: f64| -> Vec<(Point, f64)> {
        let mut out = Vec::new();
        for k in 0..points.len() {
            let (a, b) = (points[k], points[(k + 1) % points.len()]);
            let (ia, ib) = (inside(a.1), inside(b.1));
            if ia {
                out.push(a);
            }
            if ia != ib {
                let t = (bound - a.1) / (b.1 - a.1);
                out.push(([a.0[0] + t * (b.0[0] - a.0[0]), a.0[1] + t * (b.0[1] - a.0[1])], bound));
            }
        }
        out
    };
    let mut points = polygon.to_vec();
    if lo.is_finite() {
        points = cut(points, &|v| v >= lo, lo);
    }
    if hi.is_finite() && points.len() >= 3 {
        points = cut(points, &|v| v <= hi, hi);
    }
    points
}

/// Fill a cell (four corners, each a point and its value) band by band.
fn fill_cell(shapes: &mut Vec<Shape>, corners: [(Point, f64); 4], levels: &[f64]) {
    let bands = levels.len() + 1;
    let first = band_of(levels, corners[0].1);
    if corners.iter().all(|c| band_of(levels, c.1) == first) {
        let color = band_color(first, bands);
        shapes.push(Shape::polygon(corners.iter().map(|c| c.0).collect(), color, color, 0.6).part("band"));
        return;
    }
    for triangle in [[corners[0], corners[1], corners[2]], [corners[0], corners[2], corners[3]]] {
        let low = triangle.iter().map(|c| band_of(levels, c.1)).min().unwrap_or(0);
        let high = triangle.iter().map(|c| band_of(levels, c.1)).max().unwrap_or(0);
        for band in low..=high {
            let lo = if band == 0 { f64::NEG_INFINITY } else { levels[band - 1] };
            let hi = if band == levels.len() { f64::INFINITY } else { levels[band] };
            let piece = clip_band(&triangle, lo, hi);
            if piece.len() >= 3 {
                let color = band_color(band, bands);
                shapes.push(Shape::polygon(piece.iter().map(|c| c.0).collect(), color, color, 0.6).part("band"));
            }
        }
    }
}

/// Where each level crosses a cell's two triangles, as segments.
fn contour_segments(corners: [(Point, f64); 4], level: f64) -> Vec<(Point, Point)> {
    let mut segments = Vec::new();
    for triangle in [[corners[0], corners[1], corners[2]], [corners[0], corners[2], corners[3]]] {
        let mut crossing = Vec::new();
        for k in 0..3 {
            let (a, b) = (triangle[k], triangle[(k + 1) % 3]);
            if (a.1 >= level) != (b.1 >= level) {
                let t = (level - a.1) / (b.1 - a.1);
                crossing.push([a.0[0] + t * (b.0[0] - a.0[0]), a.0[1] + t * (b.0[1] - a.0[1])]);
            }
        }
        if crossing.len() == 2 {
            segments.push((crossing[0], crossing[1]));
        }
    }
    segments
}

fn span(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)))
}

fn contour(input: &SurfaceChartInput) -> Drawing {
    let height = 460.0;
    let (x_lo, x_hi) = span(input.xs.iter().copied());
    let (y_lo, y_hi) = span(input.ys.iter().copied());
    let (z_lo, z_hi) = span(input.z.iter().flatten().copied());
    let mut options =
        FrameOptions::new(WIDTH, height, FONT, AxisSpec::linear(x_lo, x_hi, 0.0), AxisSpec::linear(y_lo, y_hi, 0.0), input.decimal);
    options.title = Some(input.title.clone());
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.grid = false;
    options.right_room = Some(KEY_ROOM);
    let f = frame(&options);
    let mut shapes = Vec::new();
    let node = |i: usize, j: usize| ([f.x(input.xs[i]), f.y(input.ys[j])], input.z[j][i]);
    for j in 0..input.ys.len().saturating_sub(1) {
        for i in 0..input.xs.len().saturating_sub(1) {
            fill_cell(&mut shapes, [node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)], input.levels);
        }
    }
    for &level in input.levels {
        for j in 0..input.ys.len().saturating_sub(1) {
            for i in 0..input.xs.len().saturating_sub(1) {
                for (a, b) in contour_segments([node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)], level) {
                    shapes.push(Shape::line(a[0], a[1], b[0], b[1], ColorRole::Paper, 1.2).part("contour"));
                }
            }
        }
    }
    // The frame's axes over the bands.
    shapes.extend(f.shapes.iter().cloned());
    for (k, p) in input.points.iter().enumerate() {
        shapes
            .push(Shape::circle(f.x(p[0]), f.y(p[1]), 3.0, Some(ColorRole::Paper), ColorRole::Text, 1.2).part("point").tip((input.tip)(k)));
    }
    key(&mut shapes, input, f.right + 16.0, f.top, z_hi - z_lo);
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}

/// The fixed view: 35° round from the front and 25° above.
struct View {
    cos_t: f64,
    sin_t: f64,
    cos_p: f64,
    sin_p: f64,
}

impl View {
    const fn new() -> View {
        // cos and sin of 35° and 25°.
        View {
            cos_t: 0.819_152_044_288_991_8,
            sin_t: 0.573_576_436_351_046,
            cos_p: 0.906_307_787_036_649_9,
            sin_p: 0.422_618_261_740_699_4,
        }
    }
    /// From the box's coordinates, each in [−1, 1] (Z in [−h, h]), to the screen across, up, and
    /// the distance from the viewer.
    fn project(&self, x: f64, y: f64, z: f64) -> (f64, f64, f64) {
        let across = x * self.cos_t - y * self.sin_t;
        let back = x * self.sin_t + y * self.cos_t;
        (across, z * self.cos_p + back * self.sin_p, back * self.cos_p - z * self.sin_p)
    }
}

/// The box's height relative to its half-width.
const BOX_HEIGHT: f64 = 0.8;

fn three_d(input: &SurfaceChartInput) -> Drawing {
    let height = 480.0;
    let surface = input.kind == SurfaceKind::Surface;
    let small = FONT * 0.92;
    let view = View::new();
    let (x_lo, x_hi) = span(input.xs.iter().copied());
    let (y_lo, y_hi) = span(input.ys.iter().copied());
    let (z_min, z_max) = span(input.z.iter().flatten().copied());
    let z_ticks = nice_ticks(z_min, z_max, 5.0, false);
    let (z_lo, z_hi) = (z_ticks.ticks.first().copied().unwrap_or(z_min), z_ticks.ticks.last().copied().unwrap_or(z_max));
    let unit = |v: f64, lo: f64, hi: f64| if hi > lo { 2.0 * (v - lo) / (hi - lo) - 1.0 } else { 0.0 };
    let box_z = |z: f64| BOX_HEIGHT * unit(z, z_lo, z_hi);

    // Fit the box into the room left by the title, the tick labels and the key.
    let top_room = FONT * 2.6;
    let (left_room, right_room, bottom_room) = (70.0, if surface { KEY_ROOM + 10.0 } else { 30.0 }, 56.0);
    let corners: Vec<(f64, f64, f64)> = [-1.0, 1.0]
        .iter()
        .flat_map(|&x| [-1.0, 1.0].iter().flat_map(move |&y| [-BOX_HEIGHT, BOX_HEIGHT].map(move |z| (x, y, z))))
        .map(|(x, y, z)| view.project(x, y, z))
        .collect();
    let (a_lo, a_hi) = span(corners.iter().map(|c| c.0));
    let (u_lo, u_hi) = span(corners.iter().map(|c| c.1));
    let (room_w, room_h) = (WIDTH - left_room - right_room, height - top_room - bottom_room);
    let scale = (room_w / (a_hi - a_lo)).min(room_h / (u_hi - u_lo));
    let x0 = left_room + (room_w - scale * (a_hi - a_lo)) / 2.0 - scale * a_lo;
    let y0 = top_room + (room_h - scale * (u_hi - u_lo)) / 2.0 + scale * u_hi;
    let screen = |x: f64, y: f64, z: f64| -> (Point, f64) {
        let (across, up, depth) = view.project(x, y, z);
        ([x0 + scale * across, y0 - scale * up], depth)
    };
    let at = |x: f64, y: f64, z: f64| screen(x, y, z).0;
    let floor = -BOX_HEIGHT;

    let mut shapes = vec![
        Shape::text(WIDTH / 2.0, FONT * 1.3, clip(&input.title, WIDTH - 8.0, FONT), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true),
    ];
    let line = |shapes: &mut Vec<Shape>, a: Point, b: Point, color: ColorRole, part: &str| {
        shapes.push(Shape::line(a[0], a[1], b[0], b[1], color, 1.0).part(part));
    };
    // The grid on the floor and the back walls (y = 1 and x = 1).
    let x_ticks = nice_ticks(x_lo, x_hi, 5.0, false);
    let y_ticks = nice_ticks(y_lo, y_hi, 5.0, false);
    let inside = |v: f64, lo: f64, hi: f64| v >= lo - 1e-9 * (hi - lo) && v <= hi + 1e-9 * (hi - lo);
    for &t in x_ticks.ticks.iter().filter(|t| inside(**t, x_lo, x_hi)) {
        let u = unit(t, x_lo, x_hi);
        line(&mut shapes, at(u, -1.0, floor), at(u, 1.0, floor), ColorRole::Grid, "grid");
        line(&mut shapes, at(u, 1.0, floor), at(u, 1.0, BOX_HEIGHT), ColorRole::Grid, "grid");
    }
    for &t in y_ticks.ticks.iter().filter(|t| inside(**t, y_lo, y_hi)) {
        let v = unit(t, y_lo, y_hi);
        line(&mut shapes, at(-1.0, v, floor), at(1.0, v, floor), ColorRole::Grid, "grid");
        line(&mut shapes, at(1.0, v, floor), at(1.0, v, BOX_HEIGHT), ColorRole::Grid, "grid");
    }
    for &t in &z_ticks.ticks {
        let h = box_z(t);
        shapes.push(Shape::path(vec![at(-1.0, 1.0, h), at(1.0, 1.0, h), at(1.0, -1.0, h)], ColorRole::Grid, 1.0).part("grid"));
    }
    // The box's back edges, then the axes along its front edges and its left corner.
    shapes.push(Shape::path(vec![at(-1.0, 1.0, floor), at(1.0, 1.0, floor), at(1.0, -1.0, floor)], ColorRole::Axis, 1.0).part("axis"));
    line(&mut shapes, at(1.0, 1.0, floor), at(1.0, 1.0, BOX_HEIGHT), ColorRole::Axis, "axis");
    line(&mut shapes, at(-1.0, -1.0, floor), at(1.0, -1.0, floor), ColorRole::Axis, "axis");
    line(&mut shapes, at(-1.0, -1.0, floor), at(-1.0, 1.0, floor), ColorRole::Axis, "axis");
    line(&mut shapes, at(-1.0, 1.0, floor), at(-1.0, 1.0, BOX_HEIGHT), ColorRole::Axis, "axis");
    for &t in x_ticks.ticks.iter().filter(|t| inside(**t, x_lo, x_hi)) {
        let u = unit(t, x_lo, x_hi);
        line(&mut shapes, at(u, -1.0, floor), at(u, -1.08, floor), ColorRole::Axis, "tick");
        let p = at(u, -1.16, floor);
        shapes.push(
            Shape::text(p[0], p[1] + small * 0.8, format_tick(t, x_ticks.decimals, input.decimal), ColorRole::Muted)
                .anchor(Anchor::Start)
                .size(small)
                .part("x-tick"),
        );
    }
    for &t in y_ticks.ticks.iter().filter(|t| inside(**t, y_lo, y_hi)) {
        let v = unit(t, y_lo, y_hi);
        line(&mut shapes, at(-1.0, v, floor), at(-1.08, v, floor), ColorRole::Axis, "tick");
        let p = at(-1.16, v, floor);
        shapes.push(
            Shape::text(p[0], p[1] + small * 0.8, format_tick(t, y_ticks.decimals, input.decimal), ColorRole::Muted)
                .anchor(Anchor::End)
                .size(small)
                .part("y-tick"),
        );
    }
    let corner = at(-1.0, 1.0, 0.0)[0];
    let mut widest: f64 = 0.0;
    for &t in &z_ticks.ticks {
        let p = at(-1.0, 1.0, box_z(t));
        let label = format_tick(t, z_ticks.decimals, input.decimal);
        widest = widest.max(text_width(&label, small));
        shapes.push(Shape::line(p[0] - 4.0, p[1], p[0], p[1], ColorRole::Axis, 1.0).part("tick"));
        shapes.push(Shape::text(p[0] - 7.0, p[1] + small * 0.35, label, ColorRole::Muted).anchor(Anchor::End).size(small).part("z-tick"));
    }
    // The axes' titles: X past its edge's middle, Y past its own, Z up beside its ticks.
    let p = at(0.0, -1.42, floor);
    shapes.push(Shape::text(p[0], p[1] + small, clip(&input.x_title, 200.0, FONT), ColorRole::Text).anchor(Anchor::Start).part("x-title"));
    let p = at(-1.42, 0.0, floor);
    shapes.push(Shape::text(p[0], p[1] + small, clip(&input.y_title, 200.0, FONT), ColorRole::Text).anchor(Anchor::End).part("y-title"));
    let (top, bottom) = (at(-1.0, 1.0, BOX_HEIGHT)[1], at(-1.0, 1.0, floor)[1]);
    shapes.push(
        Shape::text((corner - 14.0 - widest).max(FONT), (top + bottom) / 2.0, clip(&input.z_title, bottom - top, FONT), ColorRole::Text)
            .anchor(Anchor::Middle)
            .rotate(-90.0)
            .part("z-title"),
    );

    let (nx, ny) = (input.xs.len(), input.ys.len());
    let node = |i: usize, j: usize| screen(unit(input.xs[i], x_lo, x_hi), unit(input.ys[j], y_lo, y_hi), box_z(input.z[j][i]));
    if surface {
        let bands = input.levels.len() + 1;
        let mut patches: Vec<(f64, Vec<Point>, ColorRole)> = Vec::new();
        for j in 0..ny.saturating_sub(1) {
            for i in 0..nx.saturating_sub(1) {
                let corners = [node(i, j), node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)];
                let depth = corners.iter().map(|c| c.1).sum::<f64>() / 4.0;
                let mean = (input.z[j][i] + input.z[j][i + 1] + input.z[j + 1][i + 1] + input.z[j + 1][i]) / 4.0;
                patches.push((depth, corners.iter().map(|c| c.0).collect(), band_color(band_of(input.levels, mean), bands)));
            }
        }
        // Farthest first, so nearer patches cover them.
        patches.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, points, color) in patches {
            shapes.push(Shape::polygon(points, color, ColorRole::Paper, 0.5).part("patch"));
        }
        key(&mut shapes, input, WIDTH - KEY_ROOM, top_room, z_max - z_min);
    } else {
        for j in 0..ny {
            shapes.push(Shape::path((0..nx).map(|i| node(i, j).0).collect(), ColorRole::Point, 1.0).part("mesh"));
        }
        for i in 0..nx {
            shapes.push(Shape::path((0..ny).map(|j| node(i, j).0).collect(), ColorRole::Point, 1.0).part("mesh"));
        }
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}
