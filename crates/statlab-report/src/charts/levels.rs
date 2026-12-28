//! Smooth regions of a mesh of values: the shading of the contour plot and of the wafer plot (P10).
//!
//! The mesh is refined by Catmull and Rom's cubic, which passes through every node, and each level's
//! region, where the value is at or above it, is filled over the region of the level below. A cell
//! wholly inside is part of a rectangle, and a cell the level (or the wafer's edge) crosses is cut
//! where it crosses, so the edges are smooth and nothing falls outside.

use std::collections::BTreeMap;

use super::shapes::{ColorRole, Point, Shape};

/// Catmull and Rom's cubic through four values at −1, 0, 1 and 2, at `t` in [0, 1].
fn cubic(p: [f64; 4], t: f64) -> f64 {
    let [a, b, c, d] = p;
    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
}

/// A mesh with `times` as many cells each way, the same at its old nodes. Each new value stays
/// within the four nodes around it and their own neighbors, so no peak rises above the data's.
pub fn refine(z: &[Vec<f64>], times: usize) -> Vec<Vec<f64>> {
    let (rows, cols) = (z.len(), z.first().map_or(0, Vec::len));
    if times < 2 || rows < 2 || cols < 2 {
        return z.to_vec();
    }
    let around = |at: usize, count: usize| [at.saturating_sub(1), at, (at + 1).min(count - 1), (at + 2).min(count - 1)];
    let place = |k: usize, count: usize| {
        let cell = (k / times).min(count - 2);
        (cell, (k - cell * times) as f64 / times as f64)
    };
    let mut fine = Vec::with_capacity((rows - 1) * times + 1);
    for j in 0..=(rows - 1) * times {
        let (row, t) = place(j, rows);
        let mut line = Vec::with_capacity((cols - 1) * times + 1);
        for i in 0..=(cols - 1) * times {
            let (col, s) = place(i, cols);
            let (near_x, near_y) = (around(col, cols), around(row, rows));
            let across = near_y.map(|j| cubic(near_x.map(|i| z[j][i]), s));
            let (low, high) = near_y
                .iter()
                .flat_map(|&j| near_x.iter().map(move |&i| z[j][i]))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(v), high.max(v)));
            line.push(cubic(across, t).clamp(low, high));
        }
        fine.push(line);
    }
    fine
}

/// A mesh's value at a place, in shares of its width and height, linear between its nodes.
pub fn between(z: &[Vec<f64>], u: f64, v: f64) -> f64 {
    let place = |t: f64, count: usize| {
        let at = t.clamp(0.0, 1.0) * (count - 1) as f64;
        let low = (at.floor() as usize).min(count - 2);
        (low, at - low as f64)
    };
    let ((i, s), (j, t)) = (place(u, z[0].len()), place(v, z.len()));
    let row = |j: usize| z[j][i] * (1.0 - s) + z[j][i + 1] * s;
    row(j) * (1.0 - t) + row(j + 1) * t
}

/// The part of a polygon whose value is at least `bound`, the value linear along each edge.
fn at_least(points: &[(Point, f64)], bound: f64) -> Vec<(Point, f64)> {
    let mut out = Vec::new();
    for k in 0..points.len() {
        let (a, b) = (points[k], points[(k + 1) % points.len()]);
        let (inside, next) = (a.1 >= bound, b.1 >= bound);
        if inside {
            out.push(a);
        }
        if inside != next {
            out.push((crossing(a, b, bound), bound));
        }
    }
    out
}

/// Where a level crosses an edge, the same from either end.
fn crossing(a: (Point, f64), b: (Point, f64), level: f64) -> Point {
    let (a, b) = if (a.0[0], a.0[1]) <= (b.0[0], b.0[1]) { (a, b) } else { (b, a) };
    let t = (level - a.1) / (b.1 - a.1);
    [a.0[0] + t * (b.0[0] - a.0[0]), a.0[1] + t * (b.0[1] - a.0[1])]
}

/// A circle that cuts the shading: its center and radius on the page.
pub type Rim = (f64, f64, f64);

/// The mesh on the page: each column's x, each row's y and the values, z[j][i] at (xs[i], ys[j]).
pub struct Mesh<'a> {
    pub xs: &'a [f64],
    pub ys: &'a [f64],
    pub z: &'a [Vec<f64>],
}

/// Fill the mesh, `colors[0]` below the first level and `colors[k]` from level k − 1 up, inside the
/// rim when there is one.
pub fn fill(shapes: &mut Vec<Shape>, mesh: &Mesh, levels: &[f64], colors: &[ColorRole], rim: Option<Rim>, part: &'static str) {
    let (cols, rows) = (mesh.xs.len().saturating_sub(1), mesh.ys.len().saturating_sub(1));
    let depth = |p: Point| rim.map_or(1.0, |(cx, cy, r)| r - (p[0] - cx).hypot(p[1] - cy));
    let lowest = mesh.z.iter().flatten().copied().fold(f64::INFINITY, f64::min);
    // The highest level every value reaches needs no color beneath it.
    let first = levels.iter().take_while(|&&level| level <= lowest).count();
    for (k, &color) in colors.iter().enumerate().skip(first) {
        let level = if k == first { f64::NEG_INFINITY } else { levels[k - 1] };
        // Runs of whole cells, by their first and last column, joined down the rows they repeat in.
        let mut open: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        for j in 0..=rows {
            let mut runs: Vec<(usize, usize)> = Vec::new();
            for i in (0..cols).filter(|_| j < rows) {
                let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| ([mesh.xs[i], mesh.ys[j]], mesh.z[j][i]));
                let above = corners.iter().filter(|c| c.1 >= level).count();
                let within = corners.iter().filter(|c| depth(c.0) >= 0.0).count();
                if above == 0 || within == 0 {
                    continue;
                }
                if above == 4 && within == 4 {
                    match runs.last_mut() {
                        Some(run) if run.1 == i => run.1 = i + 1,
                        _ => runs.push((i, i + 1)),
                    }
                    continue;
                }
                for piece in pieces(corners) {
                    let mut points = at_least(&piece, level);
                    if within < 4 && points.len() >= 3 {
                        let deep: Vec<(Point, f64)> = points.iter().map(|p| (p.0, depth(p.0))).collect();
                        points = at_least(&deep, 0.0);
                    }
                    if points.len() >= 3 {
                        shapes.push(Shape::polygon(points.iter().map(|p| p.0).collect(), color, color, 0.6).part(part));
                    }
                }
            }
            let ended: Vec<(usize, usize)> = open.keys().copied().filter(|run| !runs.contains(run)).collect();
            for run in ended {
                let from = open.remove(&run).unwrap_or(j);
                let (left, right) = (mesh.xs[run.0].min(mesh.xs[run.1]), mesh.xs[run.0].max(mesh.xs[run.1]));
                let (top, foot) = (mesh.ys[from].min(mesh.ys[j]), mesh.ys[from].max(mesh.ys[j]));
                shapes.push(Shape::rect(left, top, right - left, foot - top, Some(color), color, 0.6).part(part));
            }
            for run in runs {
                open.entry(run).or_insert(j);
            }
        }
    }
}

/// A cell's four triangles about its middle, whose value is the corners' mean, so no direction
/// across it is favored.
fn pieces(corners: [(Point, f64); 4]) -> [[(Point, f64); 3]; 4] {
    let mean = |at: fn(&(Point, f64)) -> f64| corners.iter().map(|c| at(c) / 4.0).sum::<f64>();
    let middle = ([mean(|c| c.0[0]), mean(|c| c.0[1])], mean(|c| c.1));
    [0, 1, 2, 3].map(|k| [corners[k], corners[(k + 1) % 4], middle])
}

/// A level's lines over the mesh, each run of them joined into one path.
pub fn lines(mesh: &Mesh, level: f64) -> Vec<Vec<Point>> {
    let mut segments: Vec<[Point; 2]> = Vec::new();
    for j in 0..mesh.ys.len().saturating_sub(1) {
        for i in 0..mesh.xs.len().saturating_sub(1) {
            let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| ([mesh.xs[i], mesh.ys[j]], mesh.z[j][i]));
            for piece in pieces(corners) {
                let cuts: Vec<Point> = (0..3)
                    .map(|k| (piece[k], piece[(k + 1) % 3]))
                    .filter(|(a, b)| (a.1 >= level) != (b.1 >= level))
                    .map(|(a, b)| crossing(a, b, level))
                    .collect();
                if let [a, b] = cuts[..] {
                    segments.push([a, b]);
                }
            }
        }
    }
    joined(segments)
}

/// Segments joined end to end where their ends meet.
fn joined(segments: Vec<[Point; 2]>) -> Vec<Vec<Point>> {
    let key = |p: Point| ((p[0] * 1e4).round() as i64, (p[1] * 1e4).round() as i64);
    let segments: Vec<[Point; 2]> = segments.into_iter().filter(|s| key(s[0]) != key(s[1])).collect();
    let mut ends: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
    for (k, segment) in segments.iter().enumerate() {
        for end in segment {
            ends.entry(key(*end)).or_default().push(k);
        }
    }
    let mut used = vec![false; segments.len()];
    let mut paths = Vec::new();
    // The open lines from an end first, then the closed ones from anywhere.
    let starts = (0..segments.len()).filter(|&k| segments[k].iter().any(|end| ends[&key(*end)].len() == 1));
    for start in starts.chain(0..segments.len()).collect::<Vec<_>>() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let [mut a, mut b] = segments[start];
        if ends[&key(b)].len() == 1 {
            (a, b) = (b, a);
        }
        let mut path = vec![a, b];
        while let Some(&next) = ends[&key(b)].iter().find(|&&k| !used[k]) {
            used[next] = true;
            let [c, d] = segments[next];
            b = if key(c) == key(b) { d } else { c };
            path.push(b);
        }
        paths.push(path);
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::Kind;

    fn hill(n: usize) -> Vec<Vec<f64>> {
        let at = |k: usize| k as f64 / (n - 1) as f64 - 0.5;
        (0..n).map(|j| (0..n).map(|i| 1.0 - at(i).hypot(at(j))).collect()).collect()
    }

    #[test]
    fn refining_keeps_the_nodes_and_their_range() {
        let coarse = hill(5);
        let fine = refine(&coarse, 4);
        assert_eq!((fine.len(), fine[0].len()), (17, 17));
        for j in 0..5 {
            for i in 0..5 {
                assert!((fine[4 * j][4 * i] - coarse[j][i]).abs() < 1e-15);
            }
        }
        assert!(fine.iter().flatten().all(|&v| v <= 1.0 && v >= coarse[0][0]));
        assert_eq!(refine(&coarse, 1), coarse);
    }

    #[test]
    fn a_level_round_a_hill_is_one_closed_line_at_its_height() {
        let axis: Vec<f64> = (0..21).map(|k| f64::from(k) * 10.0).collect();
        let z = hill(21);
        let mesh = Mesh { xs: &axis, ys: &axis, z: &z };
        let paths = lines(&mesh, 0.7);
        assert_eq!(paths.len(), 1);
        let path = &paths[0];
        let (first, last) = (path[0], path[path.len() - 1]);
        assert!((first[0] - last[0]).abs() < 1e-3 && (first[1] - last[1]).abs() < 1e-3);
        assert!(path.iter().all(|p| ((p[0] - 100.0).hypot(p[1] - 100.0) - 60.0).abs() < 1.0));
        assert!(lines(&mesh, 2.0).is_empty());
    }

    #[test]
    fn the_shading_never_leaves_the_rim() {
        let axis: Vec<f64> = (0..41).map(|k| f64::from(k) * 5.0).collect();
        let z = hill(41);
        let mut shapes = Vec::new();
        let colors = [ColorRole::Paper, ColorRole::Text, ColorRole::Muted];
        fill(&mut shapes, &Mesh { xs: &axis, ys: &axis, z: &z }, &[0.6, 0.8], &colors, Some((100.0, 100.0, 95.0)), "shade");
        assert!(!shapes.is_empty());
        let area = |color: ColorRole| -> f64 {
            shapes
                .iter()
                .map(|shape| match &shape.kind {
                    Kind::Rect { x, y, w, h, fill: Some(fill), .. } if *fill == color => {
                        for corner in [[*x, *y], [x + w, *y], [*x, y + h], [x + w, y + h]] {
                            assert!((corner[0] - 100.0).hypot(corner[1] - 100.0) <= 95.0 + 1e-9);
                        }
                        w * h
                    }
                    Kind::Polygon { points, fill, .. } if *fill == color => {
                        assert!(points.iter().all(|p| (p[0] - 100.0).hypot(p[1] - 100.0) <= 95.0 + 1e-6));
                        let n = points.len();
                        (0..n).map(|k| (points[k], points[(k + 1) % n])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs() / 2.0
                    }
                    _ => 0.0,
                })
                .sum()
        };
        // Each layer covers its whole region: the disc, then the circles of radius 80 and 40.
        for (color, r) in [(colors[0], 95.0), (colors[1], 80.0), (colors[2], 40.0)] {
            let circle = std::f64::consts::PI * r * r;
            assert!((area(color) - circle).abs() < 0.01 * circle, "{} against {circle}", area(color));
        }
    }
}
