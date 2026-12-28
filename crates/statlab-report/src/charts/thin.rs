//! Graphs of many thousands of points (P10), drawn without the marks no one could see. A graph of
//! a few thousand points is drawn whole. Past that, a dot lying wholly under later ones is left
//! out (on a grid of half a pixel, so dots on the same half-pixel always go), and a line keeps, in
//! each half-pixel column it crosses, the first, lowest, highest and last of its points. Every
//! point still has its place: the shape drawn on top of it stands for it too (`Shape::marks`).

use std::collections::HashMap;

use super::shapes::Point;

/// Graphs of up to this many points are drawn whole.
pub const WHOLE: usize = 5_000;

/// Grid cells to a drawing unit (a pixel at the usual size).
const CELLS: f64 = 2.0;

/// A mark on the graph, in the order they are painted.
#[derive(Clone, Copy, Debug)]
pub struct Dot {
    pub x: f64,
    pub y: f64,
    /// The radius within which it hides what is under it (0 for an open circle).
    pub covers: f64,
    /// The radius that holds all of it.
    pub reach: f64,
}

/// A dot that is drawn, and the dots it stands for, itself first.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub dot: usize,
    pub stands_for: Vec<usize>,
}

fn cell(at: f64) -> i32 {
    (at * CELLS).round() as i32
}

/// The cells within a radius (in eighths of a drawing unit) of a cell, the farthest first, where one
/// left uncovered shows soonest.
fn disk(disks: &mut HashMap<i32, Vec<(i32, i32)>>, eighths: f64) -> &[(i32, i32)] {
    disks.entry(eighths as i32).or_insert_with(|| {
        let radius = eighths / 8.0 * CELLS;
        let r = radius.ceil() as i32;
        let far = |(dx, dy): &(i32, i32)| dx * dx + dy * dy;
        let mut cells: Vec<(i32, i32)> = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).collect();
        cells.retain(|cell| f64::from(far(cell)) <= radius * radius);
        cells.sort_by_key(|cell| std::cmp::Reverse(far(cell)));
        cells
    })
}

/// The dots that can be seen on a drawing of this size, in the order they are painted.
pub fn seen(dots: &[Dot], width: f64, height: f64) -> Vec<Seen> {
    if dots.len() <= WHOLE {
        return (0..dots.len()).map(|dot| Seen { dot, stands_for: vec![dot] }).collect();
    }
    let (columns, rows) = ((width * CELLS).ceil() as i32 + 1, (height * CELLS).ceil() as i32 + 1);
    // Who covers each cell, from the last dot painted down.
    const NONE: u32 = u32::MAX;
    let mut top = vec![NONE; columns as usize * rows as usize];
    let mut disks = HashMap::new();
    let mut spots: HashMap<(i32, i32, i32), u32> = HashMap::new();
    let mut owner = vec![NONE; dots.len()];
    for (i, dot) in dots.iter().enumerate().rev() {
        if !(dot.x.is_finite() && dot.y.is_finite()) {
            owner[i] = i as u32;
            continue;
        }
        let (cx, cy) = (cell(dot.x), cell(dot.y));
        let spot = (cx, cy, cell(dot.reach * 4.0));
        if let Some(&same) = spots.get(&spot) {
            owner[i] = same;
            continue;
        }
        let at = |(dx, dy): (i32, i32)| {
            let (x, y) = (cx + dx, cy + dy);
            ((0..columns).contains(&x) && (0..rows).contains(&y)).then(|| y as usize * columns as usize + x as usize)
        };
        let centre = at((0, 0)).map_or(NONE, |at| top[at]);
        if centre != NONE && disk(&mut disks, (dot.reach * 8.0).ceil()).iter().filter_map(|step| at(*step)).all(|at| top[at] != NONE) {
            owner[i] = centre;
            continue;
        }
        owner[i] = i as u32;
        spots.insert(spot, i as u32);
        if dot.covers > 0.0 {
            for at in disk(&mut disks, (dot.covers * 8.0).floor()).iter().filter_map(|step| at(*step)) {
                if top[at] == NONE {
                    top[at] = i as u32;
                }
            }
        }
    }
    let mut place = vec![NONE; dots.len()];
    let mut out: Vec<Seen> = Vec::new();
    for (i, &over) in owner.iter().enumerate() {
        if over as usize == i {
            place[i] = out.len() as u32;
            out.push(Seen { dot: i, stands_for: vec![i] });
        }
    }
    for (i, &over) in owner.iter().enumerate() {
        if over as usize != i {
            out[place[over as usize] as usize].stands_for.push(i);
        }
    }
    out
}

/// A line's points as they can be seen: in each half-pixel column, its first, lowest, highest and
/// last points, in order. A line of up to `WHOLE` points stays whole.
pub fn line(points: &[Point]) -> Vec<Point> {
    if points.len() <= WHOLE {
        return points.to_vec();
    }
    let mut out: Vec<Point> = Vec::new();
    let mut start = 0;
    while start < points.len() {
        let column = cell(points[start][0]);
        let end = points[start..].iter().position(|point| cell(point[0]) != column).map_or(points.len(), |n| start + n);
        let here = &points[start..end];
        let (mut low, mut high) = (0, 0);
        for (i, point) in here.iter().enumerate() {
            if point[1] < here[low][1] {
                low = i;
            }
            if point[1] > here[high][1] {
                high = i;
            }
        }
        let mut keep = [0, low, high, here.len() - 1];
        keep.sort_unstable();
        for (k, &i) in keep.iter().enumerate() {
            if k == 0 || keep[k - 1] != i {
                out.push(here[i]);
            }
        }
        start = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed scatter of numbers in [0, 1), no library needed.
    fn noise(count: usize) -> Vec<f64> {
        let mut state = 7_u64;
        (0..count)
            .map(|_| {
                state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                (state >> 40) as f64 / f64::from(1 << 24)
            })
            .collect()
    }

    fn cloud(count: usize, r: f64) -> Vec<Dot> {
        let at = noise(2 * count);
        (0..count).map(|i| Dot { x: 40.0 + 300.0 * at[2 * i], y: 30.0 + 200.0 * at[2 * i + 1], covers: r, reach: r }).collect()
    }

    #[test]
    fn a_small_graph_is_drawn_whole() {
        let dots = vec![Dot { x: 5.0, y: 5.0, covers: 3.0, reach: 3.0 }; WHOLE];
        assert_eq!(seen(&dots, 100.0, 100.0).len(), WHOLE);
        let points: Vec<Point> = (0..WHOLE).map(|i| [i as f64 / 100.0, 1.0]).collect();
        assert_eq!(line(&points), points);
    }

    #[test]
    fn dots_that_cannot_be_seen_are_left_out_and_nothing_seen_changes() {
        let dots = cloud(40_000, 3.625);
        let kept = seen(&dots, 640.0, 420.0);
        assert!(kept.len() < 12_000, "{} drawn", kept.len());
        // Painted whole or thinned, each cell shows the same dot.
        let paint = |order: &mut dyn Iterator<Item = usize>| {
            let mut cells: HashMap<(i32, i32), usize> = HashMap::new();
            for i in order {
                let dot = dots[i];
                for dy in -8..=8_i32 {
                    for dx in -8..=8_i32 {
                        if f64::from(dx * dx + dy * dy) <= (3.625 * CELLS).powi(2) {
                            cells.insert((cell(dot.x) + dx, cell(dot.y) + dy), i);
                        }
                    }
                }
            }
            cells
        };
        let (whole, thinned) = (paint(&mut (0..dots.len())), paint(&mut kept.iter().map(|seen| seen.dot)));
        assert!(whole == thinned);
        // Every dot has one shape that stands for it, near it.
        let mut times = vec![0; dots.len()];
        for one in &kept {
            assert_eq!(one.stands_for[0], one.dot);
            for &i in &one.stands_for {
                times[i] += 1;
                assert!((dots[i].x - dots[one.dot].x).hypot(dots[i].y - dots[one.dot].y) <= 4.4);
            }
        }
        assert!(times.iter().all(|&n| n == 1));
        assert!(kept.windows(2).all(|pair| pair[0].dot < pair[1].dot));
    }

    #[test]
    fn open_circles_go_only_when_they_share_a_spot() {
        let mut dots = cloud(6_000, 3.0);
        for dot in &mut dots {
            dot.covers = 0.0;
        }
        dots[1] = dots[5_000];
        let kept = seen(&dots, 640.0, 420.0);
        assert!(kept.len() > 5_800 && kept.iter().all(|one| one.dot != 1));
    }

    #[test]
    fn a_long_line_keeps_its_ends_and_extremes() {
        let ys = noise(100_000);
        let mut points: Vec<Point> = ys.iter().enumerate().map(|(i, y)| [40.0 + i as f64 * 0.0058, 300.0 * y]).collect();
        points[50_000][1] = -40.0;
        points[70_000][1] = 390.0;
        let kept = line(&points);
        assert!(kept.len() < 4 * 1_162, "{} kept", kept.len());
        assert_eq!((kept[0], kept[kept.len() - 1]), (points[0], points[99_999]));
        assert!(kept.contains(&points[50_000]) && kept.contains(&points[70_000]));
        let mut last = 0;
        for point in &kept {
            last += points[last..].iter().position(|p| p == point).unwrap();
        }
    }
}
