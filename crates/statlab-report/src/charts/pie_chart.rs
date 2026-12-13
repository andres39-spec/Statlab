//! Pie charts (`src/charts/pieChart.ts`): slices from 12 o'clock clockwise, each with an angle
//! proportional to its share, a thin gap of the surface between them, and its name and share
//! written beside it with a short leader line (labels on one side are spread apart so they never
//! overlap).

use super::axes::{clip, max_of, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Point, Shape};
use statlab_data::js;
use std::cmp::Ordering;
use std::f64::consts::PI;

#[derive(Clone, Debug)]
pub struct PieSliceInput {
    pub name: String,
    pub value: f64,
    pub color: ColorRole,
    /// The number written after the name, such as "43.5%".
    pub text: String,
    pub tip: String,
}

pub struct PieChartInput {
    pub title: String,
    pub subtitle: Option<String>,
    /// What the chart shows, for screen readers.
    pub label: String,
    pub slices: Vec<PieSliceInput>,
}

const WIDTH: f64 = 640.0;
const FONT: f64 = 12.0;
const RADIUS: f64 = 118.0;
/// Points on the arc at least this often, in radians.
const STEP: f64 = PI / 90.0;
const LINE: f64 = FONT * 1.25;

struct Placed<'a> {
    slice: &'a PieSliceInput,
    /// The middle of the slice, in radians clockwise from 12 o'clock.
    middle: f64,
    right: bool,
    y: f64,
}

/// Labels on one side (`side`, indices into `placed`), top to bottom, moved apart to at least a
/// line's height (and kept inside `top`..`bottom`).
fn spread(placed: &mut [Placed], side: &mut [usize], top: f64, bottom: f64) {
    side.sort_by(|a, b| {
        let d = placed[*a].y - placed[*b].y;
        if d < 0.0 {
            Ordering::Less
        } else if d > 0.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
    for i in 1..side.len() {
        placed[side[i]].y = js::max(placed[side[i]].y, placed[side[i - 1]].y + LINE);
    }
    let over = side.last().map_or(0.0, |last| placed[*last].y) - bottom;
    if over > 0.0 {
        placed[side[side.len() - 1]].y -= over;
        for i in (0..side.len().saturating_sub(1)).rev() {
            placed[side[i]].y = js::min(placed[side[i]].y, placed[side[i + 1]].y - LINE);
        }
    }
    let mut i = 0;
    while i < side.len() && placed[side[i]].y < top {
        placed[side[i]].y = js::max(placed[side[i]].y, top + i as f64 * LINE);
        i += 1;
    }
}

pub fn pie_chart_drawing(input: &PieChartInput) -> Drawing {
    let small = FONT * 0.92;
    let total = input.slices.iter().fold(0.0, |sum, slice| sum + js::max(0.0, slice.value));
    let slices: Vec<&PieSliceInput> = input.slices.iter().filter(|slice| slice.value > 0.0).collect();
    let subtitle = input.subtitle.as_deref().filter(|subtitle| !subtitle.is_empty());
    // Up to a line of labels may sit above and below the circle.
    let title_room = FONT * 2.4 + if subtitle.is_some() { FONT * 1.3 } else { 0.0 };
    let cy = title_room + LINE * 1.5 + RADIUS;
    let cx = WIDTH / 2.0;
    let mut shapes = vec![
        Shape::text(WIDTH / 2.0, FONT * 1.3, clip(&input.title, WIDTH - 8.0, FONT), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true),
    ];
    if let Some(subtitle) = subtitle {
        shapes.push(
            Shape::text(WIDTH / 2.0, FONT * 2.6, clip(subtitle, WIDTH - 8.0, small), ColorRole::Muted)
                .part("subtitle")
                .anchor(Anchor::Middle)
                .size(small),
        );
    }
    let at = |angle: f64, r: f64| -> Point { [cx + r * libm::sin(angle), cy - r * libm::cos(angle)] };

    let mut placed: Vec<Placed> = Vec::new();
    let mut start = 0.0;
    for slice in &slices {
        // 2π times a count past about 2.9e307 overflows, and an infinite sweep drew points for ever.
        let sweep = if total > 0.0 { finite_or((2.0 * PI * slice.value) / total, || 2.0 * PI * (slice.value / total)) } else { 0.0 };
        if slices.len() == 1 {
            shapes.push(Shape::circle(cx, cy, RADIUS, Some(slice.color), ColorRole::Paper, 1.5).part("slice").tip(slice.tip.clone()));
        } else {
            let steps = js::max(2.0, (sweep / STEP).ceil());
            let mut points: Vec<Point> = vec![[cx, cy]];
            let mut i = 0.0;
            while i <= steps {
                points.push(at(start + (sweep * i) / steps, RADIUS));
                i += 1.0;
            }
            shapes.push(Shape::polygon(points, slice.color, ColorRole::Paper, 1.5).part("slice").tip(slice.tip.clone()));
        }
        let middle = start + sweep / 2.0;
        placed.push(Placed { slice, middle, right: libm::sin(middle) >= 0.0, y: at(middle, RADIUS + 14.0)[1] });
        start += sweep;
    }

    // Labels beside the pie, spread apart on each side, each with a leader line from its slice.
    let top = title_room + FONT;
    for right in [true, false] {
        let mut side: Vec<usize> = (0..placed.len()).filter(|i| placed[*i].right == right).collect();
        spread(&mut placed, &mut side, top, f64::INFINITY);
        for p in side.iter().map(|i| &placed[*i]) {
            let [rim_x, rim_y] = at(p.middle, RADIUS + 2.0);
            let [out_x, _] = at(p.middle, RADIUS + 14.0);
            let x = if right { js::max(out_x, cx + 12.0) + 8.0 } else { js::min(out_x, cx - 12.0) - 8.0 };
            let elbow_x = if right { x - 6.0 } else { x + 6.0 };
            shapes.push(
                Shape::path(vec![[rim_x, rim_y], [elbow_x, p.y], [x - if right { 2.0 } else { -2.0 }, p.y]], ColorRole::Muted, 1.0)
                    .part("leader"),
            );
            let number = format!(" {}", p.slice.text);
            // The room from the label to the edge of the chart.
            let room = (if right { WIDTH - x } else { x }) - 6.0;
            let name = clip(&p.slice.name, room - text_width(&number, small), small);
            shapes.push(
                Shape::text(x, p.y + small * 0.35, format!("{name}{number}"), ColorRole::Text)
                    .part("slice-label")
                    .anchor(if right { Anchor::Start } else { Anchor::End })
                    .size(small)
                    .tip(p.slice.tip.clone()),
            );
        }
    }
    let lowest = max_of(cy + RADIUS + LINE * 1.5, placed.iter().map(|p| p.y + LINE));
    Drawing { width: WIDTH, height: (lowest + 6.0).ceil(), label: input.label.clone(), font_size: FONT, shapes }
}

/// `value`, or where it overflowed, `instead`.
fn finite_or(value: f64, instead: impl FnOnce() -> f64) -> f64 {
    if value.is_finite() { value } else { instead() }
}
