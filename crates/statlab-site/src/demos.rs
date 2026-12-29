//! Interactive demos in the Learn articles: ```demo blocks hold a small JSON description (format in
//! `content/learn/README.md`). The build draws each demo with its starting settings, so search
//! engines and readers without JavaScript get a real chart and summary; the page's demo script
//! (statlab-web's `learn` feature) then starts the sliders and redraws with this same code and the
//! same seeded data. A translation of v1's `src/site/demos.ts`.
//!
//! Where it differs from v1: a slider value the browser hands back outside its slider's range, or
//! between its steps, is brought to the nearest step in range first, as a range input itself does;
//! v1 took any value it was given, and an `n` off its grid read past its tables.

use std::collections::BTreeMap;
use std::rc::Rc;

use statlab_core::distributions::normal_cdf;
use statlab_data::js;
use statlab_data::json::{self, Js};
use statlab_report::charts::axes::{log10, pow10};

use crate::charts::{ChartError, draw_chart};
use crate::demo_models as model;
use crate::{Lang, escape_html as esc};

/// What is wrong with a demo's description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoError(pub String);

type Result<T> = std::result::Result<T, DemoError>;

fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(DemoError(message.into()))
}

/// The sliders' values by name.
pub type Values = BTreeMap<String, f64>;

/// A slider's value as text with its unit, as the page shows it and screen readers read it.
pub type Format = Rc<dyn Fn(f64) -> String>;

#[derive(Clone)]
pub struct Slider {
    pub name: &'static str,
    pub label: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    /// The starting value.
    pub value: f64,
    pub format: Format,
    /// Another slider this one stays at or below (the bounds of an interval).
    pub at_most: Option<&'static str>,
    /// Another slider this one stays at or above.
    pub at_least: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stat {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoView {
    pub svg: String,
    pub summary: String,
    pub stats: Vec<Stat>,
}

fn stat(label: impl Into<String>, value: impl Into<String>) -> Stat {
    Stat { label: label.into(), value: value.into() }
}

/// What the colors of a control chart's points mean, under the chart; nothing for other charts.
fn key_html(kind: &str, lang: Lang) -> String {
    let entry = |class: &str, words: &str| format!("<li><span class=\"demo__dot {class}\" aria-hidden=\"true\"></span>{}</li>", esc(words));
    let entries = match kind {
        "control-shift" => [
            entry(
                "demo__dot--out",
                lang.pick("Red, marked 1: past a control limit.", "Rojo, con un 1: fuera de un límite de control."),
            ),
            entry(
                "demo__dot--pattern",
                lang.pick(
                    "Orange: inside the limits, but part of an unlikely run. Marked 2: 9 or more in a row on one side of the center line. Marked 3: 7 or more in a row, all rising or all falling.",
                    "Naranja: dentro de los límites, pero en una racha poco probable. Con un 2: 9 o más seguidos del mismo lado de la línea central. Con un 3: 7 o más seguidos, todos subiendo o todos bajando.",
                ),
            ),
        ]
        .concat(),
        "xbar-subgroup" => entry(
            "demo__dot--out",
            lang.pick(
                "Red: past a control limit, even if only just. This chart checks only the limits.",
                "Rojo: fuera de un límite de control, aunque sea por poco. Esta gráfica solo revisa los límites.",
            ),
        ),
        _ => return String::new(),
    };
    format!("<ul class=\"demo__key\">{entries}</ul>\n")
}

fn ui_settings(lang: Lang) -> &'static str {
    lang.pick("Demo settings", "Ajustes de la demostración")
}

fn ui_reset(lang: Lang) -> &'static str {
    lang.pick("Reset", "Restablecer")
}

// ---- Text ---------------------------------------------------------------------------------------

const MINUS: char = '−';

/// `/^-0(\.0+)?$/` or, with `negative` false, `/^0(\.0+)?$/`.
fn is_zero_text(text: &str, negative: bool) -> bool {
    let rest = if negative {
        match text.strip_prefix('-') {
            Some(rest) => rest,
            None => return false,
        }
    } else {
        text
    };
    let Some(rest) = rest.strip_prefix('0') else { return false };
    rest.is_empty() || rest.strip_prefix('.').is_some_and(|zeros| !zeros.is_empty() && zeros.bytes().all(|b| b == b'0'))
}

/// A number with `d` decimals and a typographic minus, never "−0.00".
pub fn fixed(v: f64, d: usize) -> String {
    let text = js::to_fixed(v, d);
    if is_zero_text(&text, true) { text[1..].to_owned() } else { text.replacen('-', &MINUS.to_string(), 1) }
}

/// Like fixed, with a plus sign on positive values.
fn signed(v: f64, d: usize) -> String {
    let text = fixed(v, d);
    if text.starts_with(MINUS) || is_zero_text(&text, false) { text } else { format!("+{text}") }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Thousands separated by commas, as in en-US and es-MX: `/\B(?=(\d{3})+(?!\d))/g` on the whole part.
fn grouped(v: f64, d: usize) -> String {
    let text = fixed(v, d);
    let (whole, fraction) = match text.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (text.as_str(), None),
    };
    let chars: Vec<char> = whole.chars().collect();
    let mut with_commas = String::with_capacity(whole.len() + whole.len() / 3);
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && is_word(chars[i - 1]) && is_word(c) {
            let run = chars[i..].iter().take_while(|c| c.is_ascii_digit()).count();
            if run >= 3 && run % 3 == 0 {
                with_commas.push(',');
            }
        }
        with_commas.push(c);
    }
    match fraction {
        Some(fraction) => format!("{with_commas}.{fraction}"),
        None => with_commas,
    }
}

fn percent(p: f64) -> String {
    if p > 0.0 && p < 0.005 {
        "<1%".to_owned()
    } else if p < 1.0 && p > 0.995 {
        ">99%".to_owned()
    } else {
        format!("{}%", js::number_to_string(js::round(p * 100.0)))
    }
}

/// "a, b, and c" in English; "a, b y c" in Spanish.
pub fn format_list(items: &[String], lang: Lang) -> String {
    if items.len() <= 1 {
        return items.concat();
    }
    let and = lang.pick("and", "y");
    if items.len() == 2 {
        return format!("{} {and} {}", items[0], items[1]);
    }
    format!("{}{} {and} {}", items[..items.len() - 1].join(", "), lang.pick(",", ""), items[items.len() - 1])
}

/// 0-based indexes as point numbers from 1, with runs of three or more shortened: "points 1, 5–8, and 10".
pub fn format_points(indexes: &[usize], lang: Lang) -> String {
    let mut parts = Vec::new();
    let mut i = 0;
    while i < indexes.len() {
        let mut j = i;
        while j + 1 < indexes.len() && indexes[j + 1] == indexes[j] + 1 {
            j += 1;
        }
        if j - i >= 2 {
            parts.push(format!("{}–{}", indexes[i] + 1, indexes[j] + 1));
        } else {
            for index in &indexes[i..=j] {
                parts.push((index + 1).to_string());
            }
        }
        i = j + 1;
    }
    let one = indexes.len() == 1;
    let list = format_list(&parts, lang);
    match lang {
        Lang::En => format!("{} {list}", if one { "point" } else { "points" }),
        Lang::Es => format!("{} {list}", if one { "el punto" } else { "los puntos" }),
    }
}

/// A value with its unit: "10.20 mm", or the bare value without one.
fn with_unit(value: &str, unit: &str) -> String {
    if unit.is_empty() { value.to_owned() } else { format!("{value} {unit}") }
}

/// A label with its unit in parentheses.
fn labelled(label: &str, unit: &str) -> String {
    if unit.is_empty() { label.to_owned() } else { format!("{label} ({unit})") }
}

/// `a || b` of two texts.
fn or<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.is_empty() { b } else { a }
}

// ---- Numbers for sliders ------------------------------------------------------------------------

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

/// Decimals that show a value measured on this scale (σ, say) to about three significant digits.
fn decimals_for(scale: f64) -> usize {
    let a = scale.abs();
    let a = if a == 0.0 || a.is_nan() { 1.0 } else { a };
    js::min(6.0, js::max(0.0, 2.0 - log10(a).floor())) as usize
}

/// Drops floating-point noise: 0.30000000000000004 → 0.3.
fn clean(v: f64) -> f64 {
    js::number(&js::to_precision(v, 12))
}

/// `String(clean(v))`: number text for an HTML attribute or a message.
fn attr(v: f64) -> String {
    js::number_to_string(clean(v))
}

/// The value nearest `v` on the slider's grid min + k × step.
fn snap(v: f64, min: f64, step: f64) -> f64 {
    clean(min + js::round((v - min) / step) * step)
}

/// Whether `v` is on the grid origin + k × step (a range input would move any other value).
fn on_grid(v: f64, origin: f64, step: f64) -> bool {
    (snap(v, origin, step) - v).abs() <= 1e-9 * js::max(1.0, v.abs())
}

/// The next nice step below this one: 0.1 → 0.05 → 0.025 → 0.02 → 0.01 → 0.005 …
fn finer(step: f64) -> f64 {
    let power = pow10((log10(step) + 1e-9).floor());
    let f = js::round((step / power) * 1000.0) / 1000.0;
    clean(
        (if f > 5.0 {
            5.0
        } else if f > 2.5 {
            2.5
        } else if f > 2.0 {
            2.0
        } else if f > 1.0 {
            1.0
        } else {
            0.5
        }) * power,
    )
}

/// The most positions a computed slider gets; finer steps would make the arrow keys crawl.
const MAX_POSITIONS: f64 = 5000.0;

/// The coarsest nice step, from `base` down, whose grid from `origin(step)` holds every starting
/// value, so each slider starts exactly where the settings (or their defaults) put it.
fn fit_step(base: f64, span: f64, origin: impl Fn(f64) -> f64, values: &[(&str, f64)]) -> Result<f64> {
    let mut step = base;
    loop {
        let Some((misfit, _)) = values.iter().find(|(_, value)| !on_grid(*value, origin(step), step)) else { return Ok(step) };
        let next = finer(step);
        if span / next > MAX_POSITIONS {
            return fail(format!("\"{misfit}\" has more decimals than its slider can show"));
        }
        step = next;
    }
}

/// A slider's value from the browser, brought to its grid and range as a range input does.
fn on_slider(values: &Values, name: &str, min: f64, max: f64, step: f64) -> f64 {
    let v = values.get(name).copied().unwrap_or(f64::NAN);
    if v.is_nan() {
        return min;
    }
    let v = snap(v, min, step);
    if v > max {
        // The last step at or below max.
        clean(min + ((max - min) / step + 1e-9).floor() * step)
    } else if v < min {
        min
    } else {
        v
    }
}

// ---- Reading the JSON ---------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
struct NumberCheck {
    min: Option<f64>,
    max: Option<f64>,
    integer: bool,
    positive: bool,
    nonzero: bool,
    /// The value must sit on the grid min + k × step (a slider with a fixed step).
    step: Option<f64>,
}

fn range(min: f64, max: f64) -> NumberCheck {
    NumberCheck { min: Some(min), max: Some(max), ..NumberCheck::default() }
}

const POSITIVE: NumberCheck = NumberCheck { min: None, max: None, integer: false, positive: true, nonzero: false, step: None };
const ANY: NumberCheck = NumberCheck { min: None, max: None, integer: false, positive: false, nonzero: false, step: None };

struct Reader<'a> {
    raw: &'a Js,
}

impl Reader<'_> {
    fn value(&self, key: &str) -> Option<&Js> {
        self.raw.get(key).filter(|value| !matches!(value, Js::Null))
    }

    fn number(&self, key: &str, fallback: f64, check: NumberCheck) -> Result<f64> {
        let value = match self.value(key) {
            Some(Js::Number(n)) => Some(*n),
            Some(_) => None,
            None => Some(fallback),
        };
        let steps = check.step.map_or(String::new(), |step| format!(" in steps of {}", attr(step)));
        let range = match (check.min, check.max) {
            (Some(min), Some(max)) => format!(" from {} to {}{steps}", attr(min), attr(max)),
            _ => String::new(),
        };
        let Some(value) = value.filter(|v| v.is_finite()) else { return fail(format!("\"{key}\" must be a number{range}")) };
        if check.integer && value.trunc() != value {
            return fail(format!("\"{key}\" must be a whole number{range}"));
        }
        if check.positive && value.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return fail(format!("\"{key}\" must be a number more than 0"));
        }
        if check.nonzero && value == 0.0 {
            return fail(format!("\"{key}\" must not be 0"));
        }
        if check.min.is_some_and(|min| value < min - 1e-9) || check.max.is_some_and(|max| value > max + 1e-9) {
            return fail(format!("\"{key}\" must be a {}{range}", if check.integer { "whole number" } else { "number" }));
        }
        if let (Some(step), Some(min)) = (check.step, check.min)
            && !on_grid(value, min, step)
        {
            return fail(format!("\"{key}\" must be a number{range}"));
        }
        Ok(value)
    }

    fn text(&self, key: &str, fallback: &str) -> Result<String> {
        match self.value(key) {
            None => Ok(fallback.to_owned()),
            Some(Js::String(text)) => Ok(text.clone()),
            Some(_) => fail(format!("\"{key}\" must be text")),
        }
    }

    fn seed(&self, fallback: f64) -> Result<f64> {
        self.number("seed", fallback, NumberCheck { integer: true, ..range(0.0, 4_294_967_295.0) })
    }
}

struct Ids {
    chart: String,
    summary: String,
}

// ---- Building charts' descriptions --------------------------------------------------------------

fn obj(entries: Vec<(&str, Js)>) -> Js {
    Js::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn num(v: f64) -> Js {
    Js::Number(v)
}

fn nums(values: &[f64]) -> Js {
    Js::Array(values.iter().map(|v| Js::Number(*v)).collect())
}

fn text(value: impl Into<String>) -> Js {
    Js::String(value.into())
}

fn chart(spec: &Js, lang: Lang, ids: &Ids) -> Result<String> {
    draw_chart(spec, lang, &ids.chart, Some(&ids.summary)).map(|(svg, _)| svg).map_err(|ChartError(message)| DemoError(message))
}

// ---- control-shift ------------------------------------------------------------------------------

fn test_name(lang: Lang, test: u8) -> &'static str {
    match (lang, test) {
        (Lang::En, 1) => "a point beyond a control limit",
        (Lang::En, 2) => "9 points in a row on one side of the center line",
        (Lang::En, _) => "7 points in a row, all rising or all falling",
        (Lang::Es, 1) => "un punto fuera de un límite de control",
        (Lang::Es, 2) => "9 puntos seguidos del mismo lado de la línea central",
        (Lang::Es, _) => "7 puntos seguidos, todos subiendo o todos bajando",
    }
}

struct ChartWords {
    baseline: &'static str,
    new_points: &'static str,
    observation: &'static str,
    measurement: &'static str,
    center: &'static str,
    ucl: &'static str,
    lcl: &'static str,
}

fn chart_words(lang: Lang) -> ChartWords {
    match lang {
        Lang::En => ChartWords {
            baseline: "Baseline: sets the limits",
            new_points: "New points",
            observation: "Observation",
            measurement: "Measurement",
            center: "CL",
            ucl: "UCL",
            lcl: "LCL",
        },
        Lang::Es => ChartWords {
            baseline: "Base: fija los límites",
            new_points: "Puntos nuevos",
            observation: "Observación",
            measurement: "Medición",
            center: "LC",
            ucl: "LCS",
            lcl: "LCI",
        },
    }
}

#[derive(Clone)]
struct ControlShift {
    mean: f64,
    sigma: f64,
    unit: String,
    x_label: String,
    y_label: String,
    seed: f64,
    shift: f64,
    spread: f64,
    drift: f64,
}

const CONTROL_SHIFT_KEYS: &[&str] = &["mean", "sigma", "unit", "xLabel", "yLabel", "seed", "shift", "spread", "drift"];

impl ControlShift {
    fn parse(read: &Reader) -> Result<ControlShift> {
        Ok(ControlShift {
            mean: read.number("mean", 50.0, ANY)?,
            sigma: read.number("sigma", 2.0, POSITIVE)?,
            unit: read.text("unit", "")?,
            x_label: read.text("xLabel", "")?,
            y_label: read.text("yLabel", "")?,
            seed: read.seed(19.0)?,
            shift: read.number("shift", 0.0, NumberCheck { step: Some(0.1), ..range(-3.0, 3.0) })?,
            spread: read.number("spread", 1.0, NumberCheck { step: Some(0.1), ..range(0.5, 2.5) })?,
            drift: read.number("drift", 0.0, NumberCheck { step: Some(0.01), ..range(0.0, 0.2) })?,
        })
    }

    fn sliders(&self, lang: Lang) -> Vec<Slider> {
        vec![
            Slider {
                name: "shift",
                label: lang.pick("Mean shift", "Desplazamiento de la media"),
                min: -3.0,
                max: 3.0,
                step: 0.1,
                value: snap(self.shift, -3.0, 0.1),
                format: Rc::new(|v| format!("{}σ", signed(v, 1))),
                at_most: None,
                at_least: None,
            },
            Slider {
                name: "spread",
                label: lang.pick("Spread", "Dispersión"),
                min: 0.5,
                max: 2.5,
                step: 0.1,
                value: snap(self.spread, 0.5, 0.1),
                format: Rc::new(|v| format!("×{}", fixed(v, 1))),
                at_most: None,
                at_least: None,
            },
            Slider {
                name: "drift",
                label: lang.pick("Drift per point", "Deriva por punto"),
                min: 0.0,
                max: 0.2,
                step: 0.01,
                value: snap(self.drift, 0.0, 0.01),
                format: Rc::new(|v| format!("{}σ", fixed(v, 2))),
                at_most: None,
                at_least: None,
            },
        ]
    }

    fn view(&self, values: &Values, lang: Lang, title: &str, ids: &Ids) -> Result<DemoView> {
        let shift = on_slider(values, "shift", -3.0, 3.0, 0.1);
        let spread = on_slider(values, "spread", 0.5, 2.5, 0.1);
        let drift = on_slider(values, "drift", 0.0, 0.2, 0.01);
        let (y, limits, signals) = model::control_shift(self.mean, self.sigma, self.seed, shift, spread, drift);
        let words = chart_words(lang);
        // Each flagged point shows the lowest test it fails, as control chart software does.
        let mut flags: Vec<Js> = vec![Js::Null; y.len()];
        for signal in &signals {
            for &p in &signal.points {
                if matches!(flags[p], Js::Null) {
                    flags[p] = text(signal.test.to_string());
                }
            }
        }
        let d = decimals_for(self.sigma);
        let svg = chart(
            &obj(vec![
                ("type", text("control")),
                ("title", text(title)),
                ("y", nums(&y)),
                ("center", num(limits.center)),
                ("ucl", num(limits.ucl)),
                ("lcl", num(limits.lcl)),
                ("flags", Js::Array(flags)),
                ("divider", num(model::SHIFT_BASELINE as f64)),
                ("phases", Js::Array(vec![text(words.baseline), text(words.new_points)])),
                ("yMin", num(limits.lcl - 1.5 * limits.sigma)),
                ("yMax", num(limits.ucl + 1.5 * limits.sigma)),
                ("xLabel", text(or(&self.x_label, words.observation))),
                ("yLabel", text(if self.y_label.is_empty() { labelled(words.measurement, &self.unit) } else { self.y_label.clone() })),
            ]),
            lang,
            ids,
        )?;
        let setting = match lang {
            Lang::En => {
                format!("New points: mean shift {}σ, spread ×{}, drift {}σ per point.", signed(shift, 1), fixed(spread, 1), fixed(drift, 2))
            }
            Lang::Es => format!(
                "Puntos nuevos: desplazamiento de la media {}σ, dispersión ×{}, deriva {}σ por punto.",
                signed(shift, 1),
                fixed(spread, 1),
                fixed(drift, 2)
            ),
        };
        let results: Vec<String> = if signals.is_empty() {
            vec![
                lang.pick(
                    "No test fires, so the chart gives no signal of a special cause.",
                    "Ninguna prueba se activa, así que la gráfica no da señal de una causa especial.",
                )
                .to_owned(),
            ]
        } else {
            signals
                .iter()
                .map(|signal| match lang {
                    Lang::En => {
                        format!("Test {} ({}) fires on {}.", signal.test, test_name(lang, signal.test), format_points(&signal.points, lang))
                    }
                    Lang::Es => format!(
                        "La prueba {} ({}) se activa en {}.",
                        signal.test,
                        test_name(lang, signal.test),
                        format_points(&signal.points, lang)
                    ),
                })
                .collect()
        };
        let mut summary = vec![setting];
        summary.extend(results);
        let u = &self.unit;
        Ok(DemoView {
            svg,
            summary: summary.join(" "),
            stats: vec![
                stat(words.center, with_unit(&fixed(limits.center, d), u)),
                stat(words.ucl, with_unit(&fixed(limits.ucl, d), u)),
                stat(words.lcl, with_unit(&fixed(limits.lcl, d), u)),
                stat(lang.pick("σ estimate (MR̄/1.128)", "σ estimada (MR̄/1.128)"), with_unit(&fixed(limits.sigma, d), u)),
            ],
        })
    }
}

// ---- xbar-subgroup ------------------------------------------------------------------------------

#[derive(Clone)]
struct XbarSubgroup {
    mean: f64,
    sigma: f64,
    shift: f64,
    n: f64,
    unit: String,
    x_label: String,
    y_label: String,
    seed: f64,
}

const XBAR_SUBGROUP_KEYS: &[&str] = &["mean", "sigma", "shift", "n", "unit", "xLabel", "yLabel", "seed"];

impl XbarSubgroup {
    fn parse(read: &Reader) -> Result<XbarSubgroup> {
        Ok(XbarSubgroup {
            mean: read.number("mean", 10.0, ANY)?,
            sigma: read.number("sigma", 1.0, POSITIVE)?,
            shift: read.number("shift", 1.0, NumberCheck { nonzero: true, ..range(-3.0, 3.0) })?,
            n: read.number("n", 2.0, NumberCheck { integer: true, ..range(2.0, model::XBAR_MAX_N as f64) })?,
            unit: read.text("unit", "")?,
            x_label: read.text("xLabel", "")?,
            y_label: read.text("yLabel", "")?,
            seed: read.seed(10.0)?,
        })
    }

    fn sliders(&self, lang: Lang) -> Vec<Slider> {
        vec![Slider {
            name: "n",
            label: lang.pick("Subgroup size", "Tamaño del subgrupo"),
            min: 2.0,
            max: model::XBAR_MAX_N as f64,
            step: 1.0,
            value: self.n,
            format: Rc::new(|v| format!("n = {}", js::number_to_string(v))),
            at_most: None,
            at_least: None,
        }]
    }

    fn view(&self, values: &Values, lang: Lang, title: &str, ids: &Ids) -> Result<DemoView> {
        let n = on_slider(values, "n", 2.0, model::XBAR_MAX_N as f64, 1.0) as usize;
        let m = model::xbar_subgroups(self.mean, self.sigma, self.shift, self.seed, n);
        let d = decimals_for(self.sigma);
        let shift = format!("{}σ", signed(self.shift, 1));
        // One scale for every subgroup size, no wider than they need: the limits are seen to close
        // in, and a point just past one is seen to be past it.
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for size in 2..=model::XBAR_MAX_N {
            let m = model::xbar_subgroups(self.mean, self.sigma, self.shift, self.seed, size);
            for v in m.means.iter().chain([&m.lcl, &m.ucl]) {
                low = js::min(low, *v);
                high = js::max(high, *v);
            }
        }
        let phases = match lang {
            Lang::En => [String::from("Baseline: sets the limits"), format!("After a {shift} shift")],
            Lang::Es => [String::from("Base: fija los límites"), format!("Tras un cambio de {shift}")],
        };
        let y_label = if self.y_label.is_empty() {
            labelled(lang.pick("Subgroup mean", "Media del subgrupo"), &self.unit)
        } else {
            self.y_label.clone()
        };
        let svg = chart(
            &obj(vec![
                ("type", text("control")),
                ("title", text(title)),
                ("y", nums(&m.means)),
                ("center", num(m.center)),
                ("ucl", num(m.ucl)),
                ("lcl", num(m.lcl)),
                ("divider", num(model::XBAR_BASELINE as f64)),
                ("phases", Js::Array(phases.into_iter().map(text).collect())),
                ("yMin", num(low)),
                ("yMax", num(high)),
                ("xLabel", text(or(&self.x_label, lang.pick("Subgroup", "Subgrupo")))),
                ("yLabel", text(y_label)),
            ]),
            lang,
            ids,
        )?;
        let chance = model::detection_chance(self.shift, n as f64);
        let u = &self.unit;
        let width = with_unit(&fixed(model::a2(n) * m.r_bar, d), u);
        // R̄ with one more decimal, so the product checks by hand.
        let product = format!("A₂R̄ = {} × {} = {width}", js::to_fixed(model::a2(n), 3), fixed(m.r_bar, d + 1));
        let false_alarms: Vec<String> = m.beyond.iter().filter(|i| **i < model::XBAR_BASELINE).map(|i| (i + 1).to_string()).collect();
        let after = model::XBAR_AFTER;
        let arl = fixed(1.0 / chance, 1);
        let baseline = model::XBAR_BASELINE;
        let detected = m.detected;
        let mut summary = match lang {
            Lang::En => format!(
                "With subgroups of n = {n}, the limits sit {product} from the center line. The mean shifts by {shift} after subgroup {baseline}, and {detected} of the {after} subgroups after the shift {} beyond a limit. Each subgroup after the shift has a {} chance of doing so, so on average the chart needs {arl} subgroups to catch this shift.",
                if detected == 1 { "falls" } else { "fall" },
                percent(chance)
            ),
            Lang::Es => format!(
                "Con subgrupos de n = {n}, los límites quedan a {product} de la línea central. La media cambia {shift} después del subgrupo {baseline}, y {detected} de los {after} subgrupos después del cambio {} fuera de un límite. Cada subgrupo después del cambio tiene una probabilidad de {} de hacerlo, así que en promedio la gráfica necesita {arl} subgrupos para detectar este cambio.",
                if detected == 1 { "cae" } else { "caen" },
                percent(chance)
            ),
        };
        if !false_alarms.is_empty() {
            summary += &match (lang, false_alarms.len() == 1) {
                (Lang::En, true) => format!(" Baseline subgroup {} also falls beyond a limit, a false alarm.", false_alarms[0]),
                (Lang::En, false) => {
                    format!(" Baseline subgroups {} also fall beyond a limit, false alarms.", format_list(&false_alarms, lang))
                }
                (Lang::Es, true) => {
                    format!(" El subgrupo {} de la base también cae fuera de un límite: una falsa alarma.", false_alarms[0])
                }
                (Lang::Es, false) => format!(
                    " Los subgrupos {} de la base también caen fuera de un límite: falsas alarmas.",
                    format_list(&false_alarms, lang)
                ),
            };
        }
        Ok(DemoView {
            svg,
            summary,
            stats: vec![
                stat("A₂", js::to_fixed(model::a2(n), 3)),
                stat("d₂", js::to_fixed(model::d2(n), 3)),
                stat("R̄", with_unit(&fixed(m.r_bar, d + 1), u)),
                stat(lang.pick("σ estimate (R̄/d₂)", "σ estimada (R̄/d₂)"), with_unit(&fixed(m.sigma_hat, d + 1), u)),
                stat(lang.pick("Chance per subgroup", "Probabilidad por subgrupo"), percent(chance)),
            ],
        })
    }
}

// ---- capability ---------------------------------------------------------------------------------

const PARTS: usize = 125;

/// Parts per million as text: whole numbers with commas from 100, one decimal below 100.
fn ppm_text(ppm: f64, lang: Lang) -> String {
    if ppm >= 100.0 {
        grouped(ppm, 0)
    } else if ppm >= 1.0 {
        fixed(ppm, 1)
    } else if ppm >= 0.01 {
        fixed(ppm, 2)
    } else {
        lang.pick("less than 0.01", "menos de 0.01").to_owned()
    }
}

#[derive(Clone)]
struct Capability {
    lsl: f64,
    usl: f64,
    target: f64,
    mean: f64,
    sigma: f64,
    mean_step: f64,
    sigma_step: f64,
    sigma_min: f64,
    sigma_max: f64,
    unit: String,
    x_label: String,
    z: Vec<f64>,
}

const CAPABILITY_KEYS: &[&str] = &["lsl", "usl", "target", "mean", "sigma", "unit", "xLabel", "seed"];

impl Capability {
    fn parse(read: &Reader) -> Result<Capability> {
        let lsl = read.number("lsl", 9.0, ANY)?;
        let usl = read.number("usl", 11.0, ANY)?;
        if lsl.partial_cmp(&usl) != Some(std::cmp::Ordering::Less) {
            return fail("\"lsl\" must be less than \"usl\"");
        }
        let tolerance = usl - lsl;
        let target = read.number("target", (lsl + usl) / 2.0, range(lsl, usl))?;
        let mean = read.number("mean", target, range(lsl, usl))?;
        let mean_step = fit_step(nice_step(tolerance / 100.0), tolerance, |_| lsl, &[("mean", mean)])?;
        // σ runs from tolerance/24 (Cp = 4) to tolerance/3 (Cp = 0.5), rounded inward to the slider's steps.
        let sigma_min_for = |step: f64| clean((tolerance / 24.0 / step - 1e-9).ceil() * step);
        let sigma_max_for = |step: f64| clean((tolerance / 3.0 / step + 1e-9).floor() * step);
        let base_step = nice_step(tolerance / 240.0);
        read.number("sigma", tolerance / 8.0, POSITIVE)?;
        let sigma = read.number("sigma", tolerance / 8.0, range(sigma_min_for(base_step), sigma_max_for(base_step)))?;
        let sigma_step = fit_step(base_step, tolerance / 3.0, sigma_min_for, &[("sigma", sigma)])?;
        Ok(Capability {
            lsl,
            usl,
            target,
            mean,
            sigma,
            mean_step,
            sigma_step,
            sigma_min: sigma_min_for(sigma_step),
            sigma_max: sigma_max_for(sigma_step),
            unit: read.text("unit", "")?,
            x_label: read.text("xLabel", "")?,
            z: model::normal_deviates(read.seed(39.0)?, PARTS),
        })
    }

    fn sliders(&self, lang: Lang) -> Vec<Slider> {
        let md = step_decimals(self.mean_step);
        let sd = step_decimals(self.sigma_step);
        let (unit_m, unit_s) = (self.unit.clone(), self.unit.clone());
        vec![
            Slider {
                name: "mean",
                label: lang.pick("Process mean", "Media del proceso"),
                min: self.lsl,
                max: self.usl,
                step: self.mean_step,
                value: snap(self.mean, self.lsl, self.mean_step),
                format: Rc::new(move |v| with_unit(&fixed(v, md), &unit_m)),
                at_most: None,
                at_least: None,
            },
            Slider {
                name: "sigma",
                label: lang.pick("Standard deviation (σ)", "Desviación estándar (σ)"),
                min: self.sigma_min,
                max: self.sigma_max,
                step: self.sigma_step,
                value: snap(self.sigma, self.sigma_min, self.sigma_step),
                format: Rc::new(move |v| with_unit(&fixed(v, sd), &unit_s)),
                at_most: None,
                at_least: None,
            },
        ]
    }

    fn view(&self, values: &Values, lang: Lang, title: &str, ids: &Ids) -> Result<DemoView> {
        let mu = on_slider(values, "mean", self.lsl, self.usl, self.mean_step);
        let sigma = on_slider(values, "sigma", self.sigma_min, self.sigma_max, self.sigma_step);
        let parts: Vec<f64> = self.z.iter().map(|z| mu + sigma * z).collect();
        let process = model::capability(self.lsl, self.usl, mu, sigma);
        let overall = model::capability(self.lsl, self.usl, model::mean(&parts), model::standard_deviation(&parts));
        let outside = parts.iter().filter(|x| **x < self.lsl || **x > self.usl).count();
        let tolerance = self.usl - self.lsl;
        let md = step_decimals(self.mean_step);
        let sd = step_decimals(self.sigma_step);
        let x_label =
            if self.x_label.is_empty() { labelled(lang.pick("Measurement", "Medición"), &self.unit) } else { self.x_label.clone() };
        let svg = chart(
            &obj(vec![
                ("type", text("histogram")),
                ("title", text(title)),
                ("values", nums(&parts)),
                ("bins", num(14.0)),
                ("lsl", num(self.lsl)),
                ("usl", num(self.usl)),
                ("target", num(self.target)),
                ("normal", obj(vec![("mean", num(mu)), ("sd", num(sigma))])),
                ("xMin", num(self.lsl - tolerance / 4.0)),
                ("xMax", num(self.usl + tolerance / 4.0)),
                ("xLabel", text(x_label)),
            ]),
            lang,
            ids,
        )?;
        let two = |v: f64| fixed(v, 2);
        let ppm = ppm_text(process.ppm, lang);
        let off_center = process.cp - process.cpk >= 0.005;
        let u = &self.unit;
        let distance = with_unit(&fixed((mu - (self.lsl + self.usl) / 2.0).abs(), md), u);
        let m = with_unit(&fixed(mu, md), u);
        let sg = with_unit(&fixed(sigma, sd), u);
        let summary = match lang {
            Lang::En => format!(
                "Process mean {m}, σ = {sg}: Cp = {} and Cpk = {}. The normal model expects {ppm} parts per million out of specification.{} In the {PARTS} simulated parts, Pp = {} and Ppk = {}, and {outside} {} outside the limits.",
                two(process.cp),
                two(process.cpk),
                if off_center {
                    format!(" Cpk is lower than Cp because the mean is {distance} from the middle of the specification.")
                } else {
                    String::new()
                },
                two(overall.cp),
                two(overall.cpk),
                if outside == 1 { "part falls" } else { "parts fall" }
            ),
            Lang::Es => format!(
                "Media del proceso {m}, σ = {sg}: Cp = {} y Cpk = {}. El modelo normal espera {ppm} partes por millón fuera de especificación.{} En las {PARTS} partes simuladas, Pp = {} y Ppk = {}, y {outside} {} fuera de los límites.",
                two(process.cp),
                two(process.cpk),
                if off_center {
                    format!(" Cpk es menor que Cp porque la media está a {distance} del centro de la especificación.")
                } else {
                    String::new()
                },
                two(overall.cp),
                two(overall.cpk),
                if outside == 1 { "parte queda" } else { "partes quedan" }
            ),
        };
        Ok(DemoView {
            svg,
            summary,
            stats: vec![
                stat("Cp", two(process.cp)),
                stat("Cpk", two(process.cpk)),
                stat("Pp", two(overall.cp)),
                stat("Ppk", two(overall.cpk)),
                stat(lang.pick("Expected PPM", "PPM esperadas"), ppm),
                stat(
                    match lang {
                        Lang::En => format!("Out of spec (of {PARTS})"),
                        Lang::Es => format!("Fuera de especificación (de {PARTS})"),
                    },
                    outside.to_string(),
                ),
            ],
        })
    }
}

// ---- normal-area --------------------------------------------------------------------------------

/// A probability as a percentage with two decimals, never 0% or 100% for an area that is not.
fn percent_text(p: f64) -> String {
    let pct = p * 100.0;
    if pct > 0.0 && pct < 0.005 {
        "<0.01%".to_owned()
    } else if (99.995..100.0).contains(&pct) {
        ">99.99%".to_owned()
    } else {
        format!("{}%", js::to_fixed(pct, 2))
    }
}

#[derive(Clone)]
struct NormalArea {
    mean: f64,
    sd: f64,
    min: f64,
    max: f64,
    lower: f64,
    upper: f64,
    step: f64,
    sd_step: f64,
    sd_min: f64,
    sd_max: f64,
    unit: String,
    x_label: String,
}

const NORMAL_AREA_KEYS: &[&str] = &["mean", "sd", "lower", "upper", "min", "max", "unit", "xLabel"];

impl NormalArea {
    fn parse(read: &Reader) -> Result<NormalArea> {
        let mean = read.number("mean", 0.0, ANY)?;
        let sd = read.number("sd", 1.0, POSITIVE)?;
        let min = read.number("min", mean - 4.0 * sd, ANY)?;
        let max = read.number("max", mean + 4.0 * sd, ANY)?;
        if min.partial_cmp(&max) != Some(std::cmp::Ordering::Less) {
            return fail("\"min\" must be less than \"max\"");
        }
        let span = max - min;
        // σ runs from range/40 to range/4, rounded inward to the slider's steps.
        let sd_min_for = |step: f64| clean((span / 40.0 / step - 1e-9).ceil() * step);
        let sd_max_for = |step: f64| clean((span / 4.0 / step + 1e-9).floor() * step);
        let base_sd_step = nice_step(span / 400.0);
        read.number("mean", 0.0, range(min, max))?;
        read.number("sd", 1.0, range(sd_min_for(base_sd_step), sd_max_for(base_sd_step)))?;
        let lower = read.number("lower", js::max(min, mean - sd), range(min, max))?;
        let upper = read.number("upper", js::min(max, mean + sd), range(min, max))?;
        if lower > upper {
            return fail("\"lower\" must not be more than \"upper\"");
        }
        let sd_step = fit_step(base_sd_step, span / 4.0, sd_min_for, &[("sd", sd)])?;
        let step = fit_step(nice_step(span / 160.0), span, |_| min, &[("mean", mean), ("lower", lower), ("upper", upper)])?;
        Ok(NormalArea {
            mean,
            sd,
            min,
            max,
            lower,
            upper,
            step,
            sd_step,
            sd_min: sd_min_for(sd_step),
            sd_max: sd_max_for(sd_step),
            unit: read.text("unit", "")?,
            x_label: read.text("xLabel", "")?,
        })
    }

    fn sliders(&self, lang: Lang) -> Vec<Slider> {
        let (decimals, sd_decimals) = (step_decimals(self.step), step_decimals(self.sd_step));
        let unit = self.unit.clone();
        let format: Format = Rc::new(move |v| with_unit(&fixed(v, decimals), &unit));
        let unit = self.unit.clone();
        let format_sd: Format = Rc::new(move |v| with_unit(&fixed(v, sd_decimals), &unit));
        let slider = |name, label, value: f64, at_most, at_least| Slider {
            name,
            label,
            min: self.min,
            max: self.max,
            step: self.step,
            value: snap(value, self.min, self.step),
            format: format.clone(),
            at_most,
            at_least,
        };
        vec![
            slider("mean", lang.pick("Mean (μ)", "Media (μ)"), self.mean, None, None),
            Slider {
                name: "sd",
                label: lang.pick("Standard deviation (σ)", "Desviación estándar (σ)"),
                min: self.sd_min,
                max: self.sd_max,
                step: self.sd_step,
                value: snap(self.sd, self.sd_min, self.sd_step),
                format: format_sd,
                at_most: None,
                at_least: None,
            },
            slider("lower", lang.pick("Lower bound (a)", "Límite inferior (a)"), self.lower, Some("upper"), None),
            slider("upper", lang.pick("Upper bound (b)", "Límite superior (b)"), self.upper, None, Some("lower")),
        ]
    }

    fn view(&self, values: &Values, lang: Lang, title: &str, ids: &Ids) -> Result<DemoView> {
        let mu = on_slider(values, "mean", self.min, self.max, self.step);
        let sd = on_slider(values, "sd", self.sd_min, self.sd_max, self.sd_step);
        let lower = on_slider(values, "lower", self.min, self.max, self.step);
        let upper = on_slider(values, "upper", self.min, self.max, self.step);
        let a = js::min(lower, upper);
        let b = js::max(lower, upper);
        let p = model::normal_area(mu, sd, a, b);
        let d = step_decimals(self.step);
        let x_label = if self.x_label.is_empty() { labelled("X", &self.unit) } else { self.x_label.clone() };
        let svg = chart(
            &obj(vec![
                ("type", text("curve")),
                ("title", text(title)),
                ("mean", num(mu)),
                ("sd", num(sd)),
                ("from", num(a)),
                ("to", num(b)),
                ("xMin", num(self.min)),
                ("xMax", num(self.max)),
                ("xLabel", text(x_label)),
            ]),
            lang,
            ids,
        )?;
        let f = |v: f64| fixed(v, d);
        let sd_text = fixed(sd, step_decimals(self.sd_step));
        let probability = if p > 0.0 && p < 0.00005 { "< 0.0001".to_owned() } else { format!("= {}", fixed(p, 4)) };
        let statement = format!("P({} ≤ X ≤ {}) {probability} ({})", f(a), f(b), percent_text(p));
        let za = fixed((a - mu) / sd, 2);
        let zb = fixed((b - mu) / sd, 2);
        let below = normal_cdf(a, mu, sd).unwrap_or(f64::NAN);
        let above = normal_cdf(-b, -mu, sd).unwrap_or(f64::NAN);
        let u = &self.unit;
        let summary = match lang {
            Lang::En => format!(
                "For a normal distribution with mean {} and σ = {}, {statement}. In z-scores, the bounds are z = {za} and z = {zb}.",
                with_unit(&f(mu), u),
                with_unit(&sd_text, u)
            ),
            Lang::Es => format!(
                "Para una distribución normal con media {} y σ = {}, {statement}. En valores z, los límites son z = {za} y z = {zb}.",
                with_unit(&f(mu), u),
                with_unit(&sd_text, u)
            ),
        };
        Ok(DemoView {
            svg,
            summary,
            stats: vec![
                stat(lang.pick("Below a", "Debajo de a"), percent_text(below)),
                stat(lang.pick("Between a and b", "Entre a y b"), percent_text(p)),
                stat(lang.pick("Above b", "Arriba de b"), percent_text(above)),
            ],
        })
    }
}

// ---- sample-means -------------------------------------------------------------------------------

const SAMPLES: usize = 400;
const MAX_SAMPLE: usize = 50;

#[derive(Clone)]
struct SampleMeans {
    mean: f64,
    n: f64,
    unit: String,
    x_label: String,
    draws: Vec<Vec<f64>>,
}

const SAMPLE_MEANS_KEYS: &[&str] = &["mean", "n", "unit", "xLabel", "seed"];

impl SampleMeans {
    fn parse(read: &Reader) -> Result<SampleMeans> {
        let mean = read.number("mean", 10.0, POSITIVE)?;
        Ok(SampleMeans {
            mean,
            n: read.number("n", 1.0, NumberCheck { integer: true, ..range(1.0, MAX_SAMPLE as f64) })?,
            unit: read.text("unit", "")?,
            x_label: read.text("xLabel", "")?,
            draws: model::exponential_draws(read.seed(3.0)?, mean, SAMPLES, MAX_SAMPLE),
        })
    }

    fn sliders(&self, lang: Lang) -> Vec<Slider> {
        vec![Slider {
            name: "n",
            label: lang.pick("Sample size (n)", "Tamaño de muestra (n)"),
            min: 1.0,
            max: MAX_SAMPLE as f64,
            step: 1.0,
            value: self.n,
            format: Rc::new(|v| format!("n = {}", js::number_to_string(v))),
            at_most: None,
            at_least: None,
        }]
    }

    fn view(&self, values: &Values, lang: Lang, title: &str, ids: &Ids) -> Result<DemoView> {
        let n = on_slider(values, "n", 1.0, MAX_SAMPLE as f64, 1.0) as usize;
        let means = model::sample_means(&self.draws, n);
        let se = self.mean / (n as f64).sqrt();
        let d = decimals_for(self.mean);
        let mu = fixed(self.mean, d);
        let x_label = if self.x_label.is_empty() {
            labelled(lang.pick("Sample mean", "Media de la muestra"), &self.unit)
        } else {
            self.x_label.clone()
        };
        let svg = chart(
            &obj(vec![
                ("type", text("histogram")),
                ("title", text(title)),
                ("values", nums(&means)),
                ("bins", num(24.0)),
                ("normal", obj(vec![("mean", num(self.mean)), ("sd", num(se))])),
                ("markers", Js::Array(vec![obj(vec![("value", num(self.mean)), ("label", text(format!("μ = {mu}")))])])),
                ("xMin", num(0.0)),
                ("xMax", num(4.0 * self.mean)),
                ("xLabel", text(x_label)),
            ]),
            lang,
            ids,
        )?;
        let u = &self.unit;
        let average = with_unit(&fixed(model::mean(&means), d + 1), u);
        let spread = with_unit(&fixed(model::standard_deviation(&means), d + 1), u);
        let error = with_unit(&fixed(se, d + 1), u);
        let skew = fixed(model::skewness(&means), 2);
        let population = format!("μ = {} {} σ = {}", with_unit(&mu, u), lang.pick("and", "y"), with_unit(&mu, u));
        let summary = match lang {
            Lang::En => format!(
                "{SAMPLES} samples of n = {n} from a skewed population with {population}. The sample means average {average} and their standard deviation is {spread}, close to the standard error σ/√n = {mu}/√{n} = {error}. Their skewness is {skew} (the population's is 2)."
            ),
            Lang::Es => format!(
                "{SAMPLES} muestras de n = {n} de una población sesgada con {population}. Las medias de las muestras promedian {average} y su desviación estándar es {spread}, cerca del error estándar σ/√n = {mu}/√{n} = {error}. Su asimetría es {skew} (la de la población es 2)."
            ),
        };
        Ok(DemoView {
            svg,
            summary,
            stats: vec![
                stat(lang.pick("Standard error σ/√n", "Error estándar σ/√n"), error),
                stat(lang.pick("SD of the means", "Desv. est. de las medias"), spread),
                stat(lang.pick("Skewness", "Asimetría"), skew),
            ],
        })
    }
}

// ---- correlation --------------------------------------------------------------------------------

const POINTS: usize = 50;

#[derive(Clone)]
struct Correlation {
    r: f64,
    x_label: String,
    y_label: String,
    x_mean: f64,
    x_sd: f64,
    y_mean: f64,
    y_sd: f64,
    seed: f64,
}

const CORRELATION_KEYS: &[&str] = &["r", "xLabel", "yLabel", "xMean", "xSd", "yMean", "ySd", "seed"];

impl Correlation {
    fn parse(read: &Reader) -> Result<Correlation> {
        Ok(Correlation {
            r: read.number("r", 0.5, NumberCheck { step: Some(0.05), ..range(-0.95, 0.95) })?,
            x_label: read.text("xLabel", "X")?,
            y_label: read.text("yLabel", "Y")?,
            x_mean: read.number("xMean", 0.0, ANY)?,
            x_sd: read.number("xSd", 1.0, POSITIVE)?,
            y_mean: read.number("yMean", 0.0, ANY)?,
            y_sd: read.number("ySd", 1.0, POSITIVE)?,
            seed: read.seed(7.0)?,
        })
    }

    fn sliders(&self, lang: Lang) -> Vec<Slider> {
        vec![Slider {
            name: "r",
            label: lang.pick("Correlation (r)", "Correlación (r)"),
            min: -0.95,
            max: 0.95,
            step: 0.05,
            value: snap(self.r, -0.95, 0.05),
            format: Rc::new(|v| format!("r = {}", fixed(v, 2))),
            at_most: None,
            at_least: None,
        }]
    }

    fn view(&self, values: &Values, lang: Lang, title: &str, ids: &Ids) -> Result<DemoView> {
        let r_setting = on_slider(values, "r", -0.95, 0.95, 0.05);
        let (px, py) = model::correlated_pairs(self.seed, POINTS, r_setting);
        let x: Vec<f64> = px.iter().map(|v| self.x_mean + self.x_sd * v).collect();
        let y: Vec<f64> = py.iter().map(|v| self.y_mean + self.y_sd * v).collect();
        let r = model::pearson(&x, &y);
        let (intercept, slope) = model::least_squares(&x, &y);
        let svg = chart(
            &obj(vec![
                ("type", text("scatter")),
                ("title", text(title)),
                ("x", nums(&x)),
                ("y", nums(&y)),
                ("fit", Js::Bool(true)),
                ("xLabel", text(self.x_label.as_str())),
                ("yLabel", text(self.y_label.as_str())),
            ]),
            lang,
            ids,
        )?;
        let r_text = fixed(r, 2);
        let r2 = fixed(r * r, 2);
        let share = format!("{}%", js::number_to_string(js::round(r * r * 100.0)));
        let flat = r.abs() < 0.005;
        let summary = match lang {
            Lang::En => format!(
                "r = {r_text}: {} R² = {r2}, so the least-squares line explains {share} of the variation in Y.",
                if flat {
                    "Y does not tend to rise or fall with X.".to_owned()
                } else {
                    format!("as X increases, Y tends to {}.", if r > 0.0 { "increase" } else { "decrease" })
                }
            ),
            Lang::Es => format!(
                "r = {r_text}: {} R² = {r2}, así que la recta de mínimos cuadrados explica el {share} de la variación de Y.",
                if flat {
                    "Y no tiende a subir ni a bajar con X.".to_owned()
                } else {
                    format!("cuando X aumenta, Y tiende a {}.", if r > 0.0 { "aumentar" } else { "disminuir" })
                }
            ),
        };
        let d = decimals_for(self.y_sd);
        let line = format!(
            "Y = {} {} {} X",
            fixed(intercept, d),
            if slope < 0.0 { MINUS } else { '+' },
            fixed(slope.abs(), decimals_for(self.y_sd / self.x_sd))
        );
        Ok(DemoView {
            svg,
            summary,
            stats: vec![stat("r", r_text), stat("R²", r2), stat(lang.pick("Least-squares line", "Recta de mínimos cuadrados"), line)],
        })
    }
}

// ---- The demo types -----------------------------------------------------------------------------

pub const DEMO_TYPES: [&str; 6] = ["control-shift", "xbar-subgroup", "capability", "normal-area", "sample-means", "correlation"];

#[derive(Clone)]
enum Settings {
    ControlShift(ControlShift),
    XbarSubgroup(XbarSubgroup),
    Capability(Capability),
    NormalArea(NormalArea),
    SampleMeans(SampleMeans),
    Correlation(Correlation),
}

/// A demo read from its description.
#[derive(Clone)]
pub struct Demo {
    pub kind: &'static str,
    pub title: String,
    /// The description as read, for the page's data-demo attribute.
    pub spec: Js,
    settings: Settings,
}

impl Demo {
    pub fn sliders(&self, lang: Lang) -> Vec<Slider> {
        match &self.settings {
            Settings::ControlShift(s) => s.sliders(lang),
            Settings::XbarSubgroup(s) => s.sliders(lang),
            Settings::Capability(s) => s.sliders(lang),
            Settings::NormalArea(s) => s.sliders(lang),
            Settings::SampleMeans(s) => s.sliders(lang),
            Settings::Correlation(s) => s.sliders(lang),
        }
    }

    /// The chart, summary and numbers for these slider values. `id` must be unique on the page.
    pub fn view(&self, values: &Values, lang: Lang, id: &str) -> Result<DemoView> {
        let ids = Ids { chart: format!("{id}-chart"), summary: format!("{id}-summary") };
        let title = &self.title;
        match &self.settings {
            Settings::ControlShift(s) => s.view(values, lang, title, &ids),
            Settings::XbarSubgroup(s) => s.view(values, lang, title, &ids),
            Settings::Capability(s) => s.view(values, lang, title, &ids),
            Settings::NormalArea(s) => s.view(values, lang, title, &ids),
            Settings::SampleMeans(s) => s.view(values, lang, title, &ids),
            Settings::Correlation(s) => s.view(values, lang, title, &ids),
        }
    }

    /// The sliders' starting values.
    pub fn start(&self, lang: Lang) -> Values {
        self.sliders(lang).into_iter().map(|s| (s.name.to_owned(), s.value)).collect()
    }
}

/// Reads a demo's JSON text. Fails naming what is wrong.
pub fn parse_demo(json_text: &str) -> Result<Demo> {
    let raw = json::parse(json_text).map_err(|message| DemoError(format!("not valid JSON ({message})")))?;
    parse_demo_value(raw)
}

/// Reads a demo's description already parsed.
pub fn parse_demo_value(raw: Js) -> Result<Demo> {
    let Js::Object(entries) = &raw else { return fail("must be a JSON object") };
    let kind = match raw.get("type") {
        Some(Js::String(kind)) => DEMO_TYPES.iter().copied().find(|t| t == kind),
        _ => None,
    };
    let Some(kind) = kind else { return fail(format!("\"type\" must be one of {}", DEMO_TYPES.join(", "))) };
    let keys = match kind {
        "control-shift" => CONTROL_SHIFT_KEYS,
        "xbar-subgroup" => XBAR_SUBGROUP_KEYS,
        "capability" => CAPABILITY_KEYS,
        "normal-area" => NORMAL_AREA_KEYS,
        "sample-means" => SAMPLE_MEANS_KEYS,
        _ => CORRELATION_KEYS,
    };
    let title = match raw.get("title") {
        Some(Js::String(title)) if !js::trim(title).is_empty() => title.clone(),
        _ => return fail("\"title\" is required"),
    };
    let mut allowed = vec!["type", "title"];
    allowed.extend_from_slice(keys);
    for (key, _) in json::ordered(entries) {
        if !allowed.contains(&key.as_str()) {
            return fail(format!("unknown setting \"{key}\" for a {kind} demo; the settings are {}", allowed[1..].join(", ")));
        }
    }
    let read = Reader { raw: &raw };
    let settings = match kind {
        "control-shift" => Settings::ControlShift(ControlShift::parse(&read)?),
        "xbar-subgroup" => Settings::XbarSubgroup(XbarSubgroup::parse(&read)?),
        "capability" => Settings::Capability(Capability::parse(&read)?),
        "normal-area" => Settings::NormalArea(NormalArea::parse(&read)?),
        "sample-means" => Settings::SampleMeans(SampleMeans::parse(&read)?),
        _ => Settings::Correlation(Correlation::parse(&read)?),
    };
    Ok(Demo { kind, title, spec: raw.clone(), settings })
}

/// The inside of a demo's <dl> of numbers.
pub fn stats_html(stats: &[Stat]) -> String {
    stats.iter().map(|s| format!("<div><dt>{}</dt><dd>{}</dd></div>", esc(&s.label), esc(&s.value))).collect()
}

/// The HTML of a demo with its starting settings: the chart, the sliders (hidden until the script
/// starts them), the numbers and the summary. `id` must be unique on the page. Gives the HTML and
/// the demo's title.
pub fn render_demo(json_text: &str, lang: Lang, id: &str) -> Result<(String, String)> {
    let demo = parse_demo(json_text)?;
    let sliders = demo.sliders(lang);
    let view = demo.view(&demo.start(lang), lang, id)?;
    let controls: Vec<String> = sliders
        .iter()
        .map(|s| {
            let input = format!("{id}-{}", s.name);
            let shown = esc(&(s.format)(s.value));
            format!(
                "<div class=\"demo__control\"><label for=\"{input}\">{}</label><input type=\"range\" id=\"{input}\" name=\"{}\" min=\"{}\" max=\"{}\" step=\"{}\" value=\"{}\" aria-valuetext=\"{shown}\"><output for=\"{input}\" id=\"{input}-value\" aria-live=\"off\">{shown}</output></div>",
                esc(s.label),
                s.name,
                attr(s.min),
                attr(s.max),
                attr(s.step),
                attr(s.value)
            )
        })
        .collect();
    let html = format!(
        "<figure class=\"demo demo--{kind}\" id=\"{id}\" data-lang=\"{lang}\" data-demo=\"{spec}\">\n<figcaption class=\"demo__title\">{title}</figcaption>\n<div class=\"demo__chart\">{svg}</div>\n{key}<div class=\"demo__controls\" role=\"group\" aria-label=\"{settings}\" hidden>\n{controls}\n<button type=\"button\" class=\"demo__reset\">{reset}</button>\n</div>\n<dl class=\"demo__stats\">{stats}</dl>\n<p class=\"demo__summary\" id=\"{id}-summary\" aria-live=\"polite\">{summary}</p>\n</figure>\n",
        kind = demo.kind,
        lang = lang.code(),
        spec = esc(&json::stringify(&demo.spec)),
        title = esc(&demo.title),
        svg = view.svg,
        key = key_html(demo.kind, lang),
        settings = esc(ui_settings(lang)),
        controls = controls.join("\n"),
        reset = esc(ui_reset(lang)),
        stats = stats_html(&view.stats),
        summary = esc(&view.summary),
    );
    Ok((html, demo.title))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_numbers_as_v1() {
        assert_eq!(fixed(-0.001, 2), "0.00");
        assert_eq!(fixed(-1.5, 1), "−1.5");
        assert_eq!(signed(0.0, 1), "0.0");
        assert_eq!(signed(0.25, 2), "+0.25");
        assert_eq!(grouped(1234567.0, 0), "1,234,567");
        assert_eq!(grouped(-1234.5, 1), "−1,234.5");
        assert_eq!(grouped(123.0, 0), "123");
        assert_eq!(format_points(&[0, 4, 5, 6, 7, 9], Lang::En), "points 1, 5–8, and 10");
        assert_eq!(format_points(&[2], Lang::Es), "el punto 3");
        assert_eq!(finer(0.1), 0.05);
        assert_eq!(finer(0.05), 0.025);
        assert_eq!(finer(0.025), 0.02);
        assert_eq!(nice_step(0.023), 0.025);
    }

    #[test]
    fn names_what_is_wrong() {
        let error = |json: &str| parse_demo(json).err().map(|DemoError(m)| m);
        assert_eq!(error(r#"{"type":"capability","title":"T","lsl":2,"usl":1}"#).as_deref(), Some("\"lsl\" must be less than \"usl\""));
        assert_eq!(
            error(r#"{"type":"correlation","title":"T","r":0.33}"#).as_deref(),
            Some("\"r\" must be a number from -0.95 to 0.95 in steps of 0.05")
        );
        assert_eq!(
            error(r#"{"type":"correlation","title":"T","q":1}"#).as_deref(),
            Some("unknown setting \"q\" for a correlation demo; the settings are title, r, xLabel, yLabel, xMean, xSd, yMean, ySd, seed")
        );
        assert_eq!(
            error(r#"{"type":"pie","title":"T"}"#).as_deref(),
            Some("\"type\" must be one of control-shift, xbar-subgroup, capability, normal-area, sample-means, correlation")
        );
    }

    #[test]
    fn draws_every_type() {
        for kind in DEMO_TYPES {
            let (html, title) = render_demo(&format!(r#"{{"type":"{kind}","title":"A demo"}}"#), Lang::En, "d1").unwrap();
            assert_eq!(title, "A demo");
            assert!(html.contains("<svg"), "{kind}");
        }
    }
}
