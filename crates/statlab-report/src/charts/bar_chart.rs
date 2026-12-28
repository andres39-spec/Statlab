//! Bar charts (`src/charts/barChart.ts`): a bar per category on a baseline at zero, or a group of
//! bars per category, side by side (clustered) or stacked, each group's bars in a color of their own
//! with a legend under the plot. Values can be written on the bars. Long category names are written
//! upward.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, frame, max_of, text_width};
use super::shapes::{Anchor, ColorRole, Drawing, Kind, Shape};
use statlab_data::js;

#[derive(Clone, Debug)]
pub struct BarSeries {
    pub name: String,
    pub color: ColorRole,
}

pub struct BarChartInput {
    pub title: String,
    pub subtitle: Option<String>,
    /// What the chart shows, for screen readers.
    pub label: String,
    /// The category variable along the axis.
    pub x_title: Option<String>,
    pub y_title: String,
    pub categories: Vec<String>,
    /// The bars within each category, with a legend; None for one bar per category.
    pub series: Option<Vec<BarSeries>>,
    /// The legend's heading, such as the second category variable's name.
    pub legend_title: Option<String>,
    pub stacked: bool,
    /// Each bar's height by category and series; None draws no bar.
    pub values: Vec<Vec<Option<f64>>>,
    /// Each bar's tooltip.
    pub tips: Vec<Vec<String>>,
    /// Text written on each bar, or None to write none.
    pub texts: Option<Vec<Vec<Option<String>>>>,
    /// Whole-number steps on the axis, as for counts.
    pub integer: bool,
    pub decimal: Decimal,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 380.0;
const FONT: f64 = 12.0;
/// The most room long category names take under the axis.
const LABEL_ROOM: f64 = 130.0;
/// The surface gap between adjacent bars and stacked segments.
const GAP: f64 = 2.0;

/// Whether a shape is an x-axis tick label with no text, which upward names replace.
pub(crate) fn is_empty_x_tick(shape: &Shape) -> bool {
    matches!(&shape.kind, Kind::Text { text, .. } if text.is_empty()) && shape.is_part("x-tick")
}

/// Swatches and names side by side under the plot, wrapping before `right`; returns the shapes and the height used.
fn legend(title: Option<&str>, series: &[BarSeries], left: f64, right: f64, top: f64) -> (Vec<Shape>, f64) {
    let mut shapes = Vec::new();
    let mut cursor = left;
    let mut row = 0.0;
    let mut place = |width: f64, cursor: &mut f64| {
        if *cursor + width > right && *cursor > left {
            row += 1.0;
            *cursor = left;
        }
        top + 8.0 + row * 20.0
    };
    if let Some(title) = title.filter(|title| !title.is_empty()) {
        let width = text_width(title, FONT) + 14.0;
        let y = place(width, &mut cursor);
        shapes.push(
            Shape::text(cursor, y + FONT * 0.35, clip(title, right - left, FONT), ColorRole::Text)
                .part("legend-title")
                .anchor(Anchor::Start)
                .bold(true),
        );
        cursor += width;
    }
    for entry in series {
        let name = clip(&entry.name, 200.0, FONT);
        let width = 18.0 + text_width(&name, FONT) + 18.0;
        let y = place(width, &mut cursor);
        shapes.push(Shape::rect(cursor, y - 5.0, 10.0, 10.0, Some(entry.color), entry.color, 0.0).part("legend"));
        shapes.push(Shape::text(cursor + 15.0, y + FONT * 0.35, name, ColorRole::Text).anchor(Anchor::Start));
        cursor += width;
    }
    let height = (row + 1.0) * 20.0 + 6.0;
    (shapes, height)
}

pub fn bar_chart_drawing(input: &BarChartInput) -> Drawing {
    let small = FONT * 0.92;
    let count = js::max(1.0, input.categories.len() as f64);
    let k = input.series.as_ref().map_or(1, |series| series.len());

    // The axis runs from the lowest to the highest bar (or stack), always through zero.
    let mut lo = 0.0;
    let mut hi = 0.0;
    for row in &input.values {
        if input.stacked {
            lo = js::min(lo, row.iter().fold(0.0, |sum, v| sum + js::min(0.0, v.unwrap_or(0.0))));
            hi = js::max(hi, row.iter().fold(0.0, |sum, v| sum + js::max(0.0, v.unwrap_or(0.0))));
        } else {
            for v in row.iter().flatten() {
                (lo, hi) = (js::min(lo, *v), js::max(hi, *v));
            }
        }
    }

    // Write the names upward when one of them does not fit across its band.
    let band = (WIDTH - 80.0) / count;
    let upward = input.categories.iter().any(|name| text_width(name, small) > band - 6.0);
    let longest = max_of(0.0, input.categories.iter().map(|name| text_width(name, small)));
    let bottom_room = if upward { js::min(LABEL_ROOM, longest) + 4.0 - small * 1.05 } else { 0.0 };
    let mut options = FrameOptions::new(
        WIDTH,
        HEIGHT + bottom_room,
        FONT,
        AxisSpec::Band { labels: input.categories.iter().map(|name| if upward { String::new() } else { name.clone() }).collect() },
        // Room above the bars (and below negative ones) for the values written on them.
        AxisSpec::Linear { lo, hi, pad: Some(if input.texts.is_some() { 0.09 } else { 0.04 }), zero: true, integer: input.integer },
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.subtitle = input.subtitle.clone();
    options.x_title = input.x_title.clone();
    options.y_title = Some(input.y_title.clone());
    options.bottom_room = Some(bottom_room);
    let f = frame(&options);
    let mut shapes: Vec<Shape> = f.shapes.iter().filter(|shape| !is_empty_x_tick(shape)).cloned().collect();
    if upward {
        for (c, name) in input.categories.iter().enumerate() {
            shapes.push(
                Shape::text(f.x(c as f64) + small * 0.35, f.bottom + 6.0, clip(name, LABEL_ROOM, small), ColorRole::Muted)
                    .part("x-tick")
                    .anchor(Anchor::End)
                    .size(small)
                    .rotate(-90.0),
            );
        }
    }
    let zero = f.y(0.0);
    if lo < 0.0 {
        shapes.push(Shape::line(f.left, zero, f.right, zero, ColorRole::Muted, 1.0).part("zero"));
    }

    let style = |j: usize| -> (ColorRole, ColorRole, f64) {
        match &input.series {
            Some(series) => (series[j].color, series[j].color, 0.0),
            None => (ColorRole::BoxFill, ColorRole::Box, 1.0),
        }
    };
    let above = |shapes: &mut Vec<Shape>, text: &str, x: f64, value: f64, width: f64| {
        if text_width(text, small) > width + 8.0 {
            return;
        }
        let y = if value >= 0.0 { f.y(value) - 4.0 } else { f.y(value) + small + 2.0 };
        shapes.push(Shape::text(x, y, text, ColorRole::Text).part("bar-value").anchor(Anchor::Middle).size(small));
    };
    let text_of = |c: usize, j: usize| -> Option<String> {
        input.texts.as_ref().and_then(|texts| texts[c].get(j).cloned().flatten()).filter(|text| !text.is_empty())
    };

    for (c, row) in input.values.iter().enumerate() {
        let center = f.x(c as f64);
        if input.stacked {
            let w = f.x_band * 0.62;
            let mut up = 0.0;
            let mut down = 0.0;
            for (j, value) in row.iter().enumerate() {
                let Some(value) = *value else { continue };
                if value == 0.0 {
                    continue;
                }
                let from = if value > 0.0 { up } else { down };
                let to = from + value;
                if value > 0.0 {
                    up = to;
                } else {
                    down = to;
                }
                let (y_top, y_bottom) = (f.y(js::max(from, to)), f.y(js::min(from, to)));
                // A gap of the surface between segments: each gives up a pixel at either end.
                let h = js::max(0.5, y_bottom - y_top - if k > 1 { GAP } else { 0.0 });
                let y = y_top + if k > 1 { GAP / 2.0 } else { 0.0 };
                let (fill, color, width) = style(j);
                shapes.push(Shape::rect(center - w / 2.0, y, w, h, Some(fill), color, width).part("bar").tip(input.tips[c][j].clone()));
                let Some(text) = text_of(c, j) else { continue };
                if k == 1 {
                    above(&mut shapes, &text, center, to, w);
                } else if h >= small + 3.0 && text_width(&text, small) <= w - 4.0 {
                    shapes.push(
                        Shape::text(center, y + h / 2.0 + small * 0.35, text, ColorRole::Paper)
                            .part("bar-value")
                            .anchor(Anchor::Middle)
                            .size(small)
                            .bold(true),
                    );
                }
            }
        } else {
            let group = f.x_band * 0.82;
            let w = group / k as f64;
            for (j, value) in row.iter().enumerate() {
                let Some(value) = *value else { continue };
                let x = center - group / 2.0 + j as f64 * w;
                let (y_top, y_bottom) = if value >= 0.0 { (f.y(value), zero) } else { (zero, f.y(value)) };
                let inset = if k > 1 { GAP / 2.0 } else { 0.0 };
                let (fill, color, width) = style(j);
                shapes.push(
                    Shape::rect(x + inset, y_top, w - 2.0 * inset, js::max(0.0, y_bottom - y_top), Some(fill), color, width)
                        .part("bar")
                        .tip(input.tips[c][j].clone()),
                );
                if let Some(text) = text_of(c, j) {
                    above(&mut shapes, &text, x + w / 2.0, value, w);
                }
            }
        }
    }

    let mut height = HEIGHT + bottom_room;
    if let Some(series) = &input.series {
        let (key, key_height) = legend(input.legend_title.as_deref(), series, f.left, WIDTH - 8.0, height - 2.0);
        shapes.extend(key);
        height += key_height;
    }
    Drawing { width: WIDTH, height, label: input.label.clone(), font_size: FONT, shapes }
}
