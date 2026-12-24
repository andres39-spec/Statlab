//! The drawings of the workspace's lean tools: the stations' times against takt time, a changeover
//! before and after, the 5S audits' scores, and the standard work combination chart. Their numbers
//! come from statlab-data's own functions, the ones that work out the tools' computed fields.

use super::count_of;
use crate::charts::axes::{AxisSpec, Decimal, FrameOptions, clip, format_tick, frame, max_of, nice_ticks, text_width};
use crate::charts::bar_chart::{BarChartInput, BarSeries, bar_chart_drawing};
use crate::charts::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Drawing, Shape};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::workspace::tools::lean::{
    FIVE_S, bottleneck, changeover, combination, cycle_time, overall_score, s_score, station_times, takt, time_unit,
};
use statlab_data::workspace::{Words, num, rows, txt};

/// A lean tool's drawing, or `None` for a tool with none or with nothing yet to draw.
pub fn draw(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match kind {
        "line-balancing" => line_balance(data, lang),
        "smed" => smed(data, lang),
        "five-s" => five_s(data, lang),
        "work-combination" => work_combination(data, lang),
        _ => None,
    }
}

const FONT: f64 = 12.0;

fn say(lang: &str, en: &'static str, es: &'static str) -> &'static str {
    Words::new(en, es).get(lang)
}

/// A number for a label: at most two decimals, no trailing zeros.
fn fmt(value: f64) -> String {
    let rounded = js::round(value * 100.0) / 100.0 + 0.0;
    if rounded.is_finite() { js::number_to_string(rounded) } else { super::NO_VALUE.to_owned() }
}

/// A time with its unit, as "58 s".
fn timed(value: f64, unit: &str) -> String {
    if unit.is_empty() { fmt(value) } else { format!("{} {unit}", fmt(value)) }
}

/// "Time (s)", or "Time" when no unit was given.
fn time_title(lang: &str, unit: &str) -> String {
    let time = say(lang, "Time", "Tiempo");
    if unit.is_empty() { time.to_owned() } else { format!("{time} ({unit})") }
}

// ---- Line balancing ------------------------------------------------------------------------------

/// A bar for each station's time, the bottleneck marked, and takt time as a dashed line across.
fn line_balance(data: &Js, lang: &str) -> Option<Drawing> {
    let stations = station_times(data);
    if stations.is_empty() {
        return None;
    }
    let unit = time_unit(data);
    let takt = takt(data, data);
    let (neck, longest) = bottleneck(data)?;
    let takt_label = takt.map(|takt| format!("{} {}", say(lang, "Takt", "Takt"), timed(takt, unit)));
    let mut options = FrameOptions::new(
        640.0,
        380.0,
        FONT,
        AxisSpec::Band { labels: stations.iter().map(|(name, _)| name.clone()).collect() },
        AxisSpec::Linear { lo: 0.0, hi: js::max(longest, takt.unwrap_or(0.0)), pad: Some(0.1), zero: true, integer: false },
        Decimal::Point,
    );
    options.title = Some(say(lang, "Station times against takt time", "Tiempos de las estaciones contra el tiempo takt").to_owned());
    options.subtitle = Some(match takt {
        Some(takt) => format!(
            "{} {} ({}), {} {}",
            say(lang, "Bottleneck:", "Cuello de botella:"),
            neck,
            timed(longest, unit),
            say(lang, "takt time", "tiempo takt"),
            timed(takt, unit)
        ),
        None => format!("{} {} ({})", say(lang, "Bottleneck:", "Cuello de botella:"), neck, timed(longest, unit)),
    });
    options.x_title = Some(say(lang, "Station", "Estación").to_owned());
    options.y_title = Some(time_title(lang, unit));
    options.right_room = takt_label.as_ref().map(|label| text_width(label, FONT * 0.92) + 10.0);
    let f = frame(&options);
    let mut shapes = f.shapes.clone();
    let small = FONT * 0.92;
    let w = f.x_band * 0.6;
    for (k, (name, time)) in stations.iter().enumerate() {
        let over = takt.is_some_and(|takt| *time > takt);
        let is_neck = *name == neck;
        let (fill, color) = match (over, is_neck) {
            (true, _) => (ColorRole::Limit, ColorRole::Limit),
            (false, true) => (ColorRole::Point, ColorRole::Box),
            (false, false) => (ColorRole::BoxFill, ColorRole::Box),
        };
        let (x, top) = (f.x(k as f64), f.y(*time));
        shapes.push(
            Shape::rect(x - w / 2.0, top, w, js::max(0.0, f.y(0.0) - top), Some(fill), color, 1.0)
                .part(if is_neck { "bottleneck" } else { "station" })
                .tip(format!("{name}: {}", timed(*time, unit))),
        );
        shapes.push(Shape::text(x, top - 4.0, fmt(*time), ColorRole::Text).part("station-time").anchor(Anchor::Middle).size(small));
    }
    if let (Some(takt), Some(label)) = (takt, takt_label) {
        let y = f.y(takt);
        shapes.push(Shape::line(f.left, y, f.right, y, ColorRole::Limit, 1.5).dash(true).part("takt"));
        shapes.push(Shape::text(f.right + 4.0, y + small * 0.35, label, ColorRole::Limit).part("takt-label").size(small));
    }
    let mut parts = vec![count_of(lang, stations.len(), ("station", "stations"), ("estación", "estaciones"))];
    if let Some(takt) = takt {
        parts.push(format!("{} {}", say(lang, "takt time", "tiempo takt"), timed(takt, unit)));
    }
    parts.push(format!("{} {neck} ({})", say(lang, "bottleneck", "cuello de botella"), timed(longest, unit)));
    let label = format!("{}: {}", say(lang, "Line balance", "Balance de línea"), parts.join(", "));
    Some(Drawing { width: 640.0, height: 380.0, label, font_size: FONT, shapes })
}

// ---- Quick changeover ----------------------------------------------------------------------------

/// The changeover before and after, each a bar stacked by internal and external time.
fn smed(data: &Js, lang: &str) -> Option<Drawing> {
    let totals = changeover(data);
    if !totals.any {
        return None;
    }
    let unit = time_unit(data);
    let internal = say(lang, "Internal (machine stopped)", "Interna (máquina parada)");
    let external = say(lang, "External (machine running)", "Externa (máquina en marcha)");
    let (before, after) = (say(lang, "Before", "Antes"), say(lang, "After", "Después"));
    let values = [[totals.internal_before, totals.external_before], [totals.internal_after, totals.external_after]];
    let tips = [before, after]
        .iter()
        .zip(values)
        .map(|(when, pair)| {
            vec![format!("{when}, {internal}: {}", timed(pair[0], unit)), format!("{when}, {external}: {}", timed(pair[1], unit))]
        })
        .collect();
    let subtitle = if totals.internal_before > 0.0 {
        let cut = 100.0 * (totals.internal_before - totals.internal_after) / totals.internal_before;
        format!(
            "{} {} {} {}, {}% {}",
            say(lang, "Changeover time from", "Tiempo de cambio de"),
            timed(totals.internal_before, unit),
            say(lang, "to", "a"),
            timed(totals.internal_after, unit),
            fmt(cut),
            say(lang, "less", "menos")
        )
    } else {
        String::new()
    };
    let label = format!(
        "{}: {} {}, {} {}",
        say(lang, "Changeover time (internal)", "Tiempo de cambio (interno)"),
        before.to_lowercase(),
        timed(totals.internal_before, unit),
        after.to_lowercase(),
        timed(totals.internal_after, unit)
    );
    Some(bar_chart_drawing(&BarChartInput {
        title: say(lang, "Changeover before and after", "Cambio antes y después").to_owned(),
        subtitle: (!subtitle.is_empty()).then_some(subtitle),
        label,
        x_title: None,
        y_title: time_title(lang, unit),
        categories: vec![before.to_owned(), after.to_owned()],
        series: Some(vec![
            BarSeries { name: internal.to_owned(), color: CATEGORY_FILLS[0] },
            BarSeries { name: external.to_owned(), color: CATEGORY_FILLS[1] },
        ]),
        legend_title: None,
        stacked: true,
        values: values.iter().map(|pair| pair.iter().map(|v| Some(*v)).collect()).collect(),
        tips,
        texts: Some(values.iter().map(|pair| pair.iter().map(|v| (*v > 0.0).then(|| fmt(*v))).collect()).collect()),
        integer: false,
        decimal: Decimal::Point,
    }))
}

// ---- 5S audit ------------------------------------------------------------------------------------

/// The audits drawn: the last few.
const ROUNDS: usize = 5;

/// The five S's scores, a bar for each audit: the earlier ones, then this one.
fn five_s(data: &Js, lang: &str) -> Option<Drawing> {
    let mut rounds: Vec<(String, [Option<f64>; 5])> = Vec::new();
    for (k, row) in rows(data, "rounds").iter().enumerate() {
        let scores = FIVE_S.map(|(_, column, _)| num(row, column));
        if scores.iter().any(Option::is_some) {
            let date = txt(row, "date").trim();
            let name = if date.is_empty() { format!("{} {}", say(lang, "Audit", "Auditoría"), k + 1) } else { date.to_owned() };
            rounds.push((name, scores));
        }
    }
    if overall_score(data).is_some() {
        let date = txt(data, "date").trim();
        let name = if date.is_empty() { say(lang, "This audit", "Esta auditoría").to_owned() } else { date.to_owned() };
        rounds.push((name, FIVE_S.map(|(prefix, _, _)| s_score(data, prefix))));
    }
    if rounds.is_empty() {
        return None;
    }
    let rounds = &rounds[rounds.len().saturating_sub(ROUNDS)..];
    let names: Vec<&str> = FIVE_S.iter().map(|(_, _, name)| name.get(lang)).collect();
    let area = txt(data, "area").trim();
    let title = if area.is_empty() {
        say(lang, "5S audit scores", "Calificaciones de la auditoría 5S").to_owned()
    } else {
        format!("{}: {area}", say(lang, "5S audit scores", "Calificaciones de la auditoría 5S"))
    };
    let last = &rounds[rounds.len() - 1];
    let label = format!(
        "{title}. {} {}: {}",
        say(lang, "Latest audit,", "Última auditoría,"),
        last.0,
        names
            .iter()
            .zip(last.1)
            .map(|(name, score)| format!("{name} {}", score.map_or("–".to_owned(), |score| format!("{}%", fmt(score)))))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Some(bar_chart_drawing(&BarChartInput {
        title,
        subtitle: None,
        label,
        x_title: None,
        y_title: say(lang, "Score (%)", "Calificación (%)").to_owned(),
        categories: names.iter().map(|name| (*name).to_owned()).collect(),
        series: Some(rounds.iter().enumerate().map(|(j, (name, _))| BarSeries { name: name.clone(), color: CATEGORY_FILLS[j] }).collect()),
        legend_title: None,
        stacked: false,
        values: (0..5).map(|s| rounds.iter().map(|(_, scores)| scores[s]).collect()).collect(),
        tips: (0..5)
            .map(|s| {
                rounds
                    .iter()
                    .map(|(name, scores)| format!("{}, {name}: {}", names[s], scores[s].map_or("–".to_owned(), |v| format!("{}%", fmt(v)))))
                    .collect()
            })
            .collect(),
        texts: None,
        integer: false,
        decimal: Decimal::Point,
    }))
}

// ---- Standard work combination chart -------------------------------------------------------------

const CHART_WIDTH: f64 = 780.0;
const ROW: f64 = 24.0;
/// The steps drawn; the rest are counted on one more line (the table lists them all).
const SHOWN: usize = 40;

/// A wavy line along y from x1 to x2, for walking.
fn wave(x1: f64, x2: f64, y: f64) -> Vec<[f64; 2]> {
    let step = 3.0;
    let count = js::max(1.0, ((x2 - x1) / step).ceil()) as usize;
    (0..=count)
        .map(|i| {
            let x = js::min(x2, x1 + i as f64 * step);
            let offset = if i == 0 || i == count {
                0.0
            } else if i % 2 == 1 {
                -3.0
            } else {
                3.0
            };
            [x, y + offset]
        })
        .collect()
}

/// The classic chart: a row for each step, on one time scale; manual work a solid bar, the
/// machine's automatic time a dashed line after it, walking a wavy line to the next step; takt time
/// and the cycle time as lines down the chart.
fn work_combination(data: &Js, lang: &str) -> Option<Drawing> {
    let steps = combination(data);
    if steps.is_empty() {
        return None;
    }
    let unit = time_unit(data);
    let cycle = cycle_time(data)?;
    let takt = num(data, "takt").filter(|takt| *takt > 0.0);
    let small = FONT * 0.92;
    let shown = &steps[..steps.len().min(SHOWN)];
    let latest = max_of(0.0, steps.iter().map(|step| step.start + step.manual + js::max(step.auto, step.walk)));
    let end = max_of(cycle, [takt.unwrap_or(0.0), latest]);
    let ticks = nice_ticks(0.0, js::max(end, 1e-9), 8.0, false);
    let scale_end = js::max(end, ticks.ticks.last().copied().unwrap_or(end));

    let (left, right) = (230.0, CHART_WIDTH - 20.0);
    let x = |t: f64| left + t / scale_end * (right - left);
    let title_y = FONT * 1.3;
    let axis_y = FONT * 4.2;
    let top = axis_y + 8.0;
    let more = steps.len() > SHOWN;
    let bottom = top + (shown.len() + usize::from(more)) as f64 * ROW;
    let legend_y = bottom + 40.0;
    let height = js::round(legend_y + 18.0);

    let job = txt(data, "job").trim();
    let title = if job.is_empty() {
        say(lang, "Standard work combination chart", "Hoja de combinación de trabajo estandarizado").to_owned()
    } else {
        format!("{}: {job}", say(lang, "Standard work combination", "Combinación de trabajo estandarizado"))
    };
    let mut shapes = vec![
        Shape::text(CHART_WIDTH / 2.0, title_y, clip(&title, CHART_WIDTH - 8.0, FONT), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true),
    ];
    let summary = match takt {
        Some(takt) => format!(
            "{} {}, {} {}",
            say(lang, "Cycle time", "Tiempo de ciclo"),
            timed(cycle, unit),
            say(lang, "takt time", "tiempo takt"),
            timed(takt, unit)
        ),
        None => format!("{} {}", say(lang, "Cycle time", "Tiempo de ciclo"), timed(cycle, unit)),
    };
    shapes.push(
        Shape::text(CHART_WIDTH / 2.0, FONT * 2.6, summary.clone(), ColorRole::Muted).part("subtitle").anchor(Anchor::Middle).size(small),
    );

    // The headings and the time scale along the top, with light lines down the chart.
    shapes.push(Shape::text(8.0, axis_y, "#", ColorRole::Muted).part("heading").size(small));
    shapes.push(Shape::text(30.0, axis_y, say(lang, "Step", "Paso"), ColorRole::Muted).part("heading").size(small));
    shapes.push(Shape::text(left - 14.0, axis_y, time_title(lang, unit), ColorRole::Muted).part("heading").anchor(Anchor::End).size(small));
    for tick in &ticks.ticks {
        let at = x(*tick);
        shapes.push(Shape::line(at, top, at, bottom, ColorRole::Grid, 1.0).part("grid"));
        shapes.push(
            Shape::text(at, axis_y, format_tick(*tick, ticks.decimals, Decimal::Point), ColorRole::Muted)
                .part("x-tick")
                .anchor(Anchor::Middle)
                .size(small),
        );
    }
    shapes.push(Shape::line(left, top, right, top, ColorRole::Axis, 1.0).part("axis"));

    // Each step's row.
    for (k, step) in shown.iter().enumerate() {
        let row_top = top + k as f64 * ROW;
        let y = row_top + ROW / 2.0;
        shapes.push(Shape::line(0.0, row_top + ROW, right, row_top + ROW, ColorRole::Grid, 1.0).part("row"));
        shapes.push(Shape::text(8.0, y + small * 0.35, (k + 1).to_string(), ColorRole::Muted).part("number").size(small));
        let name = if step.step.is_empty() { format!("{} {}", say(lang, "Step", "Paso"), k + 1) } else { step.step.clone() };
        shapes.push(
            Shape::text(30.0, y + small * 0.35, clip(&name, left - 40.0, small), ColorRole::Text)
                .part("step")
                .size(small)
                .tip(name.clone()),
        );
        let done = step.start + step.manual;
        if step.manual > 0.0 {
            shapes.push(
                Shape::rect(
                    x(step.start),
                    y - 4.0,
                    js::max(1.0, x(done) - x(step.start)),
                    8.0,
                    Some(ColorRole::Point),
                    ColorRole::Point,
                    0.0,
                )
                .part("manual")
                .tip(format!("{name}, {}: {}", say(lang, "manual", "manual"), timed(step.manual, unit))),
            );
        }
        if step.auto > 0.0 {
            shapes.push(
                Shape::line(x(done), y + 7.0, x(done + step.auto), y + 7.0, ColorRole::Series2, 2.0)
                    .dash(true)
                    .part("automatic")
                    .tip(format!("{name}, {}: {}", say(lang, "automatic", "automático"), timed(step.auto, unit))),
            );
        }
        if step.walk > 0.0 {
            shapes.push(Shape::path(wave(x(done), x(done + step.walk), y), ColorRole::Series3, 1.5).part("walk").tip(format!(
                "{name}, {}: {}",
                say(lang, "walking", "caminata"),
                timed(step.walk, unit)
            )));
        }
        // The operator moves down to the next step where the walk ends.
        if k + 1 < shown.len() {
            let next = x(done + step.walk);
            shapes.push(Shape::line(next, y, next, y + ROW, ColorRole::Muted, 1.0).part("to-next"));
        }
    }
    if more {
        let y = top + shown.len() as f64 * ROW + ROW / 2.0;
        let more = count_of(lang, steps.len() - SHOWN, ("more step", "more steps"), ("paso más", "pasos más"));
        let text = format!("+{more}");
        shapes.push(Shape::text(30.0, y + small * 0.35, text, ColorRole::Muted).part("more").size(small));
    }

    // Takt time and the cycle time, down the chart.
    if let Some(takt) = takt {
        let at = x(takt);
        shapes.push(Shape::line(at, top, at, bottom, ColorRole::Limit, 1.5).dash(true).part("takt"));
        shapes.push(
            Shape::text(at, bottom + 13.0, format!("{} {}", say(lang, "Takt", "Takt"), fmt(takt)), ColorRole::Limit)
                .part("takt-label")
                .anchor(Anchor::Middle)
                .size(small),
        );
    }
    let at = x(cycle);
    shapes.push(Shape::line(at, top, at, bottom, ColorRole::Text, 1.5).part("cycle"));
    // When the two lines are close, the cycle's label goes a line lower.
    let crowded = takt.is_some_and(|takt| (x(takt) - at).abs() < 70.0);
    let cycle_y = bottom + 13.0 + if crowded { small * 1.3 } else { 0.0 };
    let cycle_label = format!("{} {}", say(lang, "Cycle", "Ciclo"), fmt(cycle));
    shapes.push(Shape::text(at, cycle_y, cycle_label, ColorRole::Text).part("cycle-label").anchor(Anchor::Middle).size(small));

    // The legend.
    let mut cursor = left;
    let ly = legend_y + 4.0;
    for (part, words) in [
        ("legend-manual", say(lang, "Manual", "Manual")),
        ("legend-automatic", say(lang, "Automatic", "Automático")),
        ("legend-walk", say(lang, "Walking", "Caminata")),
    ] {
        let mark = match part {
            "legend-manual" => Shape::rect(cursor, ly - 4.0, 22.0, 8.0, Some(ColorRole::Point), ColorRole::Point, 0.0),
            "legend-automatic" => Shape::line(cursor, ly, cursor + 22.0, ly, ColorRole::Series2, 2.0).dash(true),
            _ => Shape::path(wave(cursor, cursor + 22.0, ly), ColorRole::Series3, 1.5),
        };
        shapes.push(mark.part(part));
        shapes.push(Shape::text(cursor + 28.0, ly + small * 0.35, words, ColorRole::Text).part("legend").size(small));
        cursor += 28.0 + text_width(words, small) + 24.0;
    }

    let label = format!("{title}. {summary}.");
    Some(Drawing { width: CHART_WIDTH, height, label, font_size: FONT, shapes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::{PRINT_PALETTE, drawing_to_svg};
    use statlab_data::json;

    fn js(text: &str) -> Js {
        json::parse(text).unwrap()
    }

    fn svg(drawing: &Drawing) -> String {
        drawing_to_svg(drawing, &PRINT_PALETTE)
    }

    fn parts(drawing: &Drawing, part: &str) -> usize {
        drawing.shapes.iter().filter(|shape| shape.is_part(part)).count()
    }

    #[test]
    fn line_balance_draws_each_station_and_takt_time() {
        let data = js(r#"{"available":27000,"demand":450,"unit":"s","elements":[
            {"station":"Press","time":45},{"station":"Weld","time":30},{"station":"Weld","time":35},{"station":"Pack","time":40}]}"#);
        let drawing = draw("line-balancing", &data, "en").unwrap();
        // Press 45, Weld 65 (over takt 60, so it is the bottleneck), Pack 40.
        assert_eq!(parts(&drawing, "station"), 2);
        assert_eq!(parts(&drawing, "bottleneck"), 1);
        assert_eq!(parts(&drawing, "takt"), 1);
        let text = svg(&drawing);
        for label in ["Press", "Weld", "Pack", "Takt 60 s", "Bottleneck: Weld (65 s)", "Time (s)"] {
            assert!(text.contains(label), "{label} in {text}");
        }
        assert!(drawing.label.contains("3 stations"), "{}", drawing.label);
        let spanish = svg(&draw("line-balancing", &data, "es").unwrap());
        assert!(spanish.contains("Cuello de botella: Weld") && spanish.contains("Tiempo (s)"));
        // No demand, no takt line; no stations, no drawing.
        let no_takt = draw("line-balancing", &js(r#"{"elements":[{"station":"A","time":5}]}"#), "en").unwrap();
        assert_eq!(parts(&no_takt, "takt"), 0);
        assert!(draw("line-balancing", &js(r#"{"elements":[{"station":"","time":5}]}"#), "en").is_none());
        assert!(draw("line-balancing", &js("{}"), "en").is_none());
    }

    #[test]
    fn smed_draws_the_changeover_before_and_after() {
        let data = js(r#"{"unit":"min","activities":[
            {"activity":"Fetch die","time":10,"type":"internal","newType":"external"},
            {"activity":"Set die","time":15,"type":"internal","newTime":6},
            {"activity":"Preheat","time":20,"type":"external"}]}"#);
        let drawing = draw("smed", &data, "en").unwrap();
        // Before: internal 25, external 20; after: internal 6, external 30; 76% less.
        assert_eq!(parts(&drawing, "bar"), 4);
        let text = svg(&drawing);
        for label in ["Before", "After", "Internal (machine stopped)", "External (machine running)", "from 25 min to 6 min, 76% less"] {
            assert!(text.contains(label), "{label} in {text}");
        }
        assert!(svg(&draw("smed", &data, "es").unwrap()).contains("Después"));
        assert!(draw("smed", &js(r#"{"activities":[{"activity":"Nothing typed"}]}"#), "en").is_none());
    }

    #[test]
    fn five_s_draws_each_audit_by_s() {
        let data = js(r#"{"area":"Cell 4","date":"2026-12-01","sort1":4,"sort2":4,"order1":2,
            "rounds":[{"date":"2026-11-01","sort":50,"order":25,"shine":75,"standardize":0,"sustain":10},{"date":"","sort":null}]}"#);
        let drawing = draw("five-s", &data, "en").unwrap();
        // Two audits (the empty round is left out) by five S: the earlier one has five bars, this
        // one two (sort 100%, set in order 50%).
        assert_eq!(parts(&drawing, "bar"), 7);
        let text = svg(&drawing);
        for label in
            ["5S audit scores: Cell 4", "Sort", "Set in order", "Shine", "Standardize", "Sustain", "2026-11-01", "2026-12-01", "Score (%)"]
        {
            assert!(text.contains(label), "{label} in {text}");
        }
        assert!(drawing.label.contains("Sort 100%") && drawing.label.contains("Shine –"), "{}", drawing.label);
        assert!(svg(&draw("five-s", &data, "es").unwrap()).contains("Clasificar"));
        assert!(draw("five-s", &js(r#"{"rounds":[]}"#), "en").is_none());
    }

    #[test]
    fn the_combination_chart_draws_manual_automatic_and_walking_on_one_scale() {
        let data = js(r#"{"job":"Shaft cell","takt":60,"unit":"s","steps":[
            {"step":"Load lathe","manual":6,"auto":30,"walk":3},
            {"step":"Load mill","manual":8,"auto":45,"walk":4},
            {"step":"Deburr","manual":12,"walk":2},
            {"step":"Gauge and pack","manual":10,"walk":5}]}"#);
        let drawing = draw("work-combination", &data, "en").unwrap();
        assert_eq!(parts(&drawing, "manual"), 4);
        assert_eq!(parts(&drawing, "automatic"), 2);
        assert_eq!(parts(&drawing, "walk"), 4);
        assert_eq!((parts(&drawing, "takt"), parts(&drawing, "cycle")), (1, 1));
        let text = svg(&drawing);
        // The cycle is the mill's 8 + 45 = 53 s, longer than the operator's loop of 50 s.
        for label in [
            "Shaft cell",
            "Load lathe",
            "Gauge and pack",
            "Cycle time 53 s, takt time 60 s",
            "Takt 60",
            "Cycle 53",
            "Manual",
            "Automatic",
            "Walking",
        ] {
            assert!(text.contains(label), "{label} in {text}");
        }
        // The manual bars sit end to start along the operator's loop: the mill's starts at 6 + 3 = 9 s.
        let starts: Vec<f64> = drawing
            .shapes
            .iter()
            .filter(|shape| shape.is_part("manual"))
            .map(|shape| match shape.kind {
                crate::charts::shapes::Kind::Rect { x, .. } => x,
                _ => f64::NAN,
            })
            .collect();
        assert!(starts.windows(2).all(|pair| pair[0] < pair[1]), "{starts:?}");
        assert!(svg(&draw("work-combination", &data, "es").unwrap()).contains("Caminata"));
        assert!(draw("work-combination", &js(r#"{"steps":[{"step":"Only a name"}]}"#), "en").is_none());
    }

    #[test]
    fn tools_without_a_drawing_have_none() {
        let data = js(r#"{"parts":[{"part":"Bolt","demand":100,"leadTime":1,"container":10}]}"#);
        assert!(draw("kanban", &data, "en").is_none());
        assert!(draw("standard-work", &js(r#"{"steps":[{"step":"A","time":3}]}"#), "en").is_none());
    }
}
