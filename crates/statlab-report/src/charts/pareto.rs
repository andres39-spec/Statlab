//! Pareto charts (`src/charts/pareto.ts`): a bar per category from the largest down, the combined
//! small categories last, and the cumulative percent as a line against a percent axis on the right
//! (the left axis runs from zero to the total, so 100% meets the top). Long category names are
//! written upward.

use super::axes::{AxisSpec, Decimal, FrameOptions, clip, format_tick, frame, max_of, text_width};
use super::bar_chart::is_empty_x_tick;
use super::shapes::{Anchor, ColorRole, Drawing, Point, Shape};
use statlab_data::js;

#[derive(Clone, Debug)]
pub struct ParetoBarInput {
    pub label: String,
    pub count: f64,
    /// The cumulative percent after this bar; None when the total is zero.
    pub cumulative: Option<f64>,
    /// The bar that combines the remaining categories.
    pub other: bool,
    pub tip: String,
    pub cumulative_tip: String,
}

pub struct ParetoInput {
    pub title: String,
    pub subtitle: Option<String>,
    pub label: String,
    pub y_title: String,
    pub percent_title: String,
    pub bars: Vec<ParetoBarInput>,
    pub total: f64,
    pub decimal: Decimal,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 380.0;
const FONT: f64 = 12.0;
/// The most room long category names take under the axis.
const LABEL_ROOM: f64 = 130.0;

/// `Number.isInteger`.
fn is_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value
}

pub fn pareto_drawing(input: &ParetoInput) -> Drawing {
    let small = FONT * 0.92;
    let count = js::max(1.0, input.bars.len() as f64);
    let percent_width = text_width("100%", small);
    let right_room = js::round(percent_width + 12.0 + FONT * 1.9);
    // Write the names upward when one of them does not fit across its bar.
    let band = (WIDTH - 70.0 - right_room) / count;
    let upward = input.bars.iter().any(|bar| text_width(&bar.label, small) > band - 6.0);
    let longest = max_of(0.0, input.bars.iter().map(|bar| text_width(&bar.label, small)));
    let bottom_room = if upward { js::min(LABEL_ROOM, longest) + 4.0 - small * 1.05 } else { 0.0 };
    let integer = input.bars.iter().all(|bar| is_integer(bar.count));
    let hi = if input.total > 0.0 { input.total } else { max_of(0.0, input.bars.iter().map(|bar| bar.count)) };
    let mut options = FrameOptions::new(
        WIDTH,
        HEIGHT + bottom_room,
        FONT,
        AxisSpec::Band { labels: input.bars.iter().map(|bar| if upward { String::new() } else { bar.label.clone() }).collect() },
        AxisSpec::Linear { lo: 0.0, hi, pad: Some(0.0), zero: true, integer },
        input.decimal,
    );
    options.title = Some(input.title.clone());
    options.subtitle = input.subtitle.clone();
    options.y_title = Some(input.y_title.clone());
    options.right_room = Some(right_room);
    options.bottom_room = Some(bottom_room);
    let f = frame(&options);
    let mut shapes: Vec<Shape> = f.shapes.iter().filter(|shape| !is_empty_x_tick(shape)).cloned().collect();
    if upward {
        for (k, bar) in input.bars.iter().enumerate() {
            shapes.push(
                Shape::text(f.x(k as f64) + small * 0.35, f.bottom + 6.0, clip(&bar.label, LABEL_ROOM, small), ColorRole::Muted)
                    .part("x-tick")
                    .anchor(Anchor::End)
                    .size(small)
                    .rotate(-90.0),
            );
        }
    }

    // The bars.
    let zero = f.y(0.0);
    for (k, bar) in input.bars.iter().enumerate() {
        let w = f.x_band * 0.82;
        let y = f.y(js::max(0.0, bar.count));
        shapes.push(
            Shape::rect(
                f.x(k as f64) - w / 2.0,
                y,
                w,
                js::max(0.0, zero - y),
                Some(if bar.other { ColorRole::Grid } else { ColorRole::BoxFill }),
                if bar.other { ColorRole::Muted } else { ColorRole::Box },
                1.0,
            )
            .part(if bar.other { "other" } else { "bar" })
            .tip(bar.tip.clone()),
        );
    }

    // The percent axis on the right, 0% at the bottom and 100% at the total.
    if input.total > 0.0 {
        shapes.push(Shape::line(f.right, f.top, f.right, f.bottom, ColorRole::Axis, 1.0).part("axis"));
        let mut percent = 0.0;
        while percent <= 100.0 {
            let y = f.y((input.total * percent) / 100.0);
            shapes.push(Shape::line(f.right, y, f.right + 4.0, y, ColorRole::Axis, 1.0));
            shapes.push(
                Shape::text(f.right + 7.0, y + small * 0.35, format!("{}%", format_tick(percent, 0, input.decimal)), ColorRole::Muted)
                    .part("percent-tick")
                    .anchor(Anchor::Start)
                    .size(small),
            );
            percent += 20.0;
        }
        shapes.push(
            Shape::text(WIDTH - FONT * 0.6, (f.top + f.bottom) / 2.0, clip(&input.percent_title, f.bottom - f.top, FONT), ColorRole::Text)
                .part("percent-title")
                .anchor(Anchor::Middle)
                .rotate(-90.0),
        );

        // The cumulative percent, at the middle of each bar.
        let points: Vec<Point> = input
            .bars
            .iter()
            .enumerate()
            .filter_map(|(k, bar)| bar.cumulative.map(|cumulative| [f.x(k as f64), f.y((input.total * cumulative) / 100.0)]))
            .collect();
        if points.len() > 1 {
            shapes.push(Shape::path(points, ColorRole::Curve, 1.6).part("cumulative"));
        }
        for (k, bar) in input.bars.iter().enumerate() {
            let Some(cumulative) = bar.cumulative else { continue };
            shapes.push(
                Shape::circle(f.x(k as f64), f.y((input.total * cumulative) / 100.0), 3.0, Some(ColorRole::Curve), ColorRole::Paper, 0.6)
                    .part("cumulative-point")
                    .tip(bar.cumulative_tip.clone()),
            );
        }
    }
    Drawing { width: WIDTH, height: HEIGHT + bottom_room, label: input.label.clone(), font_size: FONT, shapes }
}
