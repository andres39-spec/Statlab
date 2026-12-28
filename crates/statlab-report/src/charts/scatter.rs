//! Points on two numeric axes (`src/charts/scatter.ts`): the scatterplot (with least-squares lines
//! or connecting lines) and the bubble plot (each point a circle whose area is proportional to a
//! third value). Groups get a color and a symbol each, named in a legend under the plot.

use super::axes::{AxisSpec, Decimal, FrameOptions, frame, max_of, min_of, nice_ticks, text_width};
use super::geometry::{Box, clip_line};
use super::shapes::{Anchor, ColorRole, Drawing, Point, SERIES, Shape};
use super::thin::{self, Dot};
use statlab_data::js;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerSymbol {
    Circle,
    Square,
    Triangle,
    Diamond,
}

pub const SYMBOLS: [MarkerSymbol; 4] = [MarkerSymbol::Circle, MarkerSymbol::Square, MarkerSymbol::Triangle, MarkerSymbol::Diamond];

/// Group i's color and symbol: four colors with circles, then the same with squares, and so on.
pub fn group_style(i: usize) -> (ColorRole, MarkerSymbol) {
    (SERIES[i % SERIES.len()], SYMBOLS[(i / SERIES.len()) % SYMBOLS.len()])
}

/// A marker of radius r at (x, y): what it surely hides and what it can reach, for `thin::seen`.
pub fn marker_dot(symbol: MarkerSymbol, x: f64, y: f64, r: f64) -> Dot {
    let (covers, reach) = match symbol {
        MarkerSymbol::Circle => (r, r),
        MarkerSymbol::Square => (0.88 * r, 1.3 * r),
        MarkerSymbol::Triangle => (0.6 * r, 1.5 * r),
        MarkerSymbol::Diamond => (0.84 * r, 1.25 * r),
    };
    Dot { x, y, covers, reach }
}

/// A point drawn as a symbol of about radius r.
pub fn marker(symbol: MarkerSymbol, cx: f64, cy: f64, r: f64, color: ColorRole, tip: Option<String>, part: &str) -> Shape {
    let shape = match symbol {
        MarkerSymbol::Circle => Shape::circle(cx, cy, r, Some(color), ColorRole::Paper, 0.6),
        MarkerSymbol::Square => {
            let h = r * 0.88;
            Shape::polygon(vec![[cx - h, cy - h], [cx + h, cy - h], [cx + h, cy + h], [cx - h, cy + h]], color, ColorRole::Paper, 0.6)
        }
        MarkerSymbol::Triangle => {
            let h = r * 1.15;
            Shape::polygon(vec![[cx, cy - h], [cx + h, cy + h * 0.75], [cx - h, cy + h * 0.75]], color, ColorRole::Paper, 0.6)
        }
        MarkerSymbol::Diamond => {
            let h = r * 1.2;
            Shape::polygon(vec![[cx, cy - h], [cx + h, cy], [cx, cy + h], [cx - h, cy]], color, ColorRole::Paper, 0.6)
        }
    };
    shape.part(part).maybe_tip(tip.filter(|tip| !tip.is_empty()))
}

pub struct LegendEntry {
    pub name: String,
    pub color: ColorRole,
    pub symbol: MarkerSymbol,
}

/// Legend entries side by side from x = left, wrapping before `right`; returns the shapes and the height used.
pub fn legend_shapes(entries: &[LegendEntry], left: f64, right: f64, top: f64, size: f64) -> (Vec<Shape>, f64) {
    let mut shapes = Vec::new();
    let mut cursor = left;
    let mut row = 0.0;
    for entry in entries {
        let item_width = 18.0 + text_width(&entry.name, size) + 18.0;
        if cursor + item_width > right && cursor > left {
            row += 1.0;
            cursor = left;
        }
        let y = top + 8.0 + row * 20.0;
        shapes.push(marker(entry.symbol, cursor + 6.0, y, 4.5, entry.color, None, "legend"));
        shapes.push(Shape::text(cursor + 16.0, y + size * 0.35, entry.name.clone(), ColorRole::Text).anchor(Anchor::Start));
        cursor += item_width;
    }
    let height = if entries.is_empty() { 0.0 } else { (row + 1.0) * 20.0 + 6.0 };
    (shapes, height)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub intercept: f64,
    pub slope: f64,
}

pub struct ScatterSeries<'a> {
    /// The group's name for the legend; None when the graph has one series.
    pub name: Option<String>,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    /// Bubble sizes (0 or more), for a bubble plot.
    pub sizes: Option<Vec<f64>>,
    /// Text beside each point, such as a bubble's name.
    pub labels: Option<Vec<Option<String>>>,
    pub tip: &'a dyn Fn(usize) -> String,
    /// The least-squares line, drawn over the series' own x range, with its tooltip.
    pub line: Option<(Fit, String)>,
    /// Join the points from the smallest x to the largest.
    pub connect: bool,
}

pub struct Bubbles<'a> {
    pub name: String,
    pub format: &'a dyn Fn(f64) -> String,
}

pub struct ScatterInput<'a> {
    pub title: String,
    pub subtitle: Option<String>,
    pub x_title: String,
    pub y_title: String,
    pub label: String,
    pub series: Vec<ScatterSeries<'a>>,
    pub decimal: Decimal,
    /// For a bubble plot: the size variable's name and how to write a size, for the size key.
    pub bubbles: Option<Bubbles<'a>>,
}

const FONT: f64 = 12.0;
const POINT: f64 = 3.6;
const BUBBLE: f64 = 26.0;

/// Two or three round sizes for the bubble key, the largest at or below the largest bubble.
pub fn key_sizes(largest: f64) -> Vec<f64> {
    if largest.partial_cmp(&0.0) != Some(Ordering::Greater) {
        return Vec::new();
    }
    let ticks = nice_ticks(0.0, largest, 4.0, false).ticks;
    let fit: Vec<f64> = ticks.into_iter().filter(|tick| *tick > 0.0 && *tick <= largest * (1.0 + 1e-9)).collect();
    if fit.is_empty() {
        return vec![largest];
    }
    let top = fit[fit.len() - 1];
    let mut sizes: Vec<f64> = Vec::new();
    for size in [top, fit[(fit.len() - 1) / 2], fit[0]] {
        if !sizes.contains(&size) {
            sizes.push(size);
        }
    }
    sizes.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
    sizes
}

/// A JavaScript comparator's result as an ordering: NaN and 0 are equal.
fn order(value: f64) -> Ordering {
    if value < 0.0 {
        Ordering::Less
    } else if value > 0.0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

pub fn scatter_drawing(input: &ScatterInput) -> Drawing {
    let width = 640.0;
    let plot_height = 420.0;
    let xs: Vec<f64> = input.series.iter().flat_map(|s| s.x.iter().copied()).collect();
    let ys: Vec<f64> = input.series.iter().flat_map(|s| s.y.iter().copied()).collect();
    let bubble = input.bubbles.is_some();
    let largest = if bubble { max_of(0.0, input.series.iter().flat_map(|s| s.sizes.iter().flatten().copied())) } else { 0.0 };
    let sizes = key_sizes(largest);
    let key_width = match &input.bubbles {
        Some(bubbles) => max_of(
            js::max(80.0, text_width(&bubbles.name, FONT * 0.92) + 16.0),
            sizes.iter().map(|s| 2.0 * BUBBLE * (s / largest).sqrt() + 14.0 + text_width(&(bubbles.format)(*s), FONT * 0.92)),
        ),
        None => 0.0,
    };
    let mut options = FrameOptions::new(
        width,
        plot_height,
        FONT,
        AxisSpec::linear(
            min_of(f64::INFINITY, xs.iter().copied()),
            max_of(f64::NEG_INFINITY, xs.iter().copied()),
            if bubble { 0.1 } else { 0.05 },
        ),
        AxisSpec::linear(
            min_of(f64::INFINITY, ys.iter().copied()),
            max_of(f64::NEG_INFINITY, ys.iter().copied()),
            if bubble { 0.1 } else { 0.06 },
        ),
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.subtitle = input.subtitle.clone();
    options.x_title = Some(input.x_title.clone());
    options.y_title = Some(input.y_title.clone());
    options.right_room = if bubble { Some(key_width + 16.0) } else { None };
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    let area = Box { left: f.left, right: f.right, top: f.top, bottom: f.bottom };
    let grouped = input.series.len() > 1 || input.series.first().is_none_or(|s| s.name.is_some());

    for (k, series) in input.series.iter().enumerate() {
        let color = if grouped { group_style(k).0 } else { ColorRole::Point };
        if series.connect && series.x.len() > 1 {
            let mut indices: Vec<usize> = (0..series.x.len()).collect();
            indices.sort_by(|a, b| {
                let d = series.x[*a] - series.x[*b];
                if d != 0.0 && !d.is_nan() { order(d) } else { a.cmp(b) }
            });
            let points: Vec<Point> =
                indices.iter().map(|i| [f.x(series.x[*i]), f.y(series.y.get(*i).copied().unwrap_or(f64::NAN))]).collect();
            shapes.push(Shape::path(points, if grouped { color } else { ColorRole::Box }, 1.5).part("connect"));
        }
        if let Some((line, tip)) = &series.line
            && series.x.len() > 1
        {
            let lo = min_of(f64::INFINITY, series.x.iter().copied());
            let hi = max_of(f64::NEG_INFINITY, series.x.iter().copied());
            let segment =
                clip_line([f.x(lo), f.y(line.intercept + line.slope * lo)], [f.x(hi), f.y(line.intercept + line.slope * hi)], &area);
            if let Some(([x1, y1], [x2, y2])) = segment {
                shapes.push(Shape::line(x1, y1, x2, y2, if grouped { color } else { ColorRole::Curve }, 2.0).part("fit").tip(tip.clone()));
            }
        }
    }

    if let Some(bubbles) = &input.bubbles {
        // Largest bubbles first, so smaller ones stay on top and visible.
        struct Item<'s, 'a> {
            series: &'s ScatterSeries<'a>,
            k: usize,
            i: usize,
            x: f64,
            y: f64,
            size: f64,
        }
        let mut all: Vec<Item> = Vec::new();
        for (k, series) in input.series.iter().enumerate() {
            for (i, x) in series.x.iter().enumerate() {
                let size = series.sizes.as_ref().and_then(|sizes| sizes.get(i)).copied().unwrap_or(0.0);
                all.push(Item { series, k, i, x: *x, y: series.y.get(i).copied().unwrap_or(f64::NAN), size });
            }
        }
        all.sort_by(|a, b| order(b.size - a.size));
        let radius = |size: f64| js::max(if largest > 0.0 { BUBBLE * (size / largest).sqrt() } else { 0.0 }, 1.5);
        let dots: Vec<Dot> = all
            .iter()
            .map(|item| {
                let r = radius(item.size);
                Dot { x: f.x(item.x), y: f.y(item.y), covers: if grouped { 0.0 } else { r }, reach: r + 0.6 }
            })
            .collect();
        for one in thin::seen(&dots, width, plot_height) {
            let item = &all[one.dot];
            let color = if grouped { group_style(item.k).0 } else { ColorRole::Box };
            let mut shape = Shape::circle(
                f.x(item.x),
                f.y(item.y),
                radius(item.size),
                if grouped { None } else { Some(ColorRole::BoxFill) },
                color,
                if grouped { 1.8 } else { 1.2 },
            )
            .part("bubble")
            .tip((item.series.tip)(item.i));
            for &other in &one.stands_for {
                shape = shape.stands_for(all[other].k, [(all[other].i, dots[other].x, dots[other].y)]);
            }
            shapes.push(shape);
        }
        // Labels after every bubble, so no bubble hides one.
        for item in &all {
            let label = item.series.labels.as_ref().and_then(|labels| labels.get(item.i)).cloned().flatten();
            if let Some(label) = label.filter(|label| !label.is_empty()) {
                shapes.push(
                    Shape::text(f.x(item.x) + radius(item.size) + 3.0, f.y(item.y) + FONT * 0.32, label, ColorRole::Text)
                        .part("bubble-label")
                        .anchor(Anchor::Start)
                        .size(FONT * 0.85),
                );
            }
        }
        // The size key: reference bubbles with their sizes, right of the plot.
        let key_left = f.right + 16.0;
        shapes.push(
            Shape::text(key_left, f.top + 4.0, bubbles.name.clone(), ColorRole::Text)
                .part("size-key")
                .anchor(Anchor::Start)
                .bold(true)
                .size(FONT * 0.92),
        );
        let mut cursor = f.top + 16.0;
        for value in &sizes {
            let r = BUBBLE * (value / largest).sqrt();
            let cy = cursor + r;
            shapes.push(Shape::circle(key_left + BUBBLE, cy, r, None, ColorRole::Muted, 1.0).part("size-key"));
            shapes.push(
                Shape::text(key_left + 2.0 * BUBBLE + 8.0, cy + FONT * 0.32, (bubbles.format)(*value), ColorRole::Muted)
                    .anchor(Anchor::Start)
                    .size(FONT * 0.92),
            );
            cursor = cy + r + 8.0;
        }
    } else {
        let style = |k: usize| if grouped { group_style(k) } else { (ColorRole::Point, MarkerSymbol::Circle) };
        let points: Vec<(usize, usize)> =
            input.series.iter().enumerate().flat_map(|(k, series)| (0..series.x.len()).map(move |i| (k, i))).collect();
        let dots: Vec<Dot> = points
            .iter()
            .map(|&(k, i)| {
                let series = &input.series[k];
                marker_dot(style(k).1, f.x(series.x[i]), f.y(series.y.get(i).copied().unwrap_or(f64::NAN)), POINT)
            })
            .collect();
        for one in thin::seen(&dots, width, plot_height) {
            let (k, i) = points[one.dot];
            let (color, symbol) = style(k);
            let Dot { x, y, .. } = dots[one.dot];
            let mut shape = marker(symbol, x, y, POINT, color, Some((input.series[k].tip)(i)), "point");
            for &other in &one.stands_for {
                shape = shape.stands_for(points[other].0, [(points[other].1, dots[other].x, dots[other].y)]);
            }
            shapes.push(shape);
        }
    }

    let mut height = plot_height;
    if grouped {
        // Bubbles are circles whatever the group; their color tells groups apart.
        let entries: Vec<LegendEntry> = input
            .series
            .iter()
            .enumerate()
            .map(|(k, series)| {
                let (color, symbol) = group_style(k);
                LegendEntry {
                    name: series.name.clone().unwrap_or_default(),
                    color,
                    symbol: if bubble { MarkerSymbol::Circle } else { symbol },
                }
            })
            .collect();
        let (legend, legend_height) = legend_shapes(&entries, f.left, width - 8.0, plot_height + 2.0, FONT);
        shapes.extend(legend);
        height += legend_height + 6.0;
    }
    Drawing { width, height, label: input.label.clone(), font_size: FONT, shapes }
}
