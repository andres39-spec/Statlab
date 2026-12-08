//! The frame most charts share (`src/charts/axes.ts`): a plot area with a horizontal and a vertical
//! axis, round tick values written the way the region writes numbers, light grid lines and axis
//! titles. Charts place their marks with the frame's x and y, which turn data values into drawing
//! coordinates.

use super::shapes::{Anchor, ColorRole, Shape};
use serde::{Deserialize, Serialize};
use statlab_data::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decimal {
    #[serde(rename = ".")]
    Point,
    #[serde(rename = ",")]
    Comma,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tick {
    /// Where the tick goes, in the axis's own units.
    pub at: f64,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AxisSpec {
    /// Numbers from lo to hi, widened by `pad` of the range on each side; `zero` starts the axis at
    /// 0, as for counts.
    Linear { lo: f64, hi: f64, pad: Option<f64>, zero: bool, integer: bool },
    /// Named groups side by side, such as the columns of a boxplot.
    Band { labels: Vec<String> },
    /// Ticks chosen by the chart, such as percents on a probability scale.
    Custom { lo: f64, hi: f64, ticks: Vec<Tick> },
}

impl AxisSpec {
    /// `{ kind: 'linear', lo, hi, pad }`.
    pub fn linear(lo: f64, hi: f64, pad: f64) -> AxisSpec {
        AxisSpec::Linear { lo, hi, pad: Some(pad), zero: false, integer: false }
    }
}

/// `FrameOptions`; text left out is `None`, and so is text that is empty (JavaScript's falsy '').
#[derive(Clone, Debug)]
pub struct FrameOptions {
    pub width: f64,
    pub height: f64,
    pub font_size: f64,
    pub title: Option<String>,
    /// A smaller line under the title, such as the fitted parameters.
    pub subtitle: Option<String>,
    pub x: AxisSpec,
    pub y: AxisSpec,
    pub x_title: Option<String>,
    pub y_title: Option<String>,
    pub decimal: Decimal,
    /// Grid lines at the vertical axis's ticks (default) or none.
    pub grid: bool,
    /// Room to keep right of the plot area, for labels at the ends of lines.
    pub right_room: Option<f64>,
    /// The least room left of the plot area, so stacked panels can share their left edge.
    pub left_room: Option<f64>,
    /// Extra room above the plot area, under the titles, such as for a legend.
    pub top_room: Option<f64>,
    /// Extra room below the horizontal axis, such as for labels written upward.
    pub bottom_room: Option<f64>,
}

impl FrameOptions {
    pub fn new(width: f64, height: f64, font_size: f64, x: AxisSpec, y: AxisSpec, decimal: Decimal) -> FrameOptions {
        FrameOptions {
            width,
            height,
            font_size,
            title: None,
            subtitle: None,
            x,
            y,
            x_title: None,
            y_title: None,
            decimal,
            grid: true,
            right_room: None,
            left_room: None,
            top_room: None,
            bottom_room: None,
        }
    }
}

/// Text that JavaScript takes as true: present and not empty.
pub fn truthy(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|text| !text.is_empty())
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub shapes: Vec<Shape>,
    x_lo: f64,
    x_hi: f64,
    y_lo: f64,
    y_hi: f64,
    /// The width of one band on a band axis, in drawing units; 0 otherwise.
    pub x_band: f64,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

impl Frame {
    /// From a value on the horizontal axis (a band's index for band axes) to a drawing x.
    pub fn x(&self, value: f64) -> f64 {
        self.left + ((value - self.x_lo) / (self.x_hi - self.x_lo)) * (self.right - self.left)
    }
    pub fn y(&self, value: f64) -> f64 {
        self.bottom - ((value - self.y_lo) / (self.y_hi - self.y_lo)) * (self.bottom - self.top)
    }
}

/// `Math.log10`, fdlibm's as V8's.
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}

/// V8's `10 ** n` where it is not fdlibm's pow (`js::pow`), measured in Node 22 for every whole n
/// from −340 to 308: one unit in the last place apart, either way, at these 33 powers.
const V8_POWERS_OF_TEN: [(i32, u64); 33] = [
    (-307, 0x0031fa182c40c60e),
    (-306, 0x0066789e3750f790),
    (-283, 0x052dbd86cd6238d9),
    (-275, 0x06d62884f31e93ff),
    (-272, 0x0775a391d56bdc87),
    (-268, 0x084a6a2b85062ab4),
    (-252, 0x0b9d53844ee47dd1),
    (-249, 0x0c3ca38f350b22df),
    (-246, 0x0cdbf7b9d9cce00e),
    (-227, 0x10ce5297287c2f45),
    (-181, 0x1a5a8e90f9908e0d),
    (-166, 0x1d779657025b6234),
    (-101, 0x2af665bf1d3e6a8c),
    (-98, 0x2b95df5ca28ef40d),
    (-86, 0x2e13e497065cd61f),
    (-67, 0x32059165a6ddda5b),
    (-57, 0x34191bc08eac9a42),
    (-23, 0x3b282db34012b252),
    (-11, 0x3da5fd7fe1796495),
    (-4, 0x3f1a36e2eb1c432c),
    (26, 0x4554adf4b7320334),
    (36, 0x476812f9cf7920e2),
    (95, 0x53a7f85de8ad5c4e),
    (96, 0x53ddf67562d8b362),
    (111, 0x56fa9cbc59b83a3e),
    (218, 0x6d3221563a9b7322),
    (223, 0x6e3baa1e332d728f),
    (242, 0x722dfe729b9ff152),
    (247, 0x7336e230d05b76cd),
    (274, 0x78d27c35704a5e68),
    (275, 0x79071b42cc5cf602),
    (290, 0x7c2485ce9e7a065e),
    (301, 0x7e6ddd4baa009303),
];

/// `10 ** power` as V8 computes it, for the powers of ten that tick steps are made of.
pub fn pow10(power: f64) -> f64 {
    if power.fract() == 0.0 && power.abs() <= 400.0 {
        let n = power as i32;
        if let Some((_, bits)) = V8_POWERS_OF_TEN.iter().find(|(at, _)| *at == n) {
            return f64::from_bits(*bits);
        }
    }
    js::pow(10.0, power)
}

/// 1, 2 or 5 times a power of ten, at least `raw`.
pub fn nice_step(raw: f64) -> f64 {
    let power = pow10(log10(raw).floor());
    let unit = raw / power;
    let e = 1e-9; // (20.05 − 20) / 5 is 0.010000000000000142, still a step of 0.01
    (if unit <= 1.0 + e {
        1.0
    } else if unit <= 2.0 + e {
        2.0
    } else if unit <= 5.0 + e {
        5.0
    } else {
        10.0
    }) * power
}

pub struct NiceTicks {
    pub ticks: Vec<f64>,
    pub step: f64,
    pub decimals: usize,
}

/// The decimals a tick step needs, as `Math.max(0, -Math.floor(Math.log10(step) + 1e-9))`.
fn decimals_for(step: f64) -> usize {
    let d = js::max(0.0, -(log10(step) + 1e-9).floor());
    if d.is_nan() { 0 } else { d as usize }
}

/// Round tick values from at or below `lo` to at or above `hi`, about `count` steps apart, and
/// the decimals they need. `integer` keeps the step at 1 or more, for counts.
pub fn nice_ticks(lo: f64, hi: f64, count: f64, integer: bool) -> NiceTicks {
    if lo.is_nan() || hi.is_nan() {
        return NiceTicks { ticks: Vec::new(), step: f64::NAN, decimals: 0 };
    }
    // A range given the wrong way round is the same range: widening it, as below, would never right it.
    if lo > hi {
        return nice_ticks(hi, lo, count, integer);
    }
    // Between 1 and 100 steps, so the ticks are always few.
    let count = js::min(js::max(count, 1.0), 100.0);
    if hi.partial_cmp(&lo) != Some(std::cmp::Ordering::Greater) {
        // At least the smallest double: a fifth of the two smallest subnormals rounds to 0.
        let half = if lo == 0.0 { 1.0 } else { js::max(lo.abs() * 0.2, 5e-324) };
        // Within the doubles, so the largest one still gets ticks.
        return nice_ticks(js::max(lo - half, -f64::MAX), js::min(hi + half, f64::MAX), count, integer);
    }
    // No finer than 2⁻⁵⁰ of the values, where counting the ticks past 2⁵³ would never end (values
    // a unit in the last place apart), nor than 1e-100, the most decimals toFixed takes.
    let finest = js::max(nice_step(js::max(lo.abs(), hi.abs()) * js::pow(2.0, -50.0)), 1e-100);
    // hi − lo overflows to ∞ from one end of the doubles to the other, where each end over count does not.
    let span = if (hi - lo).is_finite() { (hi - lo) / count } else { hi / count - lo / count };
    let step = js::max(js::max(nice_step(span), if integer { 1.0 } else { 0.0 }), finest);
    let decimals = decimals_for(step);
    let first = (lo / step + 1e-9).floor();
    let last = (hi / step - 1e-9).ceil();
    let mut ticks = Vec::new();
    // Rounding each tick to the step's decimals keeps 0.30000000000000004 out of the labels.
    let mut i = first;
    while i <= last {
        ticks.push(js::number(&js::to_fixed(i * step, decimals)) + 0.0);
        i += 1.0;
    }
    NiceTicks { ticks, step, decimals }
}

/// `String.prototype.replace` with a string pattern: the first match only.
pub fn replace_first(text: &str, from: &str, to: &str) -> String {
    text.replacen(from, to, 1)
}

/// A number with fixed decimals, with the region's decimal mark.
pub fn format_tick(value: f64, decimals: usize, decimal: Decimal) -> String {
    let text = js::to_fixed(value + 0.0, decimals);
    if decimal == Decimal::Comma { replace_first(&text, ".", ",") } else { text }
}

/// About how wide text is, in drawing units: system fonts average a little over half an em.
pub fn text_width(text: &str, size: f64) -> f64 {
    js::length(text) as f64 * size * 0.56
}

/// Text cut to fit a width, ending in "…".
pub fn clip(text: &str, width: f64, size: f64) -> String {
    if text_width(text, size) <= width {
        return text.to_owned();
    }
    let keep = js::max(1.0, (width / (size * 0.56)).floor() - 1.0);
    format!("{}…", js::slice(text, 0.0, Some(keep)))
}

/// `Math.max(...values)`, with `start` before them.
pub fn max_of(start: f64, values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(start, js::max)
}

/// `Math.min(...values)`, with `start` before them.
pub fn min_of(start: f64, values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(start, js::min)
}

struct Resolved {
    lo: f64,
    hi: f64,
    ticks: Vec<Tick>,
    bands: Option<usize>,
}

fn resolve(spec: &AxisSpec, count: f64, decimal: Decimal) -> Resolved {
    match spec {
        AxisSpec::Band { labels } => Resolved {
            lo: -0.5,
            hi: labels.len() as f64 - 0.5,
            ticks: labels.iter().enumerate().map(|(i, label)| Tick { at: i as f64, label: label.clone() }).collect(),
            bands: Some(labels.len()),
        },
        AxisSpec::Custom { lo, hi, ticks } => Resolved {
            lo: *lo,
            hi: *hi,
            ticks: ticks.iter().filter(|tick| tick.at >= *lo && tick.at <= *hi).cloned().collect(),
            bands: None,
        },
        AxisSpec::Linear { lo, hi, pad, zero, integer } => {
            let (mut lo, mut hi) = (*lo, *hi);
            if !lo.is_finite() || !hi.is_finite() {
                (lo, hi) = (0.0, 1.0);
            }
            if *zero {
                lo = js::min(0.0, lo);
                hi = js::max(0.0, hi);
            }
            if hi == lo {
                let half = if lo == 0.0 { 1.0 } else { lo.abs() * 0.1 };
                (lo, hi) = if *zero && lo == 0.0 { (0.0, 1.0) } else { (lo - half, hi + half) };
            }
            let pad = pad.unwrap_or(0.05) * (hi - lo);
            let domain_lo = if *zero && lo >= 0.0 { lo } else { lo - pad };
            let domain_hi = if *zero && hi <= 0.0 { hi } else { hi + pad };
            let within =
                |tick: f64| tick >= domain_lo - 1e-9 * (domain_hi - domain_lo) && tick <= domain_hi + 1e-9 * (domain_hi - domain_lo);
            let mut nice = nice_ticks(domain_lo, domain_hi, count, *integer);
            // A padded range can leave only two round ticks inside; then use a finer step.
            if nice.ticks.iter().filter(|tick| within(**tick)).count() < 3 {
                nice = nice_ticks(domain_lo, domain_hi, count * 2.0, *integer);
            }
            let ticks = nice
                .ticks
                .iter()
                .filter(|tick| within(**tick))
                .map(|at| Tick { at: *at, label: format_tick(*at, nice.decimals, decimal) })
                .collect();
            Resolved { lo: domain_lo, hi: domain_hi, ticks, bands: None }
        }
    }
}

/// The plot area and its axes, sized so the tick labels and titles fit.
pub fn frame(options: &FrameOptions) -> Frame {
    let (width, height, size) = (options.width, options.height, options.font_size);
    let small = size * 0.92;
    let y_axis = resolve(&options.y, js::max(3.0, js::round(height / 55.0)), options.decimal);
    let x_axis = resolve(&options.x, js::max(3.0, js::round(width / 80.0)), options.decimal);
    let (title, subtitle) = (truthy(&options.title), truthy(&options.subtitle));
    let (x_title, y_title) = (truthy(&options.x_title), truthy(&options.y_title));

    let y_label_width = max_of(0.0, y_axis.ticks.iter().map(|tick| text_width(&tick.label, small)));
    let left =
        js::max(options.left_room.unwrap_or(0.0), js::round((if y_title.is_some() { size * 1.9 } else { 4.0 }) + y_label_width + 10.0));
    let top = js::round(
        (if title.is_some() { size * 2.4 } else { size * 0.9 })
            + (if subtitle.is_some() { size * 1.3 } else { 0.0 })
            + options.top_room.unwrap_or(0.0),
    );
    let bottom = js::round(height - (size * 1.9 + (if x_title.is_some() { size * 1.5 } else { 0.0 }) + options.bottom_room.unwrap_or(0.0)));
    let last_label = if x_axis.bands.is_some() { 0.0 } else { text_width(x_axis.ticks.last().map_or("", |tick| &tick.label), small) / 2.0 };
    let right = js::round(width - max_of(14.0, [last_label + 4.0, options.right_room.unwrap_or(0.0)]));
    let x_band = x_axis.bands.map_or(0.0, |bands| (right - left) / bands as f64);
    let mut f =
        Frame { shapes: Vec::new(), x_lo: x_axis.lo, x_hi: x_axis.hi, y_lo: y_axis.lo, y_hi: y_axis.hi, x_band, left, right, top, bottom };

    let mut shapes = Vec::new();
    if let Some(title) = title {
        shapes.push(
            Shape::text(width / 2.0, size * 1.3, clip(title, width - 8.0, size), ColorRole::Text)
                .part("title")
                .anchor(Anchor::Middle)
                .bold(true),
        );
    }
    if let Some(subtitle) = subtitle {
        let y = if title.is_some() { size * 2.6 } else { size * 1.2 };
        shapes.push(
            Shape::text(width / 2.0, y, clip(subtitle, width - 8.0, small), ColorRole::Muted)
                .part("subtitle")
                .anchor(Anchor::Middle)
                .size(small),
        );
    }
    if options.grid {
        for tick in &y_axis.ticks {
            shapes.push(Shape::line(left, f.y(tick.at), right, f.y(tick.at), ColorRole::Grid, 1.0).part("grid"));
        }
    }
    shapes.push(Shape::line(left, top, left, bottom, ColorRole::Axis, 1.0).part("axis"));
    shapes.push(Shape::line(left, bottom, right, bottom, ColorRole::Axis, 1.0).part("axis"));
    for tick in &y_axis.ticks {
        let at = f.y(tick.at);
        shapes.push(Shape::line(left - 4.0, at, left, at, ColorRole::Axis, 1.0));
        shapes.push(
            Shape::text(left - 7.0, at + small * 0.35, tick.label.clone(), ColorRole::Muted).part("y-tick").anchor(Anchor::End).size(small),
        );
    }
    for tick in &x_axis.ticks {
        let at = f.x(tick.at);
        let label = if x_axis.bands.is_some() { clip(&tick.label, x_band - 6.0, small) } else { tick.label.clone() };
        shapes.push(Shape::line(at, bottom, at, bottom + 4.0, ColorRole::Axis, 1.0));
        shapes
            .push(Shape::text(at, bottom + 4.0 + small * 1.05, label, ColorRole::Muted).part("x-tick").anchor(Anchor::Middle).size(small));
    }
    if let Some(x_title) = x_title {
        shapes.push(
            Shape::text((left + right) / 2.0, height - size * 0.45, clip(x_title, right - left, size), ColorRole::Text)
                .part("x-title")
                .anchor(Anchor::Middle),
        );
    }
    if let Some(y_title) = y_title {
        shapes.push(
            Shape::text(size * 1.05, (top + bottom) / 2.0, clip(y_title, bottom - top, size), ColorRole::Text)
                .part("y-title")
                .anchor(Anchor::Middle)
                .rotate(-90.0),
        );
    }
    f.shapes = shapes;
    f
}
