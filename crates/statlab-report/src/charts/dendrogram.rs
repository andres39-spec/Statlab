//! The dendrogram of a hierarchical clustering (P9's Cluster observations and Cluster variables):
//! the items along the bottom in the order the joins put them, and each join drawn as a bracket at
//! the distance where its two clusters met. The brackets inside each final cluster take that
//! cluster's color, and a dashed line marks where the tree is cut into them.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, frame};
use super::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Shape};

/// A join's tooltip, by its place in the list of joins.
pub type JoinTip<'a> = &'a dyn Fn(usize) -> String;

pub struct DendrogramInput<'a> {
    pub title: String,
    pub y_title: String,
    pub label: String,
    /// The items' names, left to right.
    pub labels: &'a [String],
    /// Each join's two nodes and its height: nodes 0 to n − 1 are the items by place, node n + i the
    /// i-th join.
    pub joins: &'a [(usize, usize, f64)],
    /// Each item's final cluster, by place (none: every bracket in the axis's color).
    pub groups: &'a [usize],
    /// The height of the cut into the final clusters.
    pub cut: Option<f64>,
    pub decimal: Decimal,
    pub tip: JoinTip<'a>,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 420.0;
const FONT: f64 = 12.0;

/// Whether the joins make one tree over the items: each node joined once, after it exists.
pub fn is_tree(n: usize, joins: &[(usize, usize, f64)]) -> bool {
    if n < 2 || joins.len() + 1 != n {
        return false;
    }
    let mut used = vec![false; 2 * n - 1];
    for (i, &(left, right, height)) in joins.iter().enumerate() {
        let made = n + i;
        if left == right || left >= made || right >= made || used[left] || used[right] || !height.is_finite() {
            return false;
        }
        used[left] = true;
        used[right] = true;
    }
    true
}

pub fn dendrogram_drawing(input: &DendrogramInput) -> Option<Drawing> {
    let n = input.labels.len();
    if !is_tree(n, input.joins) {
        return None;
    }
    let heights = input.joins.iter().map(|j| j.2).chain(input.cut);
    let (lo, hi) = heights.fold((0.0f64, 0.0f64), |(lo, hi), h| (lo.min(h), hi.max(h)));
    let hi = if hi > lo { hi } else { lo + 1.0 };
    let small = FONT * 0.92;
    // The items' names, written upward under the axis when each has room for a line of text.
    let band = (WIDTH - 90.0) / n as f64;
    let named = band >= small * 1.1;
    let longest = input.labels.iter().map(|l| super::axes::text_width(l, small)).fold(0.0f64, f64::max);
    let room = if named { longest.min(110.0) } else { 0.0 };
    let mut options = FrameOptions::new(
        WIDTH,
        HEIGHT + room,
        FONT,
        AxisSpec::Custom { lo: -0.5, hi: n as f64 - 0.5, ticks: Vec::new() },
        AxisSpec::linear(lo, hi, 0.04),
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.y_title = Some(input.y_title.clone());
    options.grid = true;
    options.bottom_room = Some(room);
    let f = frame(&options);
    let mut shapes = f.shapes.clone();

    // Each node's place along the axis, height and final cluster.
    let mut x: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let mut y: Vec<f64> = vec![0.0; n];
    let mut group: Vec<Option<usize>> = (0..n).map(|i| input.groups.get(i).copied()).collect();
    for (i, &(left, right, height)) in input.joins.iter().enumerate() {
        let color = match (group[left], group[right]) {
            (Some(a), Some(b)) if a == b => CATEGORY_FILLS[a % CATEGORY_FILLS.len()],
            _ => ColorRole::Axis,
        };
        let (xl, xr) = (f.x(x[left]), f.x(x[right]));
        let top = f.y(height);
        let points = vec![
            [xl, f.y(y[left])],
            [xl, top],
            [xr, top],
            [xr, f.y(y[right])],
        ];
        shapes.push(Shape::path(points, color, 1.5).part("join").tip((input.tip)(i)));
        x.push((x[left] + x[right]) / 2.0);
        y.push(height);
        group.push(match (group[left], group[right]) {
            (Some(a), Some(b)) if a == b => Some(a),
            _ => None,
        });
    }
    if let Some(cut) = input.cut {
        let at = f.y(cut);
        shapes.push(Shape::line(f.left, at, f.right, at, ColorRole::Limit, 1.0).dash(true).part("cut"));
    }
    if named {
        for (i, name) in input.labels.iter().enumerate() {
            let at = f.x(i as f64);
            let color = input.groups.get(i).map_or(ColorRole::Muted, |&g| CATEGORY_FILLS[g % CATEGORY_FILLS.len()]);
            shapes.push(Shape::line(at, f.bottom, at, f.bottom + 4.0, ColorRole::Axis, 1.0));
            shapes.push(
                Shape::text(at + small * 0.35, f.bottom + 7.0, clip(name, room, small), color)
                    .anchor(Anchor::End)
                    .size(small)
                    .rotate(-90.0)
                    .part("leaf"),
            );
        }
    }
    Some(Drawing { width: WIDTH, height: HEIGHT + room, label: input.label.clone(), font_size: FONT, shapes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_and_not_one() {
        assert!(is_tree(3, &[(0, 1, 1.0), (3, 2, 2.0)]));
        assert!(!is_tree(3, &[(0, 1, 1.0), (0, 2, 2.0)]));
        assert!(!is_tree(3, &[(0, 4, 1.0), (3, 2, 2.0)]));
        assert!(!is_tree(3, &[(0, 1, 1.0)]));
        assert!(!is_tree(3, &[(0, 1, f64::NAN), (3, 2, 2.0)]));
    }

    #[test]
    fn brackets_colored_by_cluster_and_a_cut() {
        let labels: Vec<String> = ["A", "B", "C", "D"].iter().map(|s| (*s).to_owned()).collect();
        let joins = [(0, 1, 1.0), (2, 3, 1.5), (4, 5, 4.0)];
        let tip = |i: usize| format!("join {i}");
        let drawing = dendrogram_drawing(&DendrogramInput {
            title: "Dendrogram".into(),
            y_title: "Distance".into(),
            label: "Dendrogram".into(),
            labels: &labels,
            joins: &joins,
            groups: &[0, 0, 1, 1],
            cut: Some(2.75),
            decimal: Decimal::Point,
            tip: &tip,
        })
        .unwrap();
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("join")).count(), 3);
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("leaf")).count(), 4);
        assert_eq!(drawing.shapes.iter().filter(|s| s.is_part("cut")).count(), 1);
    }
}
