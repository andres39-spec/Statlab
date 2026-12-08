//! A distribution plot (`src/charts/distributionPlot.ts`): densities as curves and probabilities of
//! counts as bars, several in their own colors with a key under the graph, and optionally one area
//! shaded with its probability written on it.

use super::axes::{AxisSpec, Decimal, FrameOptions, format_tick, frame, max_of, min_of, text_width};
use super::geometry::{Box, clip_line};
use super::shapes::{Anchor, ColorRole, Drawing, Point, SERIES, Shape};
use statlab_data::js;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadedArea {
    Right,
    Left,
    Both,
    Middle,
}

pub struct PlottedCurve<'a> {
    pub name: String,
    pub discrete: bool,
    pub x: Vec<f64>,
    pub y: Vec<Option<f64>>,
    /// A tooltip for the curve or for each bar.
    pub tip: &'a dyn Fn(f64, f64) -> String,
}

#[derive(Clone, Debug)]
pub struct Shade {
    pub area: ShadedArea,
    pub cuts: Vec<f64>,
    pub pieces: Vec<String>,
    pub cut_labels: Vec<String>,
}

pub struct DistributionPlotInput<'a> {
    pub title: String,
    pub subtitle: Option<String>,
    pub label: String,
    pub x_title: String,
    pub y_title: String,
    pub curves: Vec<PlottedCurve<'a>>,
    /// On the first curve: where the area starts and ends, and the probability of each piece.
    pub shade: Option<Shade>,
    pub decimal: Decimal,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

const FONT: f64 = 12.0;

/// The highest point to show: the peak, unless the density shoots up at an end (an infinite density).
fn peak(curves: &[PlottedCurve]) -> f64 {
    let mut top = 0.0;
    for curve in curves {
        let mut ys: Vec<f64> = curve.y.iter().flatten().copied().filter(|y| y.is_finite()).collect();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        if ys.is_empty() {
            continue;
        }
        let highest = ys[ys.len() - 1];
        let typical = ys[(0.98 * (ys.len() - 1) as f64).floor() as usize];
        top = js::max(top, if !curve.discrete && highest > 5.0 * typical && typical > 0.0 { typical * 1.5 } else { highest });
    }
    if top > 0.0 { top } else { 1.0 }
}

/// Whether x lies in the shaded area.
fn in_area(x: f64, area: ShadedArea, cuts: &[f64], discrete: bool) -> bool {
    let a = cuts.first().copied().unwrap_or(f64::NAN);
    let b = cuts.get(1).copied().unwrap_or(a);
    // For counts the cuts are whole numbers or halfway marks; compare with a little room for rounding.
    let e = if discrete { 1e-9 } else { 0.0 };
    match area {
        ShadedArea::Right => x >= a - e,
        ShadedArea::Left => x <= a + e,
        ShadedArea::Both => x <= a + e || x >= b - e,
        ShadedArea::Middle => x >= a - e && x <= b + e,
    }
}

pub fn distribution_plot_drawing(input: &DistributionPlotInput) -> Drawing {
    let width = input.width.unwrap_or(560.0);
    let plot_height = input.height.unwrap_or(380.0);
    let xs: Vec<f64> = input
        .curves
        .iter()
        .flat_map(|curve| [curve.x.first().copied().unwrap_or(f64::NAN), curve.x.last().copied().unwrap_or(f64::NAN)])
        .collect();
    let discrete_only = input.curves.iter().all(|curve| curve.discrete);
    let top = peak(&input.curves) * 1.12;
    let edge = if discrete_only { 0.5 } else { 0.0 };
    let mut options = FrameOptions::new(
        width,
        plot_height,
        FONT,
        AxisSpec::Linear {
            lo: min_of(f64::INFINITY, xs.iter().copied()) - edge,
            hi: max_of(f64::NEG_INFINITY, xs.iter().copied()) + edge,
            pad: Some(if discrete_only { 0.0 } else { 0.02 }),
            zero: false,
            integer: discrete_only,
        },
        AxisSpec::Linear { lo: 0.0, hi: top, pad: Some(0.0), zero: true, integer: false },
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.subtitle = input.subtitle.clone();
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.grid = true;
    let f = frame(&options);
    let area = Box { left: f.left, right: f.right, top: f.top, bottom: f.bottom };
    let mut shapes = f.shapes.clone();
    let y = |value: f64| js::max(f.y(js::min(value, top)), f.top);

    let shade = input.shade.as_ref();
    for (k, curve) in input.curves.iter().enumerate() {
        let color = SERIES[k % SERIES.len()];
        let shaded = if k == 0 { shade } else { None };
        if curve.discrete {
            let spacing = if curve.x.len() > 1 { (f.x(curve.x[1]) - f.x(curve.x[0])).abs() } else { 20.0 };
            let bar_width = js::min(spacing * 0.6, 24.0);
            for (i, x) in curve.x.iter().enumerate() {
                let Some(value) = curve.y.get(i).copied().flatten() else { continue };
                if value <= 0.0 {
                    continue;
                }
                let inside = shaded.is_some_and(|shaded| in_area(*x, shaded.area, &shaded.cuts, true));
                let tip = (curve.tip)(*x, value);
                let part = if inside { "shaded" } else { "bar" };
                if bar_width >= 2.5 {
                    // The first distribution's bars are filled lightly, and solid where shaded; others are outlined, so overlays stay readable.
                    let fill = if inside {
                        Some(ColorRole::Box)
                    } else if k == 0 {
                        Some(ColorRole::BoxFill)
                    } else {
                        None
                    };
                    shapes.push(
                        Shape::rect(
                            f.x(*x) - bar_width / 2.0,
                            y(value),
                            bar_width,
                            f.bottom - y(value),
                            fill,
                            if k == 0 { ColorRole::Box } else { color },
                            1.0,
                        )
                        .part(part)
                        .tip(tip),
                    );
                } else {
                    let line_color = if inside {
                        ColorRole::Mean
                    } else if k == 0 {
                        ColorRole::Box
                    } else {
                        color
                    };
                    shapes.push(
                        Shape::line(f.x(*x), f.bottom, f.x(*x), y(value), line_color, if inside { 1.5 } else { 1.0 }).part(part).tip(tip),
                    );
                }
            }
            continue;
        }
        if let Some(shaded) = shaded {
            // Each shaded piece as a polygon under the curve, between consecutive points in the area.
            let mut run: Vec<Point> = Vec::new();
            let close = |run: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
                if run.len() > 1 {
                    let mut points: Vec<Point> = vec![[run[0][0], f.bottom]];
                    points.extend(run.iter().copied());
                    points.push([run[run.len() - 1][0], f.bottom]);
                    shapes.push(Shape::polygon(points, ColorRole::BoxFill, ColorRole::BoxFill, 0.0).part("shaded"));
                }
                run.clear();
            };
            for (i, x) in curve.x.iter().enumerate() {
                let value = curve.y.get(i).copied().flatten();
                let Some(value) = value.filter(|_| in_area(*x, shaded.area, &shaded.cuts, false)) else {
                    close(&mut run, &mut shapes);
                    continue;
                };
                let px = f.x(*x);
                if px < f.left - 1.0 || px > f.right + 1.0 {
                    continue;
                }
                run.push([px, y(value)]);
            }
            close(&mut run, &mut shapes);
        }
        // The curve, broken where the density is infinite, and kept inside the plot.
        let mut path: Vec<Point> = Vec::new();
        let curve_tip = (curve.tip)(f64::NAN, f64::NAN);
        let flush = |path: &mut Vec<Point>, shapes: &mut Vec<Shape>| {
            if path.len() > 1 {
                shapes.push(
                    Shape::path(std::mem::take(path), if k == 0 { ColorRole::Box } else { color }, 2.0)
                        .part("curve")
                        .maybe_tip(Some(curve_tip.clone()).filter(|tip| !tip.is_empty())),
                );
            }
            path.clear();
        };
        for (i, x) in curve.x.iter().enumerate() {
            let Some(value) = curve.y.get(i).copied().flatten() else {
                flush(&mut path, &mut shapes);
                continue;
            };
            let px = f.x(*x);
            if px < f.left - 0.5 || px > f.right + 0.5 {
                flush(&mut path, &mut shapes);
                continue;
            }
            path.push([px, y(value)]);
        }
        flush(&mut path, &mut shapes);
    }

    if let Some(shade) = shade {
        let small = FONT * 0.92;
        for (i, cut) in shade.cuts.iter().enumerate() {
            let px = f.x(*cut);
            if px < f.left || px > f.right {
                continue;
            }
            if let Some((a, b)) = clip_line([px, f.bottom], [px, f.top + small * 1.6], &area) {
                shapes.push(Shape::line(a[0], a[1], b[0], b[1], ColorRole::Mean, 1.0).part("cut").dash(true));
            }
            let label = shade.cut_labels.get(i).cloned().unwrap_or_else(|| format_tick(*cut, 3, input.decimal));
            let anchor = if px - text_width(&label, small) / 2.0 < f.left {
                Anchor::Start
            } else if px + text_width(&label, small) / 2.0 > f.right {
                Anchor::End
            } else {
                Anchor::Middle
            };
            shapes
                .push(Shape::text(px, f.top + small * 0.9, label, ColorRole::Mean).part("cut-label").anchor(anchor).bold(true).size(small));
        }
        // Each piece's probability over its middle, above the curve there.
        if let Some(curve) = input.curves.first() {
            let pieces: &[ShadedArea] =
                if shade.area == ShadedArea::Both { &[ShadedArea::Left, ShadedArea::Right] } else { std::slice::from_ref(&shade.area) };
            for (i, piece) in pieces.iter().enumerate() {
                let cuts: Vec<f64> =
                    if shade.area == ShadedArea::Both { vec![shade.cuts.get(i).copied().unwrap_or(f64::NAN)] } else { shade.cuts.clone() };
                let inside: Vec<(f64, f64)> = curve
                    .x
                    .iter()
                    .enumerate()
                    .filter_map(|(j, x)| Some((*x, curve.y.get(j).copied().flatten()?)))
                    .filter(|(x, _)| in_area(*x, *piece, &cuts, curve.discrete) && f.x(*x) >= f.left && f.x(*x) <= f.right)
                    .collect();
                if inside.is_empty() {
                    continue;
                }
                let highest = max_of(f64::NEG_INFINITY, inside.iter().map(|(_, value)| *value));
                let middle = (inside[0].0 + inside[inside.len() - 1].0) / 2.0;
                let text = shade.pieces.get(i).cloned().unwrap_or_default();
                let half = text_width(&text, FONT) / 2.0;
                // Tails: next to the cut, on the tail's side unless there is no room there; the middle: centered.
                let cut = f.x(cuts[0]);
                let outside = if *piece == ShadedArea::Left { cut - half - 6.0 } else { cut + half + 6.0 };
                let fits = if *piece == ShadedArea::Left { outside - half >= f.left + 2.0 } else { outside + half <= f.right - 2.0 };
                let at = if *piece == ShadedArea::Middle {
                    f.x(middle)
                } else if fits {
                    outside
                } else if *piece == ShadedArea::Left {
                    cut + half + 6.0
                } else {
                    cut - half - 6.0
                };
                let x = js::min(js::max(at, f.left + half + 2.0), f.right - half - 2.0);
                let y_text = js::max(js::min(y(highest) - 8.0, f.bottom - 8.0), f.top + FONT * 2.4);
                shapes.push(Shape::text(x, y_text, text, ColorRole::Text).part("probability").anchor(Anchor::Middle).bold(true));
            }
        }
    }

    let mut height = plot_height;
    if input.curves.len() > 1 {
        let mut cursor = f.left;
        let mut row = 0.0;
        for (k, curve) in input.curves.iter().enumerate() {
            let item_width = 30.0 + text_width(&curve.name, FONT) + 18.0;
            if cursor + item_width > width - 8.0 && cursor > f.left {
                row += 1.0;
                cursor = f.left;
            }
            let ly = plot_height + 8.0 + row * 20.0;
            let color = if k == 0 { ColorRole::Box } else { SERIES[k % SERIES.len()] };
            shapes.push(Shape::line(cursor, ly, cursor + 22.0, ly, color, 2.0).part("legend"));
            shapes.push(Shape::text(cursor + 28.0, ly + 4.0, curve.name.clone(), ColorRole::Text).anchor(Anchor::Start));
            cursor += item_width;
        }
        height = plot_height + 20.0 + (row + 1.0) * 20.0;
    }
    Drawing { width, height, label: input.label.clone(), font_size: FONT, shapes }
}
