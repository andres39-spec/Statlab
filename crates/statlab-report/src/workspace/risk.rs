//! The drawings of the workspace's risk tools: an FMEA's failure modes ranked by RPN, each bar
//! colored by its action priority with a mark at the RPN after the action; and a Monte Carlo
//! simulation's output as a histogram against its specification limits, with each input's share of
//! the output's variation beneath it. The control plan is a form and a table, with no drawing.

use crate::charts::axes::{Decimal, clip, nice_ticks, text_width};
use crate::charts::capability::{CapabilityHistogramInput, HistogramNames, SpecLimits, capability_histogram};
use crate::charts::histogram::Bins;
use crate::charts::shapes::{Anchor, ColorRole, Drawing, Kind, Shape};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::workspace::simulate::{Simulation, simulated};
use statlab_data::workspace::tools::risk::{priority, rating, rpn, rpn_after};
use statlab_data::workspace::{rows, txt};

/// A risk tool's drawing, or `None` for a tool with none.
pub fn draw(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match kind {
        "dfmea" | "pfmea" => fmea_drawing(kind, data, lang),
        "monte-carlo" => monte_carlo_drawing(data, lang),
        _ => super::lock::draw(kind, data, lang),
    }
}

const FONT: f64 = 12.0;
const WIDTH: f64 = 640.0;
/// The room for the bars' names, left of the bars.
const LABELS: f64 = 230.0;
const ROW: f64 = 22.0;
/// Bars drawn; the rest are counted under the chart (the table lists them all).
const SHOWN: usize = 25;

fn say(lang: &str, en: &str, es: &str) -> String {
    if lang == "es" { es.to_owned() } else { en.to_owned() }
}

/// A number with at most `digits` significant digits, as a label.
fn short(value: f64, digits: usize) -> String {
    if value.is_finite() { js::to_precision_number(value, digits) } else { super::NO_VALUE.to_owned() }
}

struct Bar {
    label: String,
    value: f64,
    /// The value written at the bar's end.
    text: String,
    color: ColorRole,
    tip: String,
    /// A second value marked across the bar, with its tooltip.
    mark: Option<(f64, String)>,
}

struct Panel {
    title: String,
    axis_title: String,
    /// A legend under the title: each name and its color.
    legend: Vec<(String, ColorRole)>,
    bars: Vec<Bar>,
    /// The line under the chart for the bars left out.
    more: Option<String>,
}

/// Horizontal bars from a common zero, top to bottom in the order given, on a round scale, from
/// `top` down; and the panel's height.
fn bars_panel(panel: &Panel, width: f64, top: f64) -> (Vec<Shape>, f64) {
    let mut shapes = vec![
        Shape::text(width / 2.0, top + FONT * 1.3, clip(&panel.title, width - 8.0, FONT), ColorRole::Text)
            .anchor(Anchor::Middle)
            .bold(true),
    ];
    let mut y = top + FONT * 2.4;
    if !panel.legend.is_empty() {
        let small = FONT * 0.92;
        let widths: Vec<f64> = panel.legend.iter().map(|(name, _)| 18.0 + text_width(name, small)).collect();
        let mut x = width / 2.0 - (widths.iter().sum::<f64>() + 16.0 * (widths.len() as f64 - 1.0)) / 2.0;
        for ((name, color), w) in panel.legend.iter().zip(&widths) {
            shapes.push(Shape::rect(x, y + 1.0, 12.0, 10.0, Some(*color), *color, 1.0).part("legend"));
            shapes.push(Shape::text(x + 18.0, y + 10.0, name.clone(), ColorRole::Text).size(small));
            x += w + 16.0;
        }
        y += FONT * 1.6;
    }
    let left = LABELS;
    let right = width - 56.0;
    let largest = panel.bars.iter().flat_map(|bar| [Some(bar.value), bar.mark.as_ref().map(|m| m.0)]).flatten().fold(0.0, f64::max);
    let ticks = nice_ticks(0.0, if largest > 0.0 { largest } else { 1.0 }, 5.0, false);
    let hi = ticks.ticks.last().copied().filter(|hi| *hi > 0.0).unwrap_or(1.0);
    let x = |value: f64| left + (value / hi) * (right - left);
    let plot_top = y;
    let plot_bottom = plot_top + panel.bars.len() as f64 * ROW;
    for tick in &ticks.ticks {
        shapes.push(Shape::line(x(*tick), plot_top, x(*tick), plot_bottom, ColorRole::Grid, 1.0).part("grid"));
        let label = js::to_fixed(*tick, ticks.decimals);
        shapes.push(Shape::text(x(*tick), plot_bottom + FONT + 4.0, label, ColorRole::Muted).anchor(Anchor::Middle).size(FONT * 0.92));
    }
    shapes.push(Shape::line(left, plot_bottom, right, plot_bottom, ColorRole::Axis, 1.0).part("axis"));
    shapes.push(Shape::line(left, plot_top, left, plot_bottom, ColorRole::Axis, 1.0).part("axis"));
    for (i, bar) in panel.bars.iter().enumerate() {
        let row_top = plot_top + i as f64 * ROW;
        let middle = row_top + ROW / 2.0;
        shapes.push(
            Shape::text(left - 8.0, middle + FONT * 0.35, clip(&bar.label, left - 16.0, FONT), ColorRole::Text)
                .anchor(Anchor::End)
                .part("bar-label"),
        );
        let end = x(bar.value);
        shapes.push(
            Shape::rect(left, row_top + 4.0, end - left, ROW - 8.0, Some(bar.color), bar.color, 1.0).part("bar").tip(bar.tip.clone()),
        );
        shapes.push(Shape::text(end + 4.0, middle + FONT * 0.35, bar.text.clone(), ColorRole::Text).size(FONT * 0.92).part("bar-value"));
        if let Some((value, tip)) = &bar.mark {
            let at = x(*value);
            shapes.push(Shape::line(at, row_top + 1.0, at, row_top + ROW - 1.0, ColorRole::Text, 2.5).part("after").tip(tip.clone()));
        }
    }
    let mut bottom = plot_bottom + FONT * 2.6;
    shapes.push(Shape::text((left + right) / 2.0, bottom, panel.axis_title.clone(), ColorRole::Text).anchor(Anchor::Middle));
    if let Some(more) = &panel.more {
        bottom += FONT * 1.6;
        shapes.push(Shape::text(left, bottom, more.clone(), ColorRole::Muted).size(FONT * 0.92).part("more"));
    }
    (shapes, bottom + FONT - top)
}

/// The words for an action priority.
fn priority_name(level: f64, lang: &str) -> String {
    match level as u8 {
        3 => say(lang, "high", "alta"),
        2 => say(lang, "medium", "media"),
        _ => say(lang, "low", "baja"),
    }
}

fn priority_color(level: f64) -> ColorRole {
    match level as u8 {
        3 => ColorRole::Limit,
        2 => ColorRole::Series5,
        _ => ColorRole::Point,
    }
}

/// An FMEA's failure modes with an RPN, highest first, each bar colored by its action priority,
/// with a mark at its RPN after the action; `None` when no row is rated.
fn fmea_drawing(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    let first = if kind == "dfmea" { "item" } else { "step" };
    let mut rated: Vec<(usize, &Js, f64)> =
        rows(data, "rows").iter().enumerate().filter_map(|(i, row)| Some((i, row, rpn(row, data)?))).collect();
    if rated.is_empty() {
        return None;
    }
    // Highest first; equal RPNs in the table's order.
    rated.sort_by(|a, b| b.2.total_cmp(&a.2));
    let count = rated.len();
    let bars: Vec<Bar> = rated
        .iter()
        .take(SHOWN)
        .map(|(i, row, value)| {
            let parts: Vec<&str> = [txt(row, first), txt(row, "mode")].into_iter().map(str::trim).filter(|t| !t.is_empty()).collect();
            let label = if parts.is_empty() {
                let cause = txt(row, "cause").trim();
                if cause.is_empty() { format!("{} {}", say(lang, "Row", "Fila"), i + 1) } else { cause.to_owned() }
            } else {
                parts.join(" · ")
            };
            let level = priority(row, data).unwrap_or(1.0);
            let ratings = |key| rating(row, key).map_or(String::new(), |r| r.to_string());
            let tip = format!(
                "{label}: {} {value} (S {} × O {} × D {}), {} {}",
                say(lang, "RPN", "NPR"),
                ratings("severity"),
                ratings("occurrence"),
                ratings("detection"),
                say(lang, "priority", "prioridad"),
                priority_name(level, lang)
            );
            let mark = rpn_after(row, data)
                .map(|after| (after, format!("{label}: {} {after}", say(lang, "RPN after the action", "NPR después de la acción"))));
            Bar { label, value: *value, text: value.to_string(), color: priority_color(level), tip, mark }
        })
        .collect();
    let any_after = bars.iter().any(|bar| bar.mark.is_some());
    let more = (count > SHOWN).then(|| {
        let left = count - SHOWN;
        say(lang, &format!("+{left} more rows; the table lists them all."), &format!("+{left} filas más; la tabla las muestra todas."))
    });
    let mut axis_title = say(lang, "Risk priority number (S × O × D)", "Número de prioridad de riesgo (S × O × D)");
    if any_after {
        axis_title.push_str(&say(lang, "; the dark mark is the RPN after the action", "; la marca oscura es el NPR después de la acción"));
    }
    let panel = Panel {
        title: say(lang, "Failure modes by risk priority number", "Modos de falla por número de prioridad de riesgo"),
        axis_title,
        legend: [3.0, 2.0, 1.0]
            .into_iter()
            .map(|level| (format!("{} {}", say(lang, "Priority", "Prioridad"), priority_name(level, lang)), priority_color(level)))
            .collect(),
        bars,
        more,
    };
    let (shapes, height) = bars_panel(&panel, WIDTH, 0.0);
    let label = say(
        lang,
        &format!("Bar chart of the risk priority numbers of {count} failure modes, highest first, each colored by its action priority"),
        &format!(
            "Gráfica de barras de los números de prioridad de riesgo de {count} modos de falla, del más alto al más bajo, cada uno coloreado según su prioridad de acción"
        ),
    );
    Some(Drawing { width: WIDTH, height: js::round(height), label, font_size: FONT, shapes })
}

/// Equal-width bins over the values: about 2·n^⅓ of them (Rice's rule), from 10 to 60.
fn bins(values: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if hi.partial_cmp(&lo) != Some(std::cmp::Ordering::Greater) {
        return (vec![lo - 0.5, lo + 0.5], vec![values.len() as f64]);
    }
    let k = (2.0 * (values.len() as f64).cbrt()).ceil().clamp(10.0, 60.0) as usize;
    let width = (hi - lo) / k as f64;
    let edges: Vec<f64> = (0..=k).map(|i| if i == k { hi } else { lo + i as f64 * width }).collect();
    let mut counts = vec![0.0; k];
    for x in values {
        let i = (((x - lo) / width).floor() as usize).min(k - 1);
        counts[i] += 1.0;
    }
    (edges, counts)
}

/// A shape moved down by `dy`.
fn lowered(shape: Shape, dy: f64) -> Shape {
    let kind = match shape.kind {
        Kind::Line { x1, y1, x2, y2, color, width, dash } => Kind::Line { x1, y1: y1 + dy, x2, y2: y2 + dy, color, width, dash },
        Kind::Rect { x, y, w, h, fill, color, width } => Kind::Rect { x, y: y + dy, w, h, fill, color, width },
        Kind::Polygon { points, fill, color, width } => {
            Kind::Polygon { points: points.into_iter().map(|[x, y]| [x, y + dy]).collect(), fill, color, width }
        }
        Kind::Path { points, color, width, dash } => {
            Kind::Path { points: points.into_iter().map(|[x, y]| [x, y + dy]).collect(), color, width, dash }
        }
        Kind::Circle { cx, cy, r, fill, color, width } => Kind::Circle { cx, cy: cy + dy, r, fill, color, width },
        Kind::Text { x, y, text, color, anchor, bold, size, rotate } => {
            Kind::Text { x, y: y + dy, text, color, anchor, bold, size, rotate }
        }
    };
    Shape { kind, ..shape }
}

/// The simulation's output: its histogram against the specification limits, and each input's
/// share of the output's variation beneath it; `None` when the simulation cannot run.
fn monte_carlo_drawing(data: &Js, lang: &str) -> Option<Drawing> {
    let sim = simulated(data).ok()?;
    Some(simulation_drawing(&sim, txt(data, "unit").trim(), lang))
}

fn simulation_drawing(sim: &Simulation, unit: &str, lang: &str) -> Drawing {
    let name = if sim.output.is_empty() { say(lang, "Output", "Salida") } else { sim.output.clone() };
    let x_title = if unit.is_empty() { name.clone() } else { format!("{name} ({unit})") };
    let (edges, counts) = bins(&sim.values);
    let summary = &sim.summary;
    let runs_word = say(lang, "runs", "corridas");
    let tip = |low: f64, high: f64, count: f64| format!("{} – {}: {count} {runs_word}", short(low, 6), short(high, 6));
    let n = sim.values.len();
    let mean = short(summary.mean, 6);
    let sd = summary.sd.map_or(String::from("—"), |s| short(s, 4));
    let histogram = capability_histogram(&CapabilityHistogramInput {
        spec: SpecLimits { lsl: summary.lsl, usl: summary.usl, target: None },
        title: say(lang, &format!("{name}: {n} simulated values"), &format!("{name}: {n} valores simulados")),
        x_title: Some(x_title),
        y_title: say(lang, "Runs", "Corridas"),
        label: say(
            lang,
            &format!("Histogram of {n} simulated values of {name}, mean {mean}, standard deviation {sd}, with the specification limits"),
            &format!(
                "Histograma de {n} valores simulados de {name}, media {mean}, desviación estándar {sd}, con los límites de especificación"
            ),
        ),
        bins: Bins { edges: &edges, counts: &counts },
        n: n as f64,
        // The output need not be normal, so no normal curve is drawn over it.
        mean: None,
        within: None,
        overall: None,
        names: HistogramNames {
            lsl: say(lang, "LSL", "LIE"),
            usl: say(lang, "USL", "LSE"),
            target: String::new(),
            within: String::new(),
            overall: String::new(),
        },
        tip: &tip,
        decimal: Decimal::Point,
        width: Some(WIDTH),
        height: Some(360.0),
    });
    let mut shares: Vec<(&str, f64)> = sim.contributions.iter().filter_map(|c| Some((c.name.as_str(), c.percent?))).collect();
    if shares.is_empty() {
        return histogram;
    }
    // Largest first; equal shares in the inputs' order.
    shares.sort_by(|a, b| b.1.total_cmp(&a.1));
    let count = shares.len();
    let bars = shares
        .iter()
        .take(SHOWN)
        .map(|(input, percent)| {
            let text = format!("{}%", js::to_fixed(*percent, 1));
            Bar {
                label: (*input).to_owned(),
                value: *percent,
                tip: say(
                    lang,
                    &format!("{input}: {text} of the variation of {name}"),
                    &format!("{input}: {text} de la variación de {name}"),
                ),
                text,
                color: ColorRole::Point,
                mark: None,
            }
        })
        .collect();
    let more = (count > SHOWN).then(|| {
        let left = count - SHOWN;
        say(lang, &format!("+{left} more inputs; the table lists them all."), &format!("+{left} entradas más; la tabla las muestra todas."))
    });
    let panel = Panel {
        title: say(lang, &format!("What drives the variation of {name}"), &format!("Qué explica la variación de {name}")),
        axis_title: say(lang, "Share of the output's variation, %", "Parte de la variación de la salida, %"),
        legend: Vec::new(),
        bars,
        more,
    };
    let (shapes, height) = bars_panel(&panel, WIDTH, 0.0);
    let top = histogram.height + 8.0;
    let mut all = histogram.shapes;
    all.extend(shapes.into_iter().map(|shape| lowered(shape, top)));
    let label = format!(
        "{}. {}",
        histogram.label,
        say(
            lang,
            "Below it, each input's share of the output's variation.",
            "Debajo, la parte de la variación de la salida que aporta cada entrada."
        )
    );
    Drawing { width: WIDTH, height: js::round(top + height), label, font_size: FONT, shapes: all }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::{PRINT_PALETTE, drawing_to_svg};
    use statlab_data::json;

    fn js(text: &str) -> Js {
        json::parse(text).unwrap()
    }

    fn parts<'a>(drawing: &'a Drawing, part: &str) -> Vec<&'a Shape> {
        drawing.shapes.iter().filter(|shape| shape.is_part(part)).collect()
    }

    fn text_of(shape: &Shape) -> &str {
        match &shape.kind {
            Kind::Text { text, .. } => text,
            _ => "",
        }
    }

    fn rect(shape: &Shape) -> (f64, f64, Option<ColorRole>) {
        match shape.kind {
            Kind::Rect { x, w, fill, .. } => (x, w, fill),
            _ => panic!("not a bar"),
        }
    }

    #[test]
    fn an_fmea_ranks_its_failure_modes_by_rpn_colored_by_priority() {
        // RPNs: 8·5·6 = 240 (medium), 9·4·2 = 72 (high), 10·8·8 = 640 (high, after O 2: 160),
        // 3·5·10 = 150 (low); a row without ratings is left out. Ranked: 640, 240, 150, 72.
        let data = js(r#"{"process":"Molding","rows":[
            {"step":"Mold","mode":"Short shot","severity":8,"occurrence":5,"detection":6},
            {"step":"Mold","mode":"Burn mark","severity":9,"occurrence":4,"detection":2},
            {"step":"Pack","mode":"Wrong label","severity":10,"occurrence":8,"detection":8,"occurrenceAfter":2},
            {"step":"","mode":"","cause":"Dust","severity":3,"occurrence":5,"detection":10},
            {"step":"Pack","mode":"Crushed box"}]}"#);
        let drawing = draw("pfmea", &data, "en").unwrap();
        let labels: Vec<&str> = parts(&drawing, "bar-label").into_iter().map(text_of).collect();
        assert_eq!(labels, ["Pack · Wrong label", "Mold · Short shot", "Dust", "Mold · Burn mark"]);
        let values: Vec<&str> = parts(&drawing, "bar-value").into_iter().map(text_of).collect();
        assert_eq!(values, ["640", "240", "150", "72"]);
        let bars: Vec<(f64, f64, Option<ColorRole>)> = parts(&drawing, "bar").into_iter().map(rect).collect();
        let colors: Vec<_> = bars.iter().map(|bar| bar.2).collect();
        assert_eq!(colors, [Some(ColorRole::Limit), Some(ColorRole::Series5), Some(ColorRole::Point), Some(ColorRole::Limit)]);
        // The scale runs 0 to 700 (round ticks past 640), so each bar's length is RPN/700 of the plot.
        let (left, longest, _) = bars[0];
        assert_eq!(left, LABELS);
        assert!((bars[1].1 / longest - 240.0 / 640.0).abs() < 1e-12);
        // One mark at the revised RPN, 160, a quarter of the way along the first bar.
        let after = parts(&drawing, "after");
        assert_eq!(after.len(), 1);
        let Kind::Line { x1, .. } = after[0].kind else { panic!() };
        assert!(((x1 - left) / longest - 160.0 / 640.0).abs() < 1e-12);
        assert!(after[0].tip.as_deref().unwrap().contains("160"));
        assert_eq!(parts(&drawing, "legend").len(), 3);
        assert!(drawing.label.contains("4 failure modes"));
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        assert!(svg.contains("Pack · Wrong label") && svg.contains("priority high"));
        // In Spanish, a DFMEA names its rows by item.
        let dfmea = js(r#"{"rows":[{"item":"Latch","mode":"Breaks","severity":7,"occurrence":6,"detection":3}]}"#);
        let drawing = draw("dfmea", &dfmea, "es").unwrap();
        assert_eq!(parts(&drawing, "bar-label").into_iter().map(text_of).collect::<Vec<_>>(), ["Latch · Breaks"]);
        assert!(drawing.label.starts_with("Gráfica de barras") && drawing.shapes.iter().any(|s| text_of(s) == "Prioridad alta"));
        // Nothing rated: no drawing; the control plan has none.
        assert!(draw("pfmea", &js(r#"{"rows":[{"mode":"x"}]}"#), "en").is_none());
        assert!(draw("control-plan", &js(r#"{"rows":[]}"#), "en").is_none());
    }

    #[test]
    fn a_long_fmea_counts_the_rows_it_leaves_out() {
        let rows: Vec<String> =
            (1..=30).map(|i| format!(r#"{{"mode":"M{i}","severity":{},"occurrence":5,"detection":5}}"#, 1 + i % 10)).collect();
        let data = js(&format!(r#"{{"rows":[{}]}}"#, rows.join(",")));
        let drawing = draw("pfmea", &data, "en").unwrap();
        assert_eq!(parts(&drawing, "bar").len(), SHOWN);
        assert_eq!(parts(&drawing, "more").into_iter().map(text_of).collect::<Vec<_>>(), ["+5 more rows; the table lists them all."]);
    }

    #[test]
    fn bins_cover_the_values() {
        // 1000 values 0, 1, …, 999: 2·1000^⅓ = 20 bins of width 999/20 = 49.95. The first holds 0 to 49
        // (49/49.95 < 1), 50 values; the last starts at 19·49.95 = 949.05 and holds 950 to 999 with
        // the largest value itself, 50 values too.
        let values: Vec<f64> = (0..1000).map(f64::from).collect();
        let (edges, counts) = bins(&values);
        assert_eq!((edges.len(), counts.len()), (21, 20));
        assert_eq!((edges[0], edges[20]), (0.0, 999.0));
        assert_eq!(counts.iter().sum::<f64>(), 1000.0);
        assert_eq!(counts[0], 50.0);
        // All equal: one bin a unit wide.
        assert_eq!(bins(&[3.0, 3.0]), (vec![2.5, 3.5], vec![2.0]));
    }

    #[test]
    fn a_simulation_draws_its_histogram_and_what_drives_it() {
        // X ~ N(10, 1), Y ~ N(5, 2): Y carries about 80% of the variation of X + Y, so it comes first.
        let data = js(r#"{"output":"Gap","unit":"mm","formula":"X + Y","runs":2000,"seed":5,"lsl":10,"usl":20,"inputs":[
            {"name":"X","distribution":"normal","p1":10,"p2":1},{"name":"Y","distribution":"normal","p1":5,"p2":2}]}"#);
        let drawing = draw("monte-carlo", &data, "en").unwrap();
        let counted: f64 = parts(&drawing, "bar")
            .iter()
            .filter_map(|bar| bar.tip.as_deref().filter(|tip| tip.ends_with(" runs")))
            .map(|tip| tip.rsplit(": ").next().unwrap().trim_end_matches(" runs").parse::<f64>().unwrap())
            .sum();
        assert_eq!(counted, 2000.0, "the histogram's bars count every run");
        assert_eq!(parts(&drawing, "spec").len(), 2);
        let labels: Vec<&str> = parts(&drawing, "bar-label").into_iter().map(text_of).collect();
        assert_eq!(labels, ["Y", "X"]);
        let shares: Vec<f64> =
            parts(&drawing, "bar-value").into_iter().map(|s| text_of(s).trim_end_matches('%').parse::<f64>().unwrap()).collect();
        assert!((shares[0] - 80.0).abs() < 4.0 && (shares[0] + shares[1] - 100.0).abs() < 0.11, "{shares:?}");
        // The shares sit below the histogram, whose own shapes stay above it.
        let Kind::Text { y, .. } = parts(&drawing, "bar-label")[0].kind else { panic!() };
        assert!(y > 360.0 && drawing.height > y);
        assert!(drawing.shapes.iter().any(|s| text_of(s) == "Gap (mm)"));
        assert!(drawing.label.contains("2000 simulated values of Gap"));
        let es = draw("monte-carlo", &data, "es").unwrap();
        assert!(es.shapes.iter().any(|s| text_of(s) == "LIE") && es.label.starts_with("Histograma"));
        // A simulation that cannot run has no drawing.
        assert!(draw("monte-carlo", &js(r#"{"formula":"X","inputs":[]}"#), "en").is_none());
    }

    #[test]
    fn a_constant_output_draws_its_histogram_alone() {
        let data = js(r#"{"formula":"2","runs":10,"inputs":[{"name":"X","distribution":"uniform","p1":0,"p2":1}]}"#);
        let drawing = draw("monte-carlo", &data, "en").unwrap();
        assert!(parts(&drawing, "bar-label").is_empty());
        assert_eq!(drawing.height, 360.0);
    }

    #[test]
    fn a_lowered_shape_moves_down_only() {
        let shapes = [
            Shape::line(1.0, 2.0, 3.0, 4.0, ColorRole::Box, 1.0),
            Shape::rect(1.0, 2.0, 3.0, 4.0, None, ColorRole::Box, 1.0),
            Shape::polygon(vec![[1.0, 2.0]], ColorRole::Box, ColorRole::Box, 1.0),
            Shape::path(vec![[1.0, 2.0]], ColorRole::Box, 1.0),
            Shape::circle(1.0, 2.0, 3.0, None, ColorRole::Box, 1.0),
            Shape::text(1.0, 2.0, "a", ColorRole::Text),
        ];
        let moved: Vec<Shape> = shapes.iter().cloned().map(|shape| lowered(shape, 10.0)).collect();
        assert_eq!(moved[0], Shape::line(1.0, 12.0, 3.0, 14.0, ColorRole::Box, 1.0));
        assert_eq!(moved[1], Shape::rect(1.0, 12.0, 3.0, 4.0, None, ColorRole::Box, 1.0));
        assert_eq!(moved[2], Shape::polygon(vec![[1.0, 12.0]], ColorRole::Box, ColorRole::Box, 1.0));
        assert_eq!(moved[3], Shape::path(vec![[1.0, 12.0]], ColorRole::Box, 1.0));
        assert_eq!(moved[4], Shape::circle(1.0, 12.0, 3.0, None, ColorRole::Box, 1.0));
        assert_eq!(moved[5], Shape::text(1.0, 12.0, "a", ColorRole::Text));
    }
}
