//! Selecting a graph's points (P10), without the browser: which points a click or a box reaches,
//! the order the keyboard goes through them, and the rings drawn over those selected. The overlay
//! that uses it is `ui/brush.rs`; the rows behind the points are statlab-report's `brush`.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::fmt::Write;

use statlab_report::charts::shapes::Mark;

/// Points drawn this close together, in the drawing's units, are at the same place.
const SAME_PLACE: f64 = 0.5;

/// The order the keyboard goes through a graph's points: from left to right, then from the top.
pub fn in_order(mut points: Vec<Mark>) -> Vec<Mark> {
    points.sort_by(|a, b| {
        let order = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
        order(a.x, b.x).then(order(a.y, b.y)).then((a.plot, a.series, a.index).cmp(&(b.plot, b.series, b.index)))
    });
    points
}

/// The point nearest to a place, no farther than `reach`.
pub fn nearest(points: &[Mark], x: f64, y: f64, reach: f64) -> Option<usize> {
    // In order of x, so only the points within reach across need looking at.
    let from = points.partition_point(|point| point.x < x - reach);
    let mut best = None;
    let mut least = reach * reach;
    for (i, point) in points.iter().enumerate().skip(from).take_while(|(_, point)| point.x <= x + reach) {
        let away = (point.x - x).powi(2) + (point.y - y).powi(2);
        if away <= least {
            (best, least) = (Some(i), away);
        }
    }
    best
}

/// The points at the same place as this one, itself included.
pub fn together(points: &[Mark], at: usize) -> Vec<usize> {
    let Some(point) = points.get(at) else { return Vec::new() };
    let from = points.partition_point(|other| other.x < point.x - SAME_PLACE);
    let near = points.iter().enumerate().skip(from).take_while(|(_, other)| other.x <= point.x + SAME_PLACE);
    near.filter(|(_, other)| (other.y - point.y).abs() <= SAME_PLACE).map(|(i, _)| i).collect()
}

/// The points inside a box, given two of its corners.
pub fn boxed(points: &[Mark], (x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> Vec<usize> {
    let (left, right) = (x0.min(x1), x0.max(x1));
    let (top, bottom) = (y0.min(y1), y0.max(y1));
    let from = points.partition_point(|point| point.x < left);
    let across = points.iter().enumerate().skip(from).take_while(|(_, point)| point.x <= right);
    across.filter(|(_, point)| point.y >= top && point.y <= bottom).map(|(i, _)| i).collect()
}

/// Where a key takes the current point: the arrows to the next or the previous place (points at
/// the same place count as one), Page Up and Page Down a tenth of the way, Home and End the ends.
pub fn step(points: &[Mark], at: Option<usize>, key: &str) -> Option<usize> {
    let last = points.len().checked_sub(1)?;
    let leap = (points.len() / 10).max(1);
    let same = |a: usize, b: usize| (points[a].x - points[b].x).abs() <= SAME_PLACE && (points[a].y - points[b].y).abs() <= SAME_PLACE;
    Some(match (key, at.map(|at| at.min(last))) {
        ("Home", _) => 0,
        ("End", _) => last,
        ("ArrowRight" | "ArrowDown" | "ArrowLeft" | "ArrowUp" | "PageUp" | "PageDown", None) => 0,
        ("ArrowRight" | "ArrowDown", Some(at)) => (at + 1..=last).find(|&next| !same(at, next)).unwrap_or(at),
        ("ArrowLeft" | "ArrowUp", Some(at)) => (0..at).rev().find(|&next| !same(at, next)).unwrap_or(at),
        ("PageDown", Some(at)) => (at + leap).min(last),
        ("PageUp", Some(at)) => at.saturating_sub(leap),
        _ => return None,
    })
}

/// Rings around points, as one path; points within a unit of another share a ring.
pub fn rings(points: impl Iterator<Item = (f64, f64)>, radius: f64) -> String {
    let mut seen = HashSet::new();
    let mut path = String::new();
    for (x, y) in points {
        let at = (x.round() as i64, y.round() as i64);
        if seen.insert(at) {
            let around = 2.0 * radius;
            _ = write!(path, "M{:.1} {y:.1}a{radius} {radius} 0 1 0 {around} 0a{radius} {radius} 0 1 0 -{around} 0", x - radius);
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(at: &[(f64, f64)]) -> Vec<Mark> {
        in_order(at.iter().enumerate().map(|(i, &(x, y))| Mark { plot: 0, series: 0, index: i as u32, x, y }).collect())
    }

    #[test]
    fn a_click_takes_the_nearest_point_within_reach_and_those_at_its_place() {
        let points = points(&[(10.0, 10.0), (30.0, 10.0), (30.2, 10.1), (31.0, 90.0)]);
        assert_eq!(nearest(&points, 12.0, 11.0, 8.0), Some(0));
        assert_eq!(nearest(&points, 20.0, 10.0, 8.0), None);
        assert_eq!(nearest(&points, 30.3, 10.1, 8.0), Some(2));
        assert_eq!(together(&points, 2), [1, 2]);
        assert_eq!(together(&points, 3), [3]);
        assert_eq!(nearest(&[], 0.0, 0.0, 8.0), None);
    }

    #[test]
    fn a_box_takes_the_points_inside_whichever_way_it_is_drawn() {
        let points = points(&[(10.0, 10.0), (20.0, 50.0), (30.0, 20.0), (40.0, 20.0)]);
        assert_eq!(boxed(&points, (15.0, 0.0), (35.0, 60.0)), [1, 2]);
        assert_eq!(boxed(&points, (35.0, 60.0), (15.0, 0.0)), [1, 2]);
        assert_eq!(boxed(&points, (15.0, 0.0), (35.0, 30.0)), [2]);
        assert!(boxed(&points, (0.0, 0.0), (5.0, 5.0)).is_empty());
    }

    #[test]
    fn the_arrow_keys_go_through_every_place_once() {
        let points = points(&[(30.0, 10.0), (10.0, 10.0), (10.0, 10.0), (20.0, 5.0)]);
        assert_eq!(step(&points, None, "ArrowRight"), Some(0));
        assert_eq!(step(&points, Some(0), "ArrowRight"), Some(2));
        assert_eq!(step(&points, Some(2), "ArrowDown"), Some(3));
        assert_eq!(step(&points, Some(3), "ArrowRight"), Some(3));
        assert_eq!(step(&points, Some(2), "ArrowLeft"), Some(1));
        assert_eq!(step(&points, Some(3), "Home"), Some(0));
        assert_eq!(step(&points, Some(0), "End"), Some(3));
        assert_eq!(step(&points, Some(1), "PageDown"), Some(2));
        assert_eq!(step(&points, Some(1), "x"), None);
        assert_eq!(step(&[], None, "ArrowRight"), None);
    }

    #[test]
    fn points_at_one_place_share_a_ring() {
        let path = rings([(10.0, 10.0), (10.2, 9.9), (50.0, 10.0)].into_iter(), 6.0);
        assert_eq!(path.matches('M').count(), 2);
        assert!(path.starts_with("M4.0 10.0a6 6 0 1 0 12 0a6 6 0 1 0 -12 0"), "{path}");
    }
}
