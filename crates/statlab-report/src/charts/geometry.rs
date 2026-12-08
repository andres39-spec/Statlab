//! Small geometry helpers for charts (`src/charts/geometry.ts`).

use super::shapes::Point;
use statlab_data::js;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// The part of the segment from a to b inside the box (Liang-Barsky), or None if none is.
pub fn clip_line(a: Point, b: Point, area: &Box) -> Option<(Point, Point)> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let mut t0 = 0.0;
    let mut t1 = 1.0;
    let edges = [(-dx, a[0] - area.left), (dx, area.right - a[0]), (-dy, a[1] - area.top), (dy, area.bottom - a[1])];
    for (p, q) in edges {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            t0 = js::max(t0, t);
        } else {
            t1 = js::min(t1, t);
        }
        if t0 > t1 {
            return None;
        }
    }
    // An end inside the box stays exactly where it was: a + 1·(b − a) need not be b, and the next
    // segment must start where this one ends for clip_path to join them.
    let start = if t0 == 0.0 { [a[0], a[1]] } else { [a[0] + t0 * dx, a[1] + t0 * dy] };
    let end = if t1 == 1.0 { [b[0], b[1]] } else { [a[0] + t1 * dx, a[1] + t1 * dy] };
    Some((start, end))
}

/// The parts of a line through the points that lie inside the box, each as its own line.
pub fn clip_path(points: &[Point], area: &Box) -> Vec<Vec<Point>> {
    let mut parts = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    for i in 1..points.len() {
        let Some((a, b)) = clip_line(points[i - 1], points[i], area) else {
            if current.len() > 1 {
                parts.push(std::mem::take(&mut current));
            }
            current.clear();
            continue;
        };
        let joins = current.last().is_some_and(|last| last[0] == a[0] && last[1] == a[1]);
        if !joins {
            if current.len() > 1 {
                parts.push(std::mem::take(&mut current));
            }
            current = vec![a];
        }
        current.push(b);
    }
    if current.len() > 1 {
        parts.push(current);
    }
    parts
}
