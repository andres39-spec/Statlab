//! A map of points (P11): sets of points on two axes, each with a color and symbol of its own, and
//! names beside the points where they have them: a correspondence analysis's rows and columns, or
//! the rows of each group on the first two discriminant axes. The axes can share one scale, so that
//! distances on the map read the same in every direction.

use super::axes::{AxisSpec, Decimal, FrameOptions, frame, max_of, min_of, text_width};
use super::scatter::{LegendEntry, group_style, legend_shapes, marker, marker_dot};
use super::shapes::{Anchor, ColorRole, Drawing, Shape};
use super::thin::{self, Dot};

pub struct MapSet<'a> {
    /// The set's name in the legend.
    pub name: String,
    pub points: &'a [(f64, f64)],
    /// The points' names, drawn beside them; none for points without.
    pub names: Option<&'a [String]>,
    pub tip: Box<dyn Fn(usize) -> String + 'a>,
}

pub struct PointMapInput<'a> {
    pub title: String,
    pub x_title: String,
    pub y_title: String,
    pub sets: Vec<MapSet<'a>>,
    /// One scale for both axes.
    pub square: bool,
    /// A line at 0 across each axis that holds it.
    pub zero_lines: bool,
    /// The line where both coordinates are the same (P12).
    pub diagonal: bool,
    pub decimal: Decimal,
}

const FONT: f64 = 12.0;
const POINT: f64 = 3.8;
const LABEL: f64 = FONT * 0.88;

/// The area of two boxes (left, top, right, bottom) in common.
fn overlap(a: [f64; 4], b: [f64; 4]) -> f64 {
    (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0)
}

pub fn point_map_drawing(input: &PointMapInput) -> Drawing {
    let (width, plot_height) = (640.0, 460.0);
    let xs = || input.sets.iter().flat_map(|set| set.points.iter().map(|p| p.0));
    let ys = || input.sets.iter().flat_map(|set| set.points.iter().map(|p| p.1));
    let zero = if input.zero_lines { [0.0; 1].as_slice() } else { &[] };
    let ends = |values: &mut dyn Iterator<Item = f64>| {
        let values: Vec<f64> = values.chain(zero.iter().copied()).collect();
        (min_of(f64::INFINITY, values.iter().copied()), max_of(f64::NEG_INFINITY, values.iter().copied()))
    };
    let (x_ends, y_ends) = (ends(&mut xs()), ends(&mut ys()));
    let pad = 0.08;
    let options_for = |x: (f64, f64), y: (f64, f64)| {
        let mut options =
            FrameOptions::new(width, plot_height, FONT, AxisSpec::linear(x.0, x.1, pad), AxisSpec::linear(y.0, y.1, pad), input.decimal);
        options.title = Some(input.title.clone());
        options.x_title = Some(input.x_title.clone());
        options.y_title = Some(input.y_title.clone());
        options
    };
    let mut f = frame(&options_for(x_ends, y_ends));
    if input.square {
        // Widen the axis whose units are drawn larger, about its middle; the frame's room for the
        // ticks may change with it, so twice over.
        for _ in 0..2 {
            let (across, down) = ((f.right - f.left).max(1.0), (f.bottom - f.top).max(1.0));
            let unit = ((x_ends.1 - x_ends.0) / across).max((y_ends.1 - y_ends.0) / down);
            if !unit.is_finite() || unit <= 0.0 {
                break;
            }
            let about = |ends: (f64, f64), pixels: f64| {
                let (middle, half) = (ends.0 / 2.0 + ends.1 / 2.0, unit * pixels / 2.0);
                (middle - half, middle + half)
            };
            f = frame(&options_for(about(x_ends, across), about(y_ends, down)));
        }
    }
    let mut shapes = std::mem::take(&mut f.shapes);
    if input.zero_lines {
        shapes.push(Shape::line(f.x(0.0), f.top, f.x(0.0), f.bottom, ColorRole::Muted, 1.0).part("zero").dash(true));
        shapes.push(Shape::line(f.left, f.y(0.0), f.right, f.y(0.0), ColorRole::Muted, 1.0).part("zero").dash(true));
    }

    if input.diagonal {
        let (from, to) = (x_ends.0.max(y_ends.0), x_ends.1.min(y_ends.1));
        if from < to {
            shapes.push(Shape::line(f.x(from), f.y(from), f.x(to), f.y(to), ColorRole::Muted, 1.0).part("diagonal").dash(true));
        }
    }

    // The points, in order, those no one could see left out of a large map.
    let points: Vec<(usize, usize)> =
        input.sets.iter().enumerate().flat_map(|(k, set)| (0..set.points.len()).map(move |i| (k, i))).collect();
    let dots: Vec<Dot> = points
        .iter()
        .map(|&(k, i)| {
            let (x, y) = input.sets[k].points[i];
            marker_dot(group_style(k).1, f.x(x), f.y(y), POINT)
        })
        .collect();
    for one in thin::seen(&dots, width, plot_height) {
        let (k, i) = points[one.dot];
        let (color, symbol) = group_style(k);
        let Dot { x, y, .. } = dots[one.dot];
        let mut shape = marker(symbol, x, y, POINT, color, Some((input.sets[k].tip)(i)), "point");
        for &other in &one.stands_for {
            shape = shape.stands_for(points[other].0, [(points[other].1, dots[other].x, dots[other].y)]);
        }
        shapes.push(shape);
    }

    // The names, each where it covers the least of the points and of the names before it.
    let named: Vec<usize> = (0..points.len()).filter(|&at| input.sets[points[at].0].names.is_some()).collect();
    let mut taken: Vec<[f64; 4]> =
        named.iter().map(|&at| [dots[at].x - POINT, dots[at].y - POINT, dots[at].x + POINT, dots[at].y + POINT]).collect();
    for &at in &named {
        let (k, i) = points[at];
        let Some(name) = input.sets[k].names.and_then(|names| names.get(i)).filter(|name| !name.is_empty()) else { continue };
        let (wide, tall) = (text_width(name, LABEL), LABEL);
        let (x, y) = (dots[at].x, dots[at].y);
        let gap = POINT + 3.0;
        let places = [
            (Anchor::Start, gap, 0.0),
            (Anchor::End, -gap, 0.0),
            (Anchor::Middle, 0.0, -gap - tall * 0.5),
            (Anchor::Middle, 0.0, gap + tall * 0.5),
            (Anchor::Start, gap * 0.8, -tall * 0.75),
            (Anchor::Start, gap * 0.8, tall * 0.75),
            (Anchor::End, -gap * 0.8, -tall * 0.75),
            (Anchor::End, -gap * 0.8, tall * 0.75),
        ];
        let block = |(anchor, dx, dy): (Anchor, f64, f64)| {
            let left = match anchor {
                Anchor::Start => x + dx,
                Anchor::Middle => x + dx - wide / 2.0,
                Anchor::End => x + dx - wide,
            };
            [left, y + dy - tall / 2.0, left + wide, y + dy + tall / 2.0]
        };
        let cost = |place: (Anchor, f64, f64)| {
            let own = block(place);
            let hidden: f64 = taken.iter().map(|&other| overlap(own, other)).sum();
            let outside = wide * tall - overlap(own, [f.left, f.top, width - 4.0, f.bottom]);
            hidden + 4.0 * outside
        };
        let mut best = places[0];
        let mut least = cost(best);
        for &place in &places[1..] {
            if least <= 0.0 {
                break;
            }
            let own = cost(place);
            if own < least {
                (best, least) = (place, own);
            }
        }
        taken.push(block(best));
        shapes.push(
            Shape::text(x + best.1, y + best.2 + LABEL * 0.35, name.clone(), ColorRole::Text).part("point-name").anchor(best.0).size(LABEL),
        );
    }

    let mut height = plot_height;
    if input.sets.len() > 1 {
        let entries: Vec<LegendEntry> = input
            .sets
            .iter()
            .enumerate()
            .map(|(k, set)| {
                let (color, symbol) = group_style(k);
                LegendEntry { name: set.name.clone(), color, symbol }
            })
            .collect();
        let (legend, legend_height) = legend_shapes(&entries, f.left, width - 8.0, plot_height + 2.0, FONT);
        shapes.extend(legend);
        height += legend_height + 6.0;
    }
    Drawing { width, height, label: input.title.clone(), font_size: FONT, shapes }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(points: &[(f64, f64)], names: Option<&[String]>, square: bool) -> Drawing {
        point_map_drawing(&PointMapInput {
            title: "Map".into(),
            x_title: "One".into(),
            y_title: "Two".into(),
            sets: vec![MapSet { name: "All".into(), points, names, tip: Box::new(|i| format!("{i}")) }],
            square,
            zero_lines: true,
            diagonal: false,
            decimal: Decimal::Point,
        })
    }

    /// The centers of the points drawn.
    fn centers(drawing: &Drawing) -> Vec<[f64; 2]> {
        let svg = super::super::shapes::drawing_to_svg(drawing, &super::super::shapes::PRINT_PALETTE);
        svg.split("<circle ")
            .skip(1)
            .map(|circle| {
                let read = |key: &str| circle.split(&format!("{key}=\"")).nth(1).unwrap().split('"').next().unwrap().parse().unwrap();
                [read("cx"), read("cy")]
            })
            .collect()
    }

    #[test]
    fn a_square_map_draws_one_unit_alike_both_ways() {
        let points = [(0.0, 0.0), (3.0, 0.0), (0.0, 0.5)];
        let at = centers(&map(&points, None, true));
        let (across, up) = ((at[1][0] - at[0][0]) / 3.0, (at[0][1] - at[2][1]) / 0.5);
        assert!((across / up - 1.0).abs() < 0.02, "{across} {up}");
    }

    #[test]
    fn names_stay_apart_and_every_point_is_drawn() {
        let points: Vec<(f64, f64)> = (0..12).map(|i| (f64::from(i % 4), f64::from(i / 4))).collect();
        let names: Vec<String> = (0..12).map(|i| format!("Point {i}")).collect();
        let drawing = map(&points, Some(&names), false);
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("point-name")).count(), 12);
        assert_eq!(centers(&drawing).len(), 12);
        // A single point, points in one place and huge ones draw too.
        map(&[(0.0, 0.0)], None, true);
        map(&[(2.0, 2.0); 3], Some(&names[..3]), true);
        map(&[(1e300, -1e300), (-1e300, 1e300)], None, true);
    }
}
