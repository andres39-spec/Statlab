//! Draws the charts in the Learn articles as inline SVG, at build time, from the small JSON
//! descriptions in ```chart blocks (format in `content/learn/README.md`), and the interactive demos'
//! charts in the browser. Colors come from CSS classes, so the charts follow the page's light and
//! dark themes. A translation of v1's `src/site/charts.ts`, with JavaScript's own number formatting
//! (`statlab_data::js`) and V8's powers of ten, so the SVG is v1's.

use statlab_core::distributions::{normal_cdf, normal_pdf};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_report::charts::axes::{log10, pow10};

use crate::{Lang, escape_html as esc};

/// What is wrong with a chart's description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartError(pub String);

type Result<T> = std::result::Result<T, ChartError>;

fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(ChartError(message.into()))
}

struct Labels {
    ucl: &'static str,
    lcl: &'static str,
    center: &'static str,
    median: &'static str,
    lsl: &'static str,
    usl: &'static str,
    target: &'static str,
    cumulative: &'static str,
    count: &'static str,
    frequency: &'static str,
    density: &'static str,
}

const LABELS_EN: Labels = Labels {
    ucl: "UCL",
    lcl: "LCL",
    center: "CL",
    median: "Median",
    lsl: "LSL",
    usl: "USL",
    target: "Target",
    cumulative: "Cumulative %",
    count: "Count",
    frequency: "Frequency",
    density: "Density",
};
const LABELS_ES: Labels = Labels {
    ucl: "LCS",
    lcl: "LCI",
    center: "LC",
    median: "Mediana",
    lsl: "LIE",
    usl: "LSE",
    target: "Objetivo",
    cumulative: "% acumulado",
    count: "Conteo",
    frequency: "Frecuencia",
    density: "Densidad",
};

const W: f64 = 640.0;
const BASE_H: f64 = 300.0;

// ---- Reading the JSON ---------------------------------------------------------------------------

/// A chart's description: the object of a ```chart block.
pub type Spec = Js;

fn field<'a>(spec: &'a Spec, key: &str) -> Option<&'a Js> {
    spec.get(key)
}

/// Undefined or null.
fn absent(value: Option<&Js>) -> bool {
    matches!(value, None | Some(Js::Null))
}

fn finite(value: &Js) -> Option<f64> {
    match value {
        Js::Number(n) if n.is_finite() => Some(*n),
        _ => None,
    }
}

fn numbers(spec: &Spec, key: &str, min: usize) -> Result<Vec<f64>> {
    if let Some(Js::Array(items)) = field(spec, key)
        && items.len() >= min
        && let Some(values) = items.iter().map(finite).collect::<Option<Vec<f64>>>()
    {
        return Ok(values);
    }
    fail(format!("\"{key}\" must be a list of at least {min} numbers"))
}

/// `String(v)` for a label given as text or a number.
fn label_text(value: &Js) -> Option<String> {
    match value {
        Js::String(text) => Some(text.clone()),
        Js::Number(n) => Some(js::number_to_string(*n)),
        _ => None,
    }
}

fn strings(spec: &Spec, key: &str, length: Option<usize>) -> Result<Vec<String>> {
    let Some(Js::Array(items)) = field(spec, key) else {
        return fail(format!("\"{key}\" must be a list of labels"));
    };
    let Some(labels) = items.iter().map(label_text).collect::<Option<Vec<String>>>() else {
        return fail(format!("\"{key}\" must be a list of labels"));
    };
    if let Some(length) = length
        && labels.len() != length
    {
        return fail(format!("\"{key}\" must have {length} entries, one per value"));
    }
    Ok(labels)
}

fn optional_number(spec: &Spec, key: &str) -> Result<Option<f64>> {
    let value = field(spec, key);
    if absent(value) {
        return Ok(None);
    }
    match value.and_then(finite) {
        Some(n) => Ok(Some(n)),
        None => fail(format!("\"{key}\" must be a number")),
    }
}

fn optional_string(spec: &Spec, key: &str) -> Result<Option<String>> {
    match field(spec, key) {
        None | Some(Js::Null) => Ok(None),
        Some(Js::String(text)) => Ok(Some(text.clone())),
        Some(_) => fail(format!("\"{key}\" must be text")),
    }
}

/// A list of `n` short labels, with None (for null or "") where there is none.
fn optional_labels(spec: &Spec, key: &str, n: usize) -> Result<Option<Vec<Option<String>>>> {
    let value = field(spec, key);
    if absent(value) {
        return Ok(None);
    }
    if let Some(Js::Array(items)) = value
        && items.len() == n
        && items.iter().all(|v| matches!(v, Js::Null | Js::String(_) | Js::Number(_)))
    {
        return Ok(Some(
            items
                .iter()
                .map(|v| match v {
                    Js::Null => None,
                    Js::String(text) if text.is_empty() => None,
                    other => label_text(other),
                })
                .collect(),
        ));
    }
    fail(format!("\"{key}\" must be a list of {n} labels or nulls, one per point"))
}

/// The least range an axis shows, from optional min and max keys; the data can widen it.
fn least_range(spec: &Spec, min_key: &str, max_key: &str) -> Result<Vec<f64>> {
    let min = optional_number(spec, min_key)?;
    let max = optional_number(spec, max_key)?;
    if let (Some(min), Some(max)) = (min, max)
        && min >= max
    {
        return fail(format!("\"{min_key}\" must be less than \"{max_key}\""));
    }
    Ok([min, max].into_iter().flatten().collect())
}

/// A control limit or center line: one number, or one per point (None where there is none).
fn limit(spec: &Spec, key: &str, n: usize, required: bool) -> Result<Option<Vec<Option<f64>>>> {
    let value = field(spec, key);
    if absent(value) {
        if required {
            return fail(format!("\"{key}\" is required"));
        }
        return Ok(None);
    }
    match value {
        Some(Js::Number(v)) if v.is_finite() => return Ok(Some(vec![Some(*v); n])),
        Some(Js::Array(items)) if items.len() == n && items.iter().all(|v| matches!(v, Js::Null) || finite(v).is_some()) => {
            return Ok(Some(items.iter().map(finite).collect()));
        }
        _ => {}
    }
    fail(format!("\"{key}\" must be a number or a list of {n} numbers"))
}

// ---- Scales, ticks and text ---------------------------------------------------------------------

/// `Math.round(v * 10) / 10`.
fn r1(v: f64) -> f64 {
    js::round(v * 10.0) / 10.0
}

/// A number as a template literal writes it.
fn num(v: f64) -> String {
    js::number_to_string(v)
}

/// `Math.min(...values)` and `Math.max(...values)` of finite numbers.
fn min_of(values: &[f64]) -> f64 {
    values.iter().fold(f64::INFINITY, |a, &b| js::min(a, b))
}

fn max_of(values: &[f64]) -> f64 {
    values.iter().fold(f64::NEG_INFINITY, |a, &b| js::max(a, b))
}

fn nice_step(raw: f64) -> f64 {
    let power = pow10(log10(raw).floor());
    let f = raw / power;
    (if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    }) * power
}

/// Decimals needed to show multiples of `step` exactly.
fn step_decimals(step: f64) -> usize {
    for d in 0..10 {
        let scaled = step * pow10(d as f64);
        if (js::round(scaled) - scaled).abs() < 1e-6 {
            return d;
        }
    }
    10
}

#[derive(Clone, Debug)]
struct Axis {
    min: f64,
    max: f64,
    ticks: Vec<f64>,
    decimals: usize,
}

struct AxisOptions {
    count: f64,
    include_zero: bool,
    pad: f64,
    integer: bool,
}

const AXIS: AxisOptions = AxisOptions { count: 5.0, include_zero: false, pad: 0.06, integer: false };

/// A padded range covering `values`, with about `count` round ticks inside it.
fn axis(values: &[f64], options: AxisOptions) -> Axis {
    let mut all = values.to_vec();
    if options.include_zero {
        all.push(0.0);
    }
    let mut min = min_of(&all);
    let mut max = max_of(&all);
    if min == max {
        let spread = if min.abs() * 0.1 != 0.0 { min.abs() * 0.1 } else { 1.0 };
        min -= spread;
        max += spread;
    }
    let span = max - min;
    if !(options.include_zero && min == 0.0) {
        min -= span * options.pad;
    }
    max += span * options.pad;
    let mut step = nice_step((max - min) / options.count);
    if options.integer {
        step = js::max(1.0, js::round(step));
    }
    let mut ticks = Vec::new();
    let mut t = (min / step - 1e-9).ceil() * step;
    while t <= max + step * 1e-9 {
        ticks.push(js::number(&js::to_fixed(t, 10)));
        t += step;
    }
    Axis { min, max, ticks, decimals: step_decimals(step) }
}

/// The map from `d0..d1` to `r0..r1`, as v1's `linear`.
fn linear(d0: f64, d1: f64, r0: f64, r1: f64) -> impl Fn(f64) -> f64 {
    move |v| r0 + ((v - d0) / (d1 - d0)) * (r1 - r0)
}

/// A value for a label: five significant digits, without trailing zeros.
fn short(v: f64) -> String {
    num(js::number(&js::to_precision(v, 5)))
}

#[derive(Clone, Copy)]
struct Frame {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    height: f64,
}

/// The plot area. Room for category names below the axis makes the chart taller, not the plot shorter.
fn layout(x_label: bool, category_room: f64, right: f64, top: f64) -> Frame {
    let height = BASE_H + category_room;
    Frame { left: 60.0, right: W - right, top, bottom: height - 30.0 - category_room - if x_label { 18.0 } else { 0.0 }, height }
}

fn y_axis(f: Frame, a: &Axis, y: &dyn Fn(f64) -> f64, label: Option<&str>, left: bool, format: Option<&dyn Fn(f64) -> String>) -> String {
    let mut out = String::new();
    for &t in &a.ticks {
        let py = num(r1(y(t)));
        if left {
            out += &format!("<line class=\"c-grid\" x1=\"{}\" x2=\"{}\" y1=\"{py}\" y2=\"{py}\"/>", num(f.left), num(f.right));
        }
        let text = match format {
            Some(format) => format(t),
            None => js::to_fixed(t, a.decimals),
        };
        out += &if left {
            format!(
                "<text class=\"c-tick\" x=\"{}\" y=\"{py}\" text-anchor=\"end\" dominant-baseline=\"middle\">{}</text>",
                num(f.left - 6.0),
                esc(&text)
            )
        } else {
            format!(
                "<text class=\"c-tick\" x=\"{}\" y=\"{py}\" text-anchor=\"start\" dominant-baseline=\"middle\">{}</text>",
                num(f.right + 6.0),
                esc(&text)
            )
        };
    }
    if let Some(label) = label.filter(|label| !label.is_empty()) {
        let x = num(if left { 14.0 } else { W - 8.0 });
        let cy = num(r1((f.top + f.bottom) / 2.0));
        out += &format!(
            "<text class=\"c-label\" x=\"{x}\" y=\"{cy}\" text-anchor=\"middle\" transform=\"rotate(-90 {x} {cy})\">{}</text>",
            esc(label)
        );
    }
    out
}

fn frame_lines(f: Frame) -> String {
    let (left, right, top, bottom) = (num(f.left), num(f.right), num(f.top), num(f.bottom));
    format!(
        "<line class=\"c-axis\" x1=\"{left}\" x2=\"{right}\" y1=\"{bottom}\" y2=\"{bottom}\"/><line class=\"c-axis\" x1=\"{left}\" x2=\"{left}\" y1=\"{top}\" y2=\"{bottom}\"/>"
    )
}

fn x_label_text(f: Frame, label: Option<&str>) -> String {
    match label.filter(|label| !label.is_empty()) {
        Some(label) => format!(
            "<text class=\"c-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
            num(r1((f.left + f.right) / 2.0)),
            num(f.height - 8.0),
            esc(label)
        ),
        None => String::new(),
    }
}

/// Room below the axis for category names: rotated when they are long or many.
fn category_room(names: &[String]) -> (f64, bool) {
    let longest = names.iter().map(|n| js::length(n) as f64).fold(f64::NEG_INFINITY, f64::max);
    let rotate = longest > 10.0 || names.len() as f64 * js::max(longest, 3.0) * 7.0 > W - 140.0;
    (if rotate { js::min(110.0, js::round(js::min(longest, 24.0) * 4.6)) } else { 0.0 }, rotate)
}

fn category_labels(f: Frame, names: &[String], centers: &[f64], rotate: bool) -> String {
    names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let text = esc(&if js::length(name) > 24 { format!("{}…", js::slice(name, 0.0, Some(23.0))) } else { name.clone() });
            let x = num(r1(centers[i]));
            let y = f.bottom + 16.0;
            if rotate {
                let y = num(y - 4.0);
                format!("<text class=\"c-tick\" x=\"{x}\" y=\"{y}\" text-anchor=\"end\" transform=\"rotate(-35 {x} {y})\">{text}</text>")
            } else {
                format!("<text class=\"c-tick\" x=\"{x}\" y=\"{}\" text-anchor=\"middle\">{text}</text>", num(y))
            }
        })
        .collect()
}

/// Tick labels for points 1..n (or the given labels), at most about ten of them.
fn index_ticks(f: Frame, n: usize, x: &dyn Fn(f64) -> f64, labels: Option<&[String]>) -> String {
    let step = (n.div_ceil(10)).max(1);
    let mut out = String::new();
    let mut i = 0;
    while i < n {
        let text = match labels {
            Some(labels) => labels[i].clone(),
            None => (i + 1).to_string(),
        };
        out += &format!(
            "<text class=\"c-tick\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
            num(r1(x(i as f64))),
            num(f.bottom + 16.0),
            esc(&text)
        );
        i += step;
    }
    out
}

fn path_of(points: &[(f64, f64)]) -> String {
    points.iter().enumerate().map(|(i, (x, y))| format!("{}{} {}", if i > 0 { "L" } else { "M" }, num(r1(*x)), num(r1(*y)))).collect()
}

// ---- Chart types --------------------------------------------------------------------------------

fn control(spec: &Spec, labels: &Labels) -> Result<String> {
    let y = numbers(spec, "y", 2)?;
    let n = y.len();
    let center = limit(spec, "center", n, true)?.unwrap_or_default();
    let ucl = limit(spec, "ucl", n, false)?;
    let lcl = limit(spec, "lcl", n, false)?;
    let x_labels = if field(spec, "x").is_none() { None } else { Some(strings(spec, "x", Some(n))?) };
    let x_label = optional_string(spec, "xLabel")?;
    let flags = optional_labels(spec, "flags", n)?;
    let divider = optional_number(spec, "divider")?;
    if let Some(divider) = divider
        && !(divider.fract() == 0.0 && divider >= 1.0 && divider < n as f64)
    {
        return fail(format!("\"divider\" must be a whole number from 1 to {}: the last point before the line", n - 1));
    }
    let phases = if field(spec, "phases").is_none() { None } else { Some(strings(spec, "phases", Some(2))?) };
    if phases.is_some() && divider.is_none() {
        return fail("\"phases\" needs a \"divider\"");
    }
    let mut all = y.clone();
    for line in [Some(&center), ucl.as_ref(), lcl.as_ref()].into_iter().flatten() {
        all.extend(line.iter().flatten());
    }
    all.extend(least_range(spec, "yMin", "yMax")?);
    let f = layout(x_label.is_some(), 0.0, 78.0, if phases.is_some() { 30.0 } else { 16.0 });
    let a = axis(&all, AXIS);
    let sy = linear(a.min, a.max, f.bottom, f.top);
    let half = (f.right - f.left - 16.0) / js::max(1.0, n as f64 - 1.0) / 2.0;
    let sx = linear(0.0, js::max(1.0, n as f64 - 1.0), f.left + 8.0, f.right - 8.0);

    let line = |values: &[Option<f64>], cls: &str, name: &str| {
        let mut segments = String::new();
        let mut open = false;
        for (i, v) in values.iter().enumerate() {
            let Some(v) = v else {
                open = false;
                continue;
            };
            let x0 = r1(if i == 0 { sx(0.0) } else { sx(i as f64) - half });
            let x1 = r1(if i == n - 1 { sx(i as f64) } else { sx(i as f64) + half });
            segments += &format!("{}{} {}H{}", if open { "L" } else { "M" }, num(x0), num(r1(sy(*v))), num(x1));
            open = true;
        }
        let label = match values.iter().rev().flatten().next() {
            None => String::new(),
            Some(last) => format!(
                "<text class=\"c-limit-label\" x=\"{}\" y=\"{}\" dominant-baseline=\"middle\">{}</text>",
                num(f.right + 4.0),
                num(r1(sy(*last))),
                esc(&format!("{name}={}", short(*last)))
            ),
        };
        format!("<path class=\"{cls}\" d=\"{segments}\"/>{label}")
    };

    let out = |i: usize| {
        let beyond = |line: &Option<Vec<Option<f64>>>, above: bool| {
            line.as_ref().and_then(|line| line[i]).is_some_and(|l| if above { y[i] > l } else { y[i] < l })
        };
        beyond(&ucl, true) || beyond(&lcl, false) || flags.as_ref().is_some_and(|flags| flags[i].is_some())
    };
    let points: String = y
        .iter()
        .enumerate()
        .map(|(i, v)| {
            format!(
                "<circle class=\"{}\" cx=\"{}\" cy=\"{}\" r=\"3.2\"/>",
                if out(i) { "c-out" } else { "c-point" },
                num(r1(sx(i as f64))),
                num(r1(sy(*v)))
            )
        })
        .collect();
    let flag_text: String = flags
        .iter()
        .flatten()
        .enumerate()
        .map(|(i, flag)| match flag {
            None => String::new(),
            Some(flag) => format!(
                "<text class=\"c-flag\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                num(r1(sx(i as f64))),
                num(r1(sy(y[i]) - 7.0)),
                esc(flag)
            ),
        })
        .collect();
    let mut divider_line = String::new();
    if let Some(divider) = divider {
        let dx = r1((sx(divider - 1.0) + sx(divider)) / 2.0);
        divider_line = format!(
            "<line class=\"c-divider\" x1=\"{}\" x2=\"{}\" y1=\"{}\" y2=\"{}\"/>",
            num(dx),
            num(dx),
            num(f.top - if phases.is_some() { 16.0 } else { 0.0 }),
            num(f.bottom)
        );
        if let Some(phases) = &phases {
            divider_line += &format!(
                "<text class=\"c-phase\" x=\"{}\" y=\"{}\" text-anchor=\"end\">{}</text><text class=\"c-phase\" x=\"{}\" y=\"{}\" text-anchor=\"start\">{}</text>",
                num(r1(dx - 6.0)),
                num(f.top - 8.0),
                esc(&phases[0]),
                num(r1(dx + 6.0)),
                num(f.top - 8.0),
                esc(&phases[1])
            );
        }
    }
    let curve: Vec<(f64, f64)> = y.iter().enumerate().map(|(i, v)| (sx(i as f64), sy(*v))).collect();
    Ok([
        y_axis(f, &a, &sy, optional_string(spec, "yLabel")?.as_deref(), true, None),
        frame_lines(f),
        divider_line,
        line(&center, "c-center", labels.center),
        ucl.as_ref().map(|l| line(l, "c-limit", labels.ucl)).unwrap_or_default(),
        lcl.as_ref().map(|l| line(l, "c-limit", labels.lcl)).unwrap_or_default(),
        format!("<path class=\"c-line\" d=\"{}\"/>", path_of(&curve)),
        points,
        flag_text,
        index_ticks(f, n, &sx, x_labels.as_deref()),
        x_label_text(f, x_label.as_deref()),
    ]
    .concat())
}

fn median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n % 2 == 1 { sorted[n / 2] } else { (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0 }
}

/// `[...values].sort((p, q) => p - q)` of finite numbers.
fn sorted(values: &[f64]) -> Vec<f64> {
    let mut out = values.to_vec();
    out.sort_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn run(spec: &Spec, labels: &Labels) -> Result<String> {
    let y = numbers(spec, "y", 2)?;
    let center_value = match optional_number(spec, "center")? {
        Some(center) => center,
        None => median(&sorted(&y)),
    };
    let name = if field(spec, "center").is_none() { labels.median } else { labels.center };
    let x_label = optional_string(spec, "xLabel")?;
    let f = layout(x_label.is_some(), 0.0, 90.0, 16.0);
    let mut all = y.clone();
    all.push(center_value);
    let a = axis(&all, AXIS);
    let sy = linear(a.min, a.max, f.bottom, f.top);
    let sx = linear(0.0, y.len() as f64 - 1.0, f.left + 8.0, f.right - 8.0);
    let cy = num(r1(sy(center_value)));
    let curve: Vec<(f64, f64)> = y.iter().enumerate().map(|(i, v)| (sx(i as f64), sy(*v))).collect();
    Ok([
        y_axis(f, &a, &sy, optional_string(spec, "yLabel")?.as_deref(), true, None),
        frame_lines(f),
        format!("<line class=\"c-center\" x1=\"{}\" x2=\"{}\" y1=\"{cy}\" y2=\"{cy}\"/>", num(f.left), num(f.right)),
        format!(
            "<text class=\"c-limit-label\" x=\"{}\" y=\"{cy}\" dominant-baseline=\"middle\">{}</text>",
            num(f.right + 4.0),
            esc(&format!("{name}={}", short(center_value)))
        ),
        format!("<path class=\"c-line\" d=\"{}\"/>", path_of(&curve)),
        y.iter()
            .enumerate()
            .map(|(i, v)| format!("<circle class=\"c-point\" cx=\"{}\" cy=\"{}\" r=\"3.2\"/>", num(r1(sx(i as f64))), num(r1(sy(*v)))))
            .collect(),
        index_ticks(f, y.len(), &sx, None),
        x_label_text(f, x_label.as_deref()),
    ]
    .concat())
}

/// `values.reduce((s, v) => s + v, 0)`, left to right.
fn total(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |s, v| s + v)
}

/// The normal curve to draw over a histogram: given, or fitted to the values (sample standard deviation).
fn normal_overlay(spec: &Spec, values: &[f64]) -> Result<Option<(f64, f64)>> {
    match field(spec, "normal") {
        None | Some(Js::Null) | Some(Js::Bool(false)) => Ok(None),
        Some(Js::Bool(true)) => {
            let mean = total(values) / values.len() as f64;
            let sd = (values.iter().fold(0.0, |s, v| s + js::pow(v - mean, 2.0)) / (values.len() as f64 - 1.0)).sqrt();
            Ok(if sd > 0.0 { Some((mean, sd)) } else { None })
        }
        Some(value @ Js::Object(_)) => {
            let mean = optional_number(value, "mean")?;
            let sd = optional_number(value, "sd")?;
            match (mean, sd) {
                (Some(mean), Some(sd)) if sd > 0.0 => Ok(Some((mean, sd))),
                _ => fail("\"normal\" needs a \"mean\" and a positive \"sd\""),
            }
        }
        Some(_) => fail("\"normal\" must be true or { \"mean\", \"sd\" }"),
    }
}

/// Labelled vertical lines: [{ "value": 5, "label": "μ" }].
fn markers(spec: &Spec) -> Result<Vec<(f64, String)>> {
    match field(spec, "markers") {
        None | Some(Js::Null) => Ok(Vec::new()),
        Some(Js::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(i, m)| {
                if !matches!(m, Js::Object(_) | Js::Array(_)) {
                    return fail(format!("marker {} must be an object with \"value\" and \"label\"", i + 1));
                }
                let Some(v) = optional_number(m, "value")? else {
                    return fail(format!("marker {} needs a \"value\"", i + 1));
                };
                Ok((v, optional_string(m, "label")?.unwrap_or_default()))
            })
            .collect(),
        Some(_) => fail("\"markers\" must be a list of { \"value\", \"label\" }"),
    }
}

fn histogram(spec: &Spec, labels: &Labels) -> Result<String> {
    let values = numbers(spec, "values", 2)?;
    let lsl = optional_number(spec, "lsl")?;
    let usl = optional_number(spec, "usl")?;
    let target = optional_number(spec, "target")?;
    let asked = optional_number(spec, "bins")?;
    let bins = asked.unwrap_or_else(|| ((values.len() as f64).log2() + 1.0).ceil());
    if !(bins.fract() == 0.0 && (1.0..=60.0).contains(&bins)) {
        return fail("\"bins\" must be a whole number from 1 to 60");
    }
    let lo = min_of(&values);
    let hi = max_of(&values);
    // "bins" asks for exactly that many equal bins from the minimum to the maximum, as an article
    // describes them; otherwise the bins have a round width (0.05, 0.1, 0.2...) and round edges.
    let exact = asked.is_some() && lo != hi;
    let width = if exact {
        (hi - lo) / bins
    } else if lo == hi {
        1.0
    } else {
        nice_step((hi - lo) / bins)
    };
    let start = if exact { lo } else { (lo / width + 1e-9).floor() * width };
    let count = if exact { bins as usize } else { 1usize.max(((hi - start) / width + 1e-9).floor() as usize + 1) };
    let mut counts = vec![0.0; count];
    for v in &values {
        let index = ((v - start) / width + 1e-9).floor();
        counts[(count - 1).min(if index < 0.0 { 0 } else { index as usize })] += 1.0;
    }
    let normal = normal_overlay(spec, &values)?;
    let marks = markers(spec)?;

    let x_label = optional_string(spec, "xLabel")?;
    let f = layout(x_label.is_some(), 0.0, 24.0, 28.0);
    let mut extent = vec![start, start + count as f64 * width];
    extent.extend([lsl, usl, target].into_iter().flatten());
    extent.extend(marks.iter().map(|m| m.0));
    extent.extend(least_range(spec, "xMin", "xMax")?);
    let xa = axis(&extent, AxisOptions { pad: 0.03, ..AXIS });
    let sx = linear(xa.min, xa.max, f.left, f.right);
    // The normal curve in counts: density × number of values × bin width.
    let curve_points: Vec<(f64, f64)> = match normal {
        Some((mean, sd)) => (0..=120)
            .map(|i| {
                let x = xa.min + ((xa.max - xa.min) * i as f64) / 120.0;
                (x, normal_pdf(x, mean, sd).unwrap_or(0.0) * values.len() as f64 * width)
            })
            .collect(),
        None => Vec::new(),
    };
    let mut heights = counts.clone();
    heights.extend(curve_points.iter().map(|p| p.1));
    let ya = axis(&heights, AxisOptions { include_zero: true, integer: true, pad: 0.08, ..AXIS });
    let sy = linear(ya.min, ya.max, f.bottom, f.top);
    let bars: String = counts
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if c == 0.0 {
                return String::new();
            }
            let x0 = sx(start + i as f64 * width);
            let x1 = sx(start + (i as f64 + 1.0) * width);
            format!(
                "<rect class=\"c-bar\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
                num(r1(x0 + 0.5)),
                num(r1(sy(c))),
                num(r1(x1 - x0 - 1.0)),
                num(r1(sy(0.0) - sy(c)))
            )
        })
        .collect();
    let spec_line = |v: Option<f64>, cls: &str, name: &str| match v {
        None => String::new(),
        Some(v) => {
            let x = num(r1(sx(v)));
            format!(
                "<line class=\"{cls}\" x1=\"{x}\" x2=\"{x}\" y1=\"{}\" y2=\"{}\"/><text class=\"c-limit-label\" x=\"{x}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                num(f.top - 4.0),
                num(f.bottom),
                num(f.top - 10.0),
                esc(name)
            )
        }
    };
    let x_ticks: String = xa
        .ticks
        .iter()
        .map(|&t| {
            format!(
                "<text class=\"c-tick\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                num(r1(sx(t))),
                num(f.bottom + 16.0),
                js::to_fixed(t, xa.decimals)
            )
        })
        .collect();
    let y_label = optional_string(spec, "yLabel")?.unwrap_or_else(|| labels.frequency.to_owned());
    let curve_path = if curve_points.is_empty() {
        String::new()
    } else {
        let points: Vec<(f64, f64)> = curve_points.iter().map(|(x, c)| (sx(*x), sy(*c))).collect();
        format!("<path class=\"c-curve\" d=\"{}\"/>", path_of(&points))
    };
    Ok([
        y_axis(f, &ya, &sy, Some(&y_label), true, None),
        bars,
        frame_lines(f),
        curve_path,
        spec_line(lsl, "c-spec", labels.lsl),
        spec_line(usl, "c-spec", labels.usl),
        spec_line(target, "c-target", labels.target),
        marks.iter().map(|(v, label)| spec_line(Some(*v), "c-marker", label)).collect(),
        x_ticks,
        x_label_text(f, x_label.as_deref()),
    ]
    .concat())
}

/// A percentage for a probability, with two decimals, and never 0% or 100% for an area that is not.
pub fn percent_text(p: f64) -> String {
    let percent = p * 100.0;
    if percent > 0.0 && percent < 0.005 {
        return "<0.01%".into();
    }
    if (99.995..100.0).contains(&percent) {
        return ">99.99%".into();
    }
    format!("{}%", js::to_fixed(percent, 2))
}

/// A normal curve, with the area between `from` and `to` shaded and labelled with its probability.
fn curve(spec: &Spec, labels: &Labels) -> Result<String> {
    let Some(mean) = optional_number(spec, "mean")? else {
        return fail("\"mean\" is required");
    };
    let sd = match optional_number(spec, "sd")? {
        Some(sd) if sd > 0.0 => sd,
        _ => return fail("\"sd\" must be a number more than zero"),
    };
    let x_min = optional_number(spec, "xMin")?.unwrap_or(mean - 4.0 * sd);
    let x_max = optional_number(spec, "xMax")?.unwrap_or(mean + 4.0 * sd);
    if x_min >= x_max {
        return fail("\"xMin\" must be less than \"xMax\"");
    }
    let from = optional_number(spec, "from")?;
    let to = optional_number(spec, "to")?;
    if let (Some(from), Some(to)) = (from, to)
        && from > to
    {
        return fail("\"from\" must not be more than \"to\"");
    }
    let x_label = optional_string(spec, "xLabel")?;
    let f = layout(x_label.is_some(), 0.0, 24.0, 28.0);
    let mut xa = axis(&[x_min, x_max], AxisOptions { pad: 0.0, ..AXIS });
    xa.min = x_min;
    xa.max = x_max;
    xa.ticks.retain(|&t| t >= x_min - 1e-9 && t <= x_max + 1e-9);
    let sx = linear(x_min, x_max, f.left, f.right);
    let density = |x: f64| normal_pdf(x, mean, sd).unwrap_or(0.0);
    let peak_at = js::min(js::max(mean, x_min), x_max);
    let ya = axis(&[0.0, density(peak_at)], AxisOptions { include_zero: true, pad: 0.1, ..AXIS });
    let sy = linear(ya.min, ya.max, f.bottom, f.top);
    let along = |a: f64, b: f64, steps: usize| (0..=steps).map(move |i| a + ((b - a) * i as f64) / steps as f64);
    let outline: Vec<(f64, f64)> = along(x_min, x_max, 200).map(|x| (sx(x), sy(density(x)))).collect();

    let mut area = String::new();
    if from.is_some() || to.is_some() {
        let a = js::max(from.unwrap_or(f64::NEG_INFINITY), x_min);
        let b = js::min(to.unwrap_or(f64::INFINITY), x_max);
        if a < b {
            let steps = js::max(2.0, ((200.0 * (b - a)) / (x_max - x_min)).ceil()) as usize;
            let mut points = vec![(sx(a), sy(0.0))];
            points.extend(along(a, b, steps).map(|x| (sx(x), sy(density(x)))));
            points.push((sx(b), sy(0.0)));
            area = format!("<path class=\"c-area\" d=\"{}Z\"/>", path_of(&points));
        }
        let upper = match to {
            None => 1.0,
            Some(to) => normal_cdf(to, mean, sd).unwrap_or(f64::NAN),
        };
        let lower = match from {
            None => 0.0,
            Some(from) => normal_cdf(from, mean, sd).unwrap_or(f64::NAN),
        };
        let p = upper - lower;
        let mid = if a < b { (a + b) / 2.0 } else { js::min(js::max(from.or(to).unwrap_or(mean), x_min), x_max) };
        let x = js::min(js::max(sx(mid), f.left + 30.0), f.right - 30.0);
        // Inside the shaded area when it is tall enough, else just above the curve.
        let height = sy(0.0) - sy(density(mid));
        let y = js::max(if height > 44.0 { sy(density(mid) / 2.0) } else { sy(density(mid)) - 12.0 }, f.top + 12.0);
        area += &format!(
            "<text class=\"c-area-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>",
            num(r1(x)),
            num(r1(y)),
            esc(&percent_text(p))
        );
    }
    let bound = |v: Option<f64>| match v {
        Some(v) if v >= x_min && v <= x_max => {
            let x = num(r1(sx(v)));
            format!(
                "<line class=\"c-bound\" x1=\"{x}\" x2=\"{x}\" y1=\"{}\" y2=\"{}\"/><text class=\"c-limit-label\" x=\"{x}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                num(f.top - 4.0),
                num(f.bottom),
                num(f.top - 10.0),
                esc(&short(v))
            )
        }
        _ => String::new(),
    };
    let x_ticks: String = xa
        .ticks
        .iter()
        .map(|&t| {
            format!(
                "<text class=\"c-tick\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                num(r1(sx(t))),
                num(f.bottom + 16.0),
                js::to_fixed(t, xa.decimals)
            )
        })
        .collect();
    let y_label = optional_string(spec, "yLabel")?.unwrap_or_else(|| labels.density.to_owned());
    let center = if mean >= x_min && mean <= x_max {
        let x = num(r1(sx(mean)));
        format!("<line class=\"c-target\" x1=\"{x}\" x2=\"{x}\" y1=\"{}\" y2=\"{}\"/>", num(r1(sy(density(mean)))), num(f.bottom))
    } else {
        String::new()
    };
    Ok([
        y_axis(f, &ya, &sy, Some(&y_label), true, None),
        area,
        frame_lines(f),
        center,
        format!("<path class=\"c-curve\" d=\"{}\"/>", path_of(&outline)),
        bound(from),
        bound(to),
        x_ticks,
        x_label_text(f, x_label.as_deref()),
    ]
    .concat())
}

fn categories(spec: &Spec, values_key: &str) -> Result<(Vec<String>, Vec<f64>)> {
    let names = strings(spec, "categories", None)?;
    let values = numbers(spec, values_key, 1)?;
    if names.len() != values.len() {
        return fail(format!("\"categories\" and \"{values_key}\" must have the same length"));
    }
    Ok((names, values))
}

fn pareto(spec: &Spec, labels: &Labels) -> Result<String> {
    let (names, values) = categories(spec, "counts")?;
    if values.iter().any(|v| *v < 0.0) {
        return fail("\"counts\" cannot be negative");
    }
    let sum = total(&values);
    if sum <= 0.0 {
        return fail("\"counts\" must add up to more than zero");
    }
    let (room, rotate) = category_room(&names);
    let f = layout(false, room, 56.0, 16.0);
    let mut ya = axis(&[0.0, sum], AxisOptions { include_zero: true, pad: 0.0, ..AXIS });
    ya.min = 0.0;
    ya.max = sum;
    ya.ticks.retain(|&t| t <= sum);
    let sy = linear(0.0, sum, f.bottom, f.top);
    let band = (f.right - f.left) / names.len() as f64;
    let centers: Vec<f64> = (0..names.len()).map(|i| f.left + band * (i as f64 + 0.5)).collect();
    let mut running = 0.0;
    let cumulative: Vec<f64> = values
        .iter()
        .map(|v| {
            running += v;
            running
        })
        .collect();
    let bars: String = values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            format!(
                "<rect class=\"c-bar\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
                num(r1(f.left + band * i as f64 + band * 0.12)),
                num(r1(sy(v))),
                num(r1(band * 0.76)),
                num(r1(sy(0.0) - sy(v)))
            )
        })
        .collect();
    let percent = Axis { min: 0.0, max: 100.0, ticks: vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0], decimals: 0 };
    let y_label = optional_string(spec, "yLabel")?.unwrap_or_else(|| labels.count.to_owned());
    let line: Vec<(f64, f64)> = cumulative.iter().enumerate().map(|(i, c)| (centers[i], sy(*c))).collect();
    Ok([
        y_axis(f, &ya, &sy, Some(&y_label), true, None),
        y_axis(f, &percent, &|p| sy((p / 100.0) * sum), Some(labels.cumulative), false, Some(&|p| format!("{}%", num(p)))),
        bars,
        frame_lines(f),
        format!("<line class=\"c-axis\" x1=\"{}\" x2=\"{}\" y1=\"{}\" y2=\"{}\"/>", num(f.right), num(f.right), num(f.top), num(f.bottom)),
        format!("<path class=\"c-line c-line--accent\" d=\"{}\"/>", path_of(&line)),
        cumulative
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!("<circle class=\"c-point c-point--accent\" cx=\"{}\" cy=\"{}\" r=\"3\"/>", num(r1(centers[i])), num(r1(sy(*c))))
            })
            .collect(),
        category_labels(f, &names, &centers, rotate),
    ]
    .concat())
}

fn bar(spec: &Spec) -> Result<String> {
    let (names, values) = categories(spec, "values")?;
    let (room, rotate) = category_room(&names);
    let f = layout(false, room, 24.0, 16.0);
    let a = axis(&values, AxisOptions { include_zero: true, pad: 0.08, ..AXIS });
    let sy = linear(a.min, a.max, f.bottom, f.top);
    let band = (f.right - f.left) / names.len() as f64;
    let centers: Vec<f64> = (0..names.len()).map(|i| f.left + band * (i as f64 + 0.5)).collect();
    let zero = sy(0.0);
    let bars: String = values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let top = js::min(sy(v), zero);
            format!(
                "<rect class=\"c-bar\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
                num(r1(f.left + band * i as f64 + band * 0.15)),
                num(r1(top)),
                num(r1(band * 0.7)),
                num(r1((zero - sy(v)).abs()))
            )
        })
        .collect();
    Ok([
        y_axis(f, &a, &sy, optional_string(spec, "yLabel")?.as_deref(), true, None),
        bars,
        frame_lines(f),
        category_labels(f, &names, &centers, rotate),
    ]
    .concat())
}

fn scatter(spec: &Spec) -> Result<String> {
    let x = numbers(spec, "x", 2)?;
    let y = numbers(spec, "y", 2)?;
    if x.len() != y.len() {
        return fail("\"x\" and \"y\" must have the same length");
    }
    let x_label = optional_string(spec, "xLabel")?;
    let f = layout(x_label.is_some(), 0.0, 24.0, 16.0);
    let xa = axis(&x, AXIS);
    let ya = axis(&y, AXIS);
    let sx = linear(xa.min, xa.max, f.left, f.right);
    let sy = linear(ya.min, ya.max, f.bottom, f.top);
    let mut fit = String::new();
    if matches!(field(spec, "fit"), Some(Js::Bool(true))) {
        let mx = total(&x) / x.len() as f64;
        let my = total(&y) / y.len() as f64;
        let sxx = x.iter().fold(0.0, |s, v| s + js::pow(v - mx, 2.0));
        if sxx > 0.0 {
            let b = x.iter().zip(&y).fold(0.0, |s, (v, w)| s + (v - mx) * (w - my)) / sxx;
            let a0 = my - b * mx;
            let x0 = min_of(&x);
            let x1 = max_of(&x);
            fit = format!("<path class=\"c-fit\" d=\"{}\"/>", path_of(&[(sx(x0), sy(a0 + b * x0)), (sx(x1), sy(a0 + b * x1))]));
        }
    }
    let x_ticks: String = xa
        .ticks
        .iter()
        .map(|&t| {
            format!(
                "<text class=\"c-tick\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                num(r1(sx(t))),
                num(f.bottom + 16.0),
                js::to_fixed(t, xa.decimals)
            )
        })
        .collect();
    Ok([
        y_axis(f, &ya, &sy, optional_string(spec, "yLabel")?.as_deref(), true, None),
        frame_lines(f),
        fit,
        x.iter()
            .zip(&y)
            .map(|(v, w)| format!("<circle class=\"c-point\" cx=\"{}\" cy=\"{}\" r=\"3.4\"/>", num(r1(sx(*v))), num(r1(sy(*w)))))
            .collect(),
        x_ticks,
        x_label_text(f, x_label.as_deref()),
    ]
    .concat())
}

fn lines(spec: &Spec) -> Result<String> {
    let series = match field(spec, "series") {
        Some(Js::Array(items)) if (1..=6).contains(&items.len()) => items,
        _ => return fail("\"series\" must be a list of 1 to 6 series"),
    };
    let mut parsed: Vec<(String, Vec<f64>)> = Vec::new();
    for (i, s) in series.iter().enumerate() {
        if !matches!(s, Js::Object(_) | Js::Array(_)) {
            return fail(format!("series {} must be an object with \"name\" and \"y\"", i + 1));
        }
        let name = optional_string(s, "name")?.unwrap_or_else(|| (i + 1).to_string());
        parsed.push((name, numbers(s, "y", 2)?));
    }
    let n = parsed[0].1.len();
    if parsed.iter().any(|s| s.1.len() != n) {
        return fail("every series must have the same number of points");
    }
    let x_labels = if field(spec, "x").is_none() { None } else { Some(strings(spec, "x", Some(n))?) };
    let x_label = optional_string(spec, "xLabel")?;
    let legend = parsed.len() > 1;
    let f = layout(x_label.is_some(), 0.0, 24.0, if legend { 34.0 } else { 16.0 });
    let all: Vec<f64> = parsed.iter().flat_map(|s| s.1.iter().copied()).collect();
    let a = axis(&all, AXIS);
    let sy = linear(a.min, a.max, f.bottom, f.top);
    let sx = linear(0.0, n as f64 - 1.0, f.left + 12.0, f.right - 12.0);
    let drawn: String = parsed
        .iter()
        .enumerate()
        .map(|(k, (_, y))| {
            let points: Vec<(f64, f64)> = y.iter().enumerate().map(|(i, v)| (sx(i as f64), sy(*v))).collect();
            format!("<path class=\"c-series c-s{k}\" d=\"{}\"/>", path_of(&points))
                + &y.iter()
                    .enumerate()
                    .map(|(i, v)| {
                        format!(
                            "<circle class=\"c-series-point c-s{k}\" cx=\"{}\" cy=\"{}\" r=\"3\"/>",
                            num(r1(sx(i as f64))),
                            num(r1(sy(*v)))
                        )
                    })
                    .collect::<String>()
        })
        .collect();
    let mut legend_text = String::new();
    if legend {
        let mut lx = f.left;
        for (k, (name, _)) in parsed.iter().enumerate() {
            legend_text += &format!(
                "<line class=\"c-series c-s{k}\" x1=\"{}\" x2=\"{}\" y1=\"12\" y2=\"12\"/><text class=\"c-tick\" x=\"{}\" y=\"12\" dominant-baseline=\"middle\">{}</text>",
                num(lx),
                num(lx + 18.0),
                num(lx + 24.0),
                esc(name)
            );
            lx += 36.0 + js::length(name) as f64 * 6.5;
        }
    }
    Ok([
        y_axis(f, &a, &sy, optional_string(spec, "yLabel")?.as_deref(), true, None),
        frame_lines(f),
        drawn,
        legend_text,
        index_ticks(f, n, &sx, x_labels.as_deref()),
        x_label_text(f, x_label.as_deref()),
    ]
    .concat())
}

/// Quartile at rank (n + 1)p of sorted data, interpolated, kept within the data.
fn quartile(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len() as f64;
    let rank = js::min(js::max((n + 1.0) * p, 1.0), n);
    let low = rank.floor();
    if low >= n {
        sorted[sorted.len() - 1]
    } else {
        let low_index = low as usize;
        sorted[low_index - 1] + (rank - low) * (sorted[low_index] - sorted[low_index - 1])
    }
}

/// A group's name: its "name", or its number from 1.
fn group_name(group: &Js, i: usize) -> Option<String> {
    match group.get("name") {
        Some(Js::String(name)) => Some(name.clone()),
        _ => None,
    }
    .or_else(|| Some((i + 1).to_string()))
}

fn boxplot(spec: &Spec) -> Result<String> {
    let groups = match field(spec, "groups") {
        Some(Js::Array(items)) if !items.is_empty() => items,
        _ => return fail("\"groups\" must be a list of { \"name\", \"values\" }"),
    };
    let mut parsed: Vec<(String, Vec<f64>)> = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        if !matches!(g, Js::Object(_) | Js::Array(_)) {
            return fail(format!("group {} must be an object with \"name\" and \"values\"", i + 1));
        }
        let name = optional_string(g, "name")?.unwrap_or_else(|| (i + 1).to_string());
        parsed.push((name, numbers(g, "values", 3)?));
    }
    let names: Vec<String> = parsed.iter().map(|g| g.0.clone()).collect();
    let (room, rotate) = category_room(&names);
    let f = layout(false, room, 24.0, 16.0);
    let all: Vec<f64> = parsed.iter().flat_map(|g| g.1.iter().copied()).collect();
    let a = axis(&all, AXIS);
    let sy = linear(a.min, a.max, f.bottom, f.top);
    let band = (f.right - f.left) / parsed.len() as f64;
    let centers: Vec<f64> = (0..parsed.len()).map(|i| f.left + band * (i as f64 + 0.5)).collect();
    let boxes: String = parsed
        .iter()
        .enumerate()
        .map(|(i, (_, values))| {
            let sorted = sorted(values);
            let q1 = quartile(&sorted, 0.25);
            let q2 = quartile(&sorted, 0.5);
            let q3 = quartile(&sorted, 0.75);
            let iqr = q3 - q1;
            let inside: Vec<f64> = sorted.iter().copied().filter(|&v| v >= q1 - 1.5 * iqr && v <= q3 + 1.5 * iqr).collect();
            let low_w = inside[0];
            let high_w = inside[inside.len() - 1];
            let cx = centers[i];
            let half = js::min(36.0, band * 0.3);
            let whisker = |x1: f64, x2: f64, y1: f64, y2: f64| {
                format!(
                    "<line class=\"c-whisker\" x1=\"{}\" x2=\"{}\" y1=\"{}\" y2=\"{}\"/>",
                    num(r1(x1)),
                    num(r1(x2)),
                    num(r1(y1)),
                    num(r1(y2))
                )
            };
            [
                whisker(cx, cx, sy(high_w), sy(q3)),
                whisker(cx, cx, sy(q1), sy(low_w)),
                whisker(cx - half / 2.0, cx + half / 2.0, sy(high_w), sy(high_w)),
                whisker(cx - half / 2.0, cx + half / 2.0, sy(low_w), sy(low_w)),
                format!(
                    "<rect class=\"c-box\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>",
                    num(r1(cx - half)),
                    num(r1(sy(q3))),
                    num(r1(half * 2.0)),
                    num(r1(js::max(1.0, sy(q1) - sy(q3))))
                ),
                format!(
                    "<line class=\"c-median\" x1=\"{}\" x2=\"{}\" y1=\"{}\" y2=\"{}\"/>",
                    num(r1(cx - half)),
                    num(r1(cx + half)),
                    num(r1(sy(q2))),
                    num(r1(sy(q2)))
                ),
                sorted
                    .iter()
                    .filter(|&&v| v < low_w || v > high_w)
                    .map(|v| format!("<circle class=\"c-out\" cx=\"{}\" cy=\"{}\" r=\"3\"/>", num(r1(cx)), num(r1(sy(*v)))))
                    .collect(),
            ]
            .concat()
        })
        .collect();
    Ok([
        y_axis(f, &a, &sy, optional_string(spec, "yLabel")?.as_deref(), true, None),
        frame_lines(f),
        boxes,
        category_labels(f, &names, &centers, rotate),
    ]
    .concat())
}

pub const CHART_TYPES: [&str; 9] = ["control", "run", "histogram", "pareto", "bar", "scatter", "lines", "boxplot", "curve"];

/// The chart's height in px for its spec: taller when category names need room.
fn height_for(spec: &Spec) -> Result<f64> {
    let kind = spec.get("type");
    if matches!(kind, Some(Js::String(t)) if t == "pareto" || t == "bar") {
        return Ok(BASE_H + category_room(&strings(spec, "categories", None)?).0);
    }
    if matches!(kind, Some(Js::String(t)) if t == "boxplot")
        && let Some(Js::Array(groups)) = spec.get("groups")
    {
        let names: Vec<String> = groups.iter().enumerate().filter_map(|(i, g)| group_name(g, i)).collect();
        return Ok(BASE_H + category_room(&names).0);
    }
    Ok(BASE_H)
}

/// Draws a chart from its description: an object, as in a ```chart block. `id` must be unique on
/// the page (it labels the SVG); `described_by` is the id of an element that describes the chart,
/// such as a demo's summary. Returns the SVG and the chart's title.
pub fn draw_chart(spec: &Spec, lang: Lang, id: &str, described_by: Option<&str>) -> Result<(String, String)> {
    if !matches!(spec, Js::Object(_)) {
        return fail("must be a JSON object");
    }
    let kind = match spec.get("type") {
        Some(Js::String(kind)) if CHART_TYPES.contains(&kind.as_str()) => kind.as_str(),
        _ => return fail(format!("\"type\" must be one of {}", CHART_TYPES.join(", "))),
    };
    let title = match optional_string(spec, "title")? {
        Some(title) if !title.is_empty() => title,
        _ => return fail("\"title\" is required"),
    };
    let labels = lang.pick(&LABELS_EN, &LABELS_ES);
    let body = match kind {
        "control" => control(spec, labels)?,
        "run" => run(spec, labels)?,
        "histogram" => histogram(spec, labels)?,
        "pareto" => pareto(spec, labels)?,
        "bar" => bar(spec)?,
        "scatter" => scatter(spec)?,
        "lines" => lines(spec)?,
        "boxplot" => boxplot(spec)?,
        _ => curve(spec, labels)?,
    };
    let height = height_for(spec)?;
    let described = described_by.map(|d| format!(" aria-describedby=\"{}\"", esc(d))).unwrap_or_default();
    let svg = format!(
        "<svg class=\"chart__svg\" viewBox=\"0 0 {} {}\" role=\"img\" aria-labelledby=\"{id}\"{described}><title id=\"{id}\">{}</title>{body}</svg>",
        num(W),
        num(height),
        esc(&title)
    );
    Ok((svg, title))
}

/// Draws a chart from its JSON text.
pub fn render_chart(json: &str, lang: Lang, id: &str) -> Result<(String, String)> {
    let spec = statlab_data::json::parse(json).map_err(|error| ChartError(format!("not valid JSON ({error})")))?;
    draw_chart(&spec, lang, id, None)
}
