//! A matrix plot (`src/charts/matrixPlot.ts`): a scatterplot of every pair of variables in a grid.
//! Row i plots variable i up the side against each column's variable along the bottom; every panel
//! in a row shares its vertical scale and every panel in a column its horizontal one, so a point can
//! be followed across the grid. The diagonal names the variables. Ticks run along the bottom and the
//! left of the grid.

use super::axes::{Decimal, clip, format_tick, max_of, min_of, nice_ticks, text_width};
use super::geometry::{Box, clip_line};
use super::scatter::{Fit, LegendEntry, MarkerSymbol, group_style, legend_shapes, marker, marker_dot};
use super::shapes::{Anchor, ColorRole, Drawing, Shape};
use super::thin::{self, Dot};
use statlab_data::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixLayout {
    Full,
    Lower,
}

/// A panel's least-squares lines, one per group (None for a group without one).
pub type PanelFits = Vec<Option<Fit>>;

pub struct MatrixInput<'a> {
    pub title: String,
    pub label: String,
    pub names: Vec<String>,
    /// Each variable's values, row by row (None for missing).
    pub values: Vec<Vec<Option<f64>>>,
    /// Each row's group, and the groups' names; None without groups.
    pub groups: Option<Vec<usize>>,
    pub group_names: Vec<String>,
    pub layout: MatrixLayout,
    /// Least-squares lines of row variable i on column variable j, one per group; None for none.
    pub lines: Option<Vec<Vec<Option<PanelFits>>>>,
    /// What a point shows: its row in the data, with the two values.
    pub tip: &'a dyn Fn(usize, usize, usize) -> String,
    pub decimal: Decimal,
}

const FONT: f64 = 12.0;
const SMALL: f64 = FONT * 0.85;

struct Scale {
    lo: f64,
    hi: f64,
    ticks: Vec<f64>,
    decimals: usize,
}

/// A variable's scale: round ticks covering its values, and the range drawn.
fn scale(values: &[Option<f64>]) -> Scale {
    let present: Vec<f64> = values.iter().flatten().copied().collect();
    let mut lo = if present.is_empty() { 0.0 } else { min_of(f64::INFINITY, present.iter().copied()) };
    let mut hi = if present.is_empty() { 1.0 } else { max_of(f64::NEG_INFINITY, present.iter().copied()) };
    if hi == lo {
        (lo, hi) = if lo == 0.0 { (-1.0, 1.0) } else { (lo - lo.abs() * 0.1, hi + hi.abs() * 0.1) };
    }
    let pad = (hi - lo) * 0.07;
    let ticks = nice_ticks(lo, hi, 3.0, false);
    Scale {
        lo: lo - pad,
        hi: hi + pad,
        ticks: ticks.ticks.into_iter().filter(|t| *t >= lo - pad && *t <= hi + pad).collect(),
        decimals: ticks.decimals,
    }
}

pub fn matrix_drawing(input: &MatrixInput) -> Drawing {
    let k = input.names.len();
    let scales: Vec<Scale> = input.values.iter().map(|values| scale(values)).collect();
    let lower = input.layout == MatrixLayout::Lower;
    let shown = |i: usize, j: usize| i != j && (!lower || i > j);
    // Ticks for the rows and columns that hold panels.
    let row_has_panels = |i: usize| (0..k).any(|j| shown(i, j));
    let col_has_panels = |j: usize| (0..k).any(|i| shown(i, j));
    let y_label_width =
        max_of(
            0.0,
            scales.iter().enumerate().filter(|(i, _)| row_has_panels(*i)).flat_map(|(_, s)| {
                s.ticks.iter().map(|t| text_width(&format_tick(*t, s.decimals, input.decimal), SMALL)).collect::<Vec<_>>()
            }),
        );
    let left = js::round(y_label_width + 14.0);
    let top = js::round(FONT * 2.6);
    let cell = js::max(64.0, js::min(150.0, ((900.0 - left - 16.0) / k as f64).floor()));
    let grid_size = cell * k as f64;
    let width = left + grid_size + 16.0;
    let grid_bottom = top + grid_size;
    let mut shapes = vec![
        Shape::text(width / 2.0, FONT * 1.3, clip(&input.title, width - 8.0, FONT), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true),
    ];
    let pad = 3.0;
    let px =
        |j: usize, value: f64| left + j as f64 * cell + pad + ((value - scales[j].lo) / (scales[j].hi - scales[j].lo)) * (cell - 2.0 * pad);
    let py = |i: usize, value: f64| {
        top + (i + 1) as f64 * cell - pad - ((value - scales[i].lo) / (scales[i].hi - scales[i].lo)) * (cell - 2.0 * pad)
    };
    let groups = input.groups.as_deref();
    let style = |row: usize| groups.map_or((ColorRole::Point, MarkerSymbol::Circle), |groups| group_style(groups[row]));
    let (mut points, mut dots): (Vec<(usize, usize, usize)>, Vec<Dot>) = Default::default();

    for i in 0..k {
        for j in 0..k {
            let x0 = left + j as f64 * cell;
            let y0 = top + i as f64 * cell;
            if i == j {
                shapes.push(Shape::rect(x0, y0, cell, cell, None, ColorRole::Axis, 1.0).part("diagonal"));
                shapes.push(
                    Shape::text(x0 + cell / 2.0, y0 + cell / 2.0 + FONT * 0.35, clip(&input.names[i], cell - 8.0, FONT), ColorRole::Text)
                        .part("name")
                        .anchor(Anchor::Middle)
                        .bold(true),
                );
                continue;
            }
            if !shown(i, j) {
                continue;
            }
            shapes.push(Shape::rect(x0, y0, cell, cell, None, ColorRole::Axis, 1.0).part("panel"));
            let area = Box { left: x0 + 1.0, right: x0 + cell - 1.0, top: y0 + 1.0, bottom: y0 + cell - 1.0 };
            let fits = input.lines.as_ref().and_then(|lines| lines.get(i)).and_then(|row| row.get(j)).and_then(|fits| fits.as_ref());
            if let Some(fits) = fits {
                for (g, fit) in fits.iter().enumerate() {
                    let Some(fit) = fit else { continue };
                    // Over the group's own x values in this panel.
                    let xs: Vec<f64> = input.values[j]
                        .iter()
                        .enumerate()
                        .filter(|(row, x)| {
                            x.is_some()
                                && input.values[i].get(*row).copied().flatten().is_some()
                                && groups.is_none_or(|groups| groups.get(*row) == Some(&g))
                        })
                        .filter_map(|(_, x)| *x)
                        .collect();
                    if xs.len() < 2 {
                        continue;
                    }
                    let a = min_of(f64::INFINITY, xs.iter().copied());
                    let b = max_of(f64::NEG_INFINITY, xs.iter().copied());
                    let Some(segment) = clip_line(
                        [px(j, a), py(i, fit.intercept + fit.slope * a)],
                        [px(j, b), py(i, fit.intercept + fit.slope * b)],
                        &area,
                    ) else {
                        continue;
                    };
                    let color = if groups.is_some() { group_style(g).0 } else { ColorRole::Curve };
                    shapes.push(Shape::line(segment.0[0], segment.0[1], segment.1[0], segment.1[1], color, 1.5).part("fit"));
                }
            }
            for (row, y) in input.values[i].iter().enumerate() {
                let x = input.values[j].get(row).copied().flatten();
                let (Some(x), Some(y)) = (x, y) else { continue };
                points.push((i, j, row));
                dots.push(marker_dot(style(row).1, px(j, x), py(i, *y), 2.4));
            }
        }
    }
    // The points of every panel after all the panels' frames and lines, which none overlaps.
    for one in thin::seen(&dots, width, grid_bottom) {
        let (i, j, row) = points[one.dot];
        let (color, symbol) = style(row);
        let at = one.stands_for.iter().map(|&other| (points[other].2, dots[other].x, dots[other].y));
        let shape = marker(symbol, dots[one.dot].x, dots[one.dot].y, 2.4, color, Some((input.tip)(i, j, row)), "point");
        shapes.push(shape.stands_for(0, at));
    }

    // Ticks along the bottom of the grid for each column, and along the left for each row.
    for (j, column) in scales.iter().enumerate() {
        if !col_has_panels(j) {
            continue;
        }
        for t in &column.ticks {
            let x = px(j, *t);
            shapes.push(Shape::line(x, grid_bottom, x, grid_bottom + 3.0, ColorRole::Axis, 1.0));
            shapes.push(
                Shape::text(x, grid_bottom + 3.0 + SMALL * 1.05, format_tick(*t, column.decimals, input.decimal), ColorRole::Muted)
                    .part("x-tick")
                    .anchor(Anchor::Middle)
                    .size(SMALL),
            );
        }
    }
    for (i, row) in scales.iter().enumerate() {
        if !row_has_panels(i) {
            continue;
        }
        for t in &row.ticks {
            let y = py(i, *t);
            shapes.push(Shape::line(left - 3.0, y, left, y, ColorRole::Axis, 1.0));
            shapes.push(
                Shape::text(left - 5.0, y + SMALL * 0.35, format_tick(*t, row.decimals, input.decimal), ColorRole::Muted)
                    .part("y-tick")
                    .anchor(Anchor::End)
                    .size(SMALL),
            );
        }
    }

    let mut height = grid_bottom + js::round(SMALL * 1.9) + 6.0;
    if groups.is_some() {
        let entries: Vec<LegendEntry> = input
            .group_names
            .iter()
            .enumerate()
            .map(|(g, name)| {
                let (color, symbol) = group_style(g);
                LegendEntry { name: name.clone(), color, symbol }
            })
            .collect();
        let (legend, legend_height) = legend_shapes(&entries, left, width - 8.0, height, FONT);
        shapes.extend(legend);
        height += legend_height + 4.0;
    }
    Drawing { width, height, label: input.label.clone(), font_size: FONT, shapes }
}
