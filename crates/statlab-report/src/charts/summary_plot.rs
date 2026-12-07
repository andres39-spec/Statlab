//! A five-number summary drawn as a box (`src/charts/summaryPlot.ts`): box from Q1 to Q3 with the
//! median, whiskers to the minimum and maximum, and the mean as a diamond.

use super::axes::{Decimal, nice_ticks, replace_first};
use super::shapes::{Anchor, ChartPalette, ColorRole, Drawing, Shape, drawing_to_svg};
use statlab_data::js;

/// `Number(value.toFixed(2))`.
fn round(value: f64) -> f64 {
    js::number(&js::to_fixed(value, 2))
}

#[derive(Clone, Copy, Debug)]
pub struct FiveNumbers {
    pub min: Option<f64>,
    pub q1: Option<f64>,
    pub median: Option<f64>,
    pub q3: Option<f64>,
    pub max: Option<f64>,
    pub mean: Option<f64>,
}

const WIDTH: f64 = 400.0;
const HEIGHT: f64 = 92.0;
const SIDE: f64 = 16.0;
const BOX_Y: f64 = 30.0;
const BOX_H: f64 = 22.0;
const AXIS_Y: f64 = 66.0;

/// Round tick values from at or below `lo` to at or above `hi`, about five of them, and the decimals they need.
pub fn axis_ticks(lo: f64, hi: f64) -> (Vec<f64>, usize) {
    let ticks = nice_ticks(lo, hi, 5.0, false);
    (ticks.ticks, ticks.decimals)
}

/// The plot for one variable as shapes, or None when a statistic is missing (an empty column).
pub fn summary_plot_drawing(stats: &FiveNumbers, name: &str, label: &str, decimal: Decimal) -> Option<Drawing> {
    let (Some(min), Some(q1), Some(median), Some(q3), Some(max), Some(mean)) =
        (stats.min, stats.q1, stats.median, stats.q3, stats.max, stats.mean)
    else {
        return None;
    };
    let (ticks, decimals) = axis_ticks(min, max);
    let lo = ticks[0];
    let hi = ticks[ticks.len() - 1];
    let x = |value: f64| round(SIDE + ((value - lo) / (hi - lo)) * (WIDTH - 2.0 * SIDE));
    let mid = BOX_Y + BOX_H / 2.0;
    let tick_text = |value: f64| {
        let text = js::to_fixed(value, decimals);
        if decimal == Decimal::Comma { replace_first(&text, ".", ",") } else { text }
    };
    let mx = x(mean);
    let mut shapes = vec![
        Shape::text(SIDE, 16.0, name, ColorRole::Text).bold(true),
        Shape::line(SIDE, AXIS_Y, WIDTH - SIDE, AXIS_Y, ColorRole::Axis, 1.0),
    ];
    for tick in &ticks {
        shapes.push(Shape::line(x(*tick), AXIS_Y, x(*tick), AXIS_Y + 4.0, ColorRole::Axis, 1.0));
        shapes.push(Shape::text(x(*tick), AXIS_Y + 17.0, tick_text(*tick), ColorRole::Muted).part("tick").anchor(Anchor::Middle));
    }
    shapes.push(Shape::line(x(min), mid, x(q1), mid, ColorRole::Box, 1.5).part("whisker"));
    shapes.push(Shape::line(x(q3), mid, x(max), mid, ColorRole::Box, 1.5).part("whisker"));
    for v in [min, max] {
        shapes.push(Shape::line(x(v), mid - 6.0, x(v), mid + 6.0, ColorRole::Box, 1.5));
    }
    shapes.push(Shape::rect(x(q1), BOX_Y, round(x(q3) - x(q1)), BOX_H, Some(ColorRole::BoxFill), ColorRole::Box, 1.5).part("box"));
    shapes.push(Shape::line(x(median), BOX_Y, x(median), BOX_Y + BOX_H, ColorRole::Box, 2.5).part("median"));
    shapes.push(
        Shape::polygon(
            vec![[mx, mid - 6.0], [round(mx + 6.0), mid], [mx, mid + 6.0], [round(mx - 6.0), mid]],
            ColorRole::Mean,
            ColorRole::Paper,
            1.0,
        )
        .part("mean"),
    );
    Some(Drawing { width: WIDTH, height: HEIGHT, label: label.to_owned(), font_size: 13.0, shapes })
}

/// The plot for one variable as SVG, or None when a statistic is missing.
pub fn summary_plot(stats: &FiveNumbers, name: &str, label: &str, decimal: Decimal, palette: &ChartPalette) -> Option<String> {
    summary_plot_drawing(stats, name, label, decimal).map(|drawing| drawing_to_svg(&drawing, palette))
}
