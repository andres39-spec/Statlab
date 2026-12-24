//! The drawings of the workspace's Maps tools: the process map as swimlanes and the value stream map
//! with its timeline.

use super::count_of;
use crate::charts::axes::{clip, text_width};
use crate::charts::shapes::{Anchor, ColorRole, Drawing, Point, Shape};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::workspace::tools::maps::{
    STEP_KINDS, cycle_efficiency, inventory_days, lead_time, next_steps, process_time, process_totals, stream_inventory_days, takt,
};
use statlab_data::workspace::{Words, num, rows, txt};

const FONT: f64 = 12.0;

/// A maps tool's drawing, or `None` for a tool with none or with nothing to draw yet.
pub fn draw(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match kind {
        "process-map" => process_map(data, lang),
        "vsm" => value_stream(data, lang),
        _ => None,
    }
}

/// A phrase in the drawing's language.
pub(super) fn say(lang: &str, en: &'static str, es: &'static str) -> &'static str {
    Words::new(en, es).get(lang)
}

/// A number as a drawing writes it: at most four significant digits; a dash for a value past the
/// largest number (a total that overflows), never "Infinity" or "NaN".
pub(super) fn fmt(x: f64) -> String {
    if x.is_finite() { js::to_precision_number(x, 4) } else { super::NO_VALUE.to_owned() }
}

/// Words wrapped to lines of at most `chars` characters, up to `lines` lines, the last cut with "…"
/// when the text runs on.
pub(super) fn wrap(text: &str, chars: usize, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(js::is_space).filter(|word| !word.is_empty()) {
        let next = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
        if js::length(&next) <= chars || line.is_empty() {
            line = next;
        } else {
            out.push(std::mem::replace(&mut line, word.to_owned()));
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    let cut = |text: &str| format!("{}…", js::slice(text, 0.0, Some(chars.saturating_sub(1) as f64)));
    let more = out.len() > lines;
    out.truncate(lines);
    let last = out.len().saturating_sub(1);
    out.iter().enumerate().map(|(k, text)| if js::length(text) > chars || (more && k == last) { cut(text) } else { text.clone() }).collect()
}

/// An arrowhead with its tip at (x, y), pointing along (dx, dy), a unit direction.
pub(super) fn arrow_head(x: f64, y: f64, dx: f64, dy: f64, color: ColorRole) -> Shape {
    let (back, side) = (8.0, 4.0);
    Shape::polygon(
        vec![[x, y], [x - back * dx - side * dy, y - back * dy + side * dx], [x - back * dx + side * dy, y - back * dy - side * dx]],
        color,
        color,
        1.0,
    )
    .part("arrow")
}

/// Text lines centred on (x, y).
pub(super) fn centred(shapes: &mut Vec<Shape>, x: f64, y: f64, lines: &[String], size: f64, part: &str, bold_first: bool) {
    let step = size + 3.0;
    for (k, line) in lines.iter().enumerate() {
        let ty = y - (lines.len() - 1) as f64 * step / 2.0 + k as f64 * step + size * 0.35;
        shapes.push(
            Shape::text(x, ty, line.clone(), ColorRole::Text).part(part).anchor(Anchor::Middle).size(size).bold(bold_first && k == 0),
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Process map

const LANE_LABEL: f64 = 120.0;
const COLUMN: f64 = 132.0;
const BOX_W: f64 = 104.0;
const BOX_H: f64 = 52.0;
const LANE_H: f64 = 100.0;

/// A step of the map as drawn.
struct Step {
    number: Option<f64>,
    lane: usize,
    kind: String,
    description: String,
    next: String,
    value_adding: bool,
    time: Option<f64>,
}

/// The outline of a step's shape, by its kind, in the box (x, y, w, h).
fn outline(kind: &str, x: f64, y: f64, w: f64, h: f64) -> Vec<Point> {
    let (cx, cy, r) = (x + w / 2.0, y + h / 2.0, h / 2.0);
    let arc = |ox: f64, from: f64, to: f64| -> Vec<Point> {
        (0..=8).map(|k| from + (to - from) * k as f64 / 8.0).map(|a: f64| [ox + r * a.cos(), cy + r * a.sin()]).collect()
    };
    let half = std::f64::consts::FRAC_PI_2;
    match kind {
        "terminal" => {
            let mut points = arc(x + w - r, -half, half);
            points.extend(arc(x + r, half, 3.0 * half));
            points
        }
        "decision" => vec![[cx, y], [x + w, cy], [cx, y + h], [x, cy]],
        "wait" => {
            let mut points = vec![[x, y]];
            points.extend(arc(x + w - r, -half, half));
            points.push([x, y + h]);
            points
        }
        "inspection" => vec![[x + 12.0, y], [x + w - 12.0, y], [x + w, cy], [x + w - 12.0, y + h], [x + 12.0, y + h], [x, cy]],
        "transport" => vec![[x, y], [x + w - 16.0, y], [x + w, cy], [x + w - 16.0, y + h], [x, y + h], [x + 10.0, cy]],
        _ => vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
    }
}

fn process_map(data: &Js, lang: &str) -> Option<Drawing> {
    let lane_key = |text: &str| text.trim().to_lowercase();
    let mut lanes: Vec<String> = Vec::new();
    for item in rows(data, "lanes") {
        let lane = txt(item, "lane").trim();
        if !lane.is_empty() && !lanes.iter().any(|known| lane_key(known) == lane_key(lane)) {
            lanes.push(lane.to_owned());
        }
    }
    let mut steps: Vec<Step> = Vec::new();
    for item in rows(data, "steps") {
        let (description, kind) = (txt(item, "description").trim(), txt(item, "kind"));
        if description.is_empty() && kind.is_empty() {
            continue;
        }
        let lane = txt(item, "lane").trim();
        let at = match lanes.iter().position(|known| lane_key(known) == lane_key(lane)) {
            Some(at) => at,
            None => {
                lanes.push(lane.to_owned());
                lanes.len() - 1
            }
        };
        steps.push(Step {
            number: num(item, "step"),
            lane: at,
            kind: kind.to_owned(),
            description: description.to_owned(),
            next: txt(item, "next").to_owned(),
            value_adding: matches!(item.get("valueAdding"), Some(Js::Bool(true))),
            time: num(item, "time"),
        });
    }
    if steps.is_empty() {
        return None;
    }
    // Numbered steps in their order, then the others as listed.
    steps.sort_by(|a, b| match (a.number, b.number) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    // Lanes no step uses stay, so the map shows who has nothing to do yet.
    let unit = txt(data, "timeUnit").trim();
    let process = txt(data, "process").trim();
    let name = say(lang, "Process map", "Mapa del proceso");
    let title = if process.is_empty() { name.to_owned() } else { format!("{name}: {process}") };
    let top = 40.0;
    let width = LANE_LABEL + steps.len() as f64 * COLUMN + 16.0;
    let bands = lanes.len() as f64 * LANE_H;
    let height = top + bands + 64.0;
    let mut shapes = vec![
        Shape::text(width / 2.0, FONT * 1.6, clip(&title, width - 16.0, FONT * 1.1), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true)
            .size(FONT * 1.1),
    ];

    // The swimlanes.
    for (k, lane) in lanes.iter().enumerate() {
        let y = top + k as f64 * LANE_H;
        let fill = if k % 2 == 1 { ColorRole::Grid } else { ColorRole::Paper };
        shapes.push(Shape::rect(8.0, y, width - 16.0, LANE_H, Some(fill), ColorRole::Axis, 1.0).part("lane"));
        shapes.push(Shape::line(LANE_LABEL, y, LANE_LABEL, y + LANE_H, ColorRole::Axis, 1.0).part("lane-divider"));
        let label = if lane.is_empty() { say(lang, "(no lane)", "(sin carril)").to_owned() } else { lane.clone() };
        let lines = wrap(&label, 14, 3);
        centred(&mut shapes, (8.0 + LANE_LABEL) / 2.0, y + LANE_H / 2.0, &lines, FONT, "lane-name", false);
        for shape in shapes.iter_mut().rev().take(lines.len()) {
            *shape = shape.clone().bold(true);
        }
    }

    let centre = |k: usize| (LANE_LABEL + (k as f64 + 0.5) * COLUMN, top + (steps[k].lane as f64 + 0.5) * LANE_H);

    // The arrows, under the steps.
    for (k, step) in steps.iter().enumerate() {
        let wanted = next_steps(&step.next);
        let targets: Vec<usize> = if wanted.is_empty() {
            let ends = step.kind == "terminal" && k > 0;
            if ends || k + 1 >= steps.len() { Vec::new() } else { vec![k + 1] }
        } else {
            wanted.iter().filter_map(|n| steps.iter().position(|other| other.number == Some(*n))).collect()
        };
        let (sx, sy) = centre(k);
        for target in targets {
            let (tx, ty) = centre(target);
            if target > k {
                let (x1, x2) = (sx + BOX_W / 2.0, tx - BOX_W / 2.0);
                let mid = x1 + (COLUMN - BOX_W) / 2.0;
                let points = if (sy - ty).abs() < 0.5 { vec![[x1, sy], [x2, ty]] } else { vec![[x1, sy], [mid, sy], [mid, ty], [x2, ty]] };
                shapes.push(Shape::path(points, ColorRole::Text, 1.2).part("flow"));
                shapes.push(arrow_head(x2, ty, 1.0, 0.0, ColorRole::Text));
            } else {
                // Back to an earlier step: under the steps, then up into the target.
                let low = top + (steps[k].lane.max(steps[target].lane) as f64 + 1.0) * LANE_H - 8.0;
                let points = vec![[sx, sy + BOX_H / 2.0], [sx, low], [tx, low], [tx, ty + BOX_H / 2.0]];
                shapes.push(Shape::path(points, ColorRole::Text, 1.2).part("flow-back").dash(true));
                shapes.push(arrow_head(tx, ty + BOX_H / 2.0, 0.0, -1.0, ColorRole::Text));
            }
        }
    }

    // The steps.
    for (k, step) in steps.iter().enumerate() {
        let (cx, cy) = centre(k);
        let (x, y) = (cx - BOX_W / 2.0, cy - BOX_H / 2.0);
        let fill = if step.value_adding { ColorRole::BoxFill } else { ColorRole::Paper };
        let kind_name = STEP_KINDS.iter().find(|(id, _)| *id == step.kind).map(|(_, words)| words.get(lang)).unwrap_or("");
        let mut tip = step.description.clone();
        if !kind_name.is_empty() {
            tip = format!("{kind_name}: {tip}");
        }
        shapes.push(
            Shape::polygon(outline(&step.kind, x, y, BOX_W, BOX_H), fill, ColorRole::Box, if step.value_adding { 1.6 } else { 1.2 })
                .part(if step.value_adding { "step-value" } else { "step" })
                .tip(tip),
        );
        let narrow = matches!(step.kind.as_str(), "decision" | "terminal");
        let mut lines = Vec::new();
        if let Some(number) = step.number {
            lines.push(fmt(number));
        }
        lines.extend(wrap(&step.description, if narrow { 12 } else { 16 }, if narrow { 2 } else { 3 }));
        centred(&mut shapes, cx, cy, &lines, FONT * 0.85, "step-text", step.number.is_some());
        // The time above the step, clear of the arrows that loop back beneath it.
        if let Some(time) = step.time {
            let label = if unit.is_empty() { fmt(time) } else { format!("{} {unit}", fmt(time)) };
            shapes.push(
                Shape::text(cx, y - 6.0, clip(&label, COLUMN - 8.0, FONT * 0.8), ColorRole::Muted)
                    .part("step-time")
                    .anchor(Anchor::Middle)
                    .size(FONT * 0.8),
            );
        }
    }

    // The key and the totals.
    let foot = top + bands + 22.0;
    shapes.push(Shape::rect(12.0, foot - 10.0, 14.0, 12.0, Some(ColorRole::BoxFill), ColorRole::Box, 1.2).part("key"));
    shapes.push(Shape::text(32.0, foot, say(lang, "Adds value", "Agrega valor"), ColorRole::Text).part("key-text"));
    let second = 32.0 + text_width(say(lang, "Adds value", "Agrega valor"), FONT) + 24.0;
    shapes.push(Shape::rect(second, foot - 10.0, 14.0, 12.0, Some(ColorRole::Paper), ColorRole::Box, 1.2).part("key"));
    shapes.push(Shape::text(second + 20.0, foot, say(lang, "Does not add value", "No agrega valor"), ColorRole::Text).part("key-text"));
    let (count, total, value, share) = process_totals(data);
    let with_unit = |x: f64| if unit.is_empty() { fmt(x) } else { format!("{} {unit}", fmt(x)) };
    let mut summary = count_of(lang, count, ("step", "steps"), ("paso", "pasos"));
    if let (Some(total), Some(value)) = (total, value) {
        summary.push_str(&match lang {
            "es" => format!(" · tiempo total {} · agrega valor {}", with_unit(total), with_unit(value)),
            _ => format!(" · total time {} · value-adding {}", with_unit(total), with_unit(value)),
        });
        if let Some(share) = share {
            summary.push_str(&format!(" ({}%)", fmt(share)));
        }
    }
    shapes.push(Shape::text(12.0, foot + 24.0, clip(&summary, width - 24.0, FONT), ColorRole::Text).part("totals"));

    let list = steps
        .iter()
        .map(|step| {
            let lane = &lanes[step.lane];
            let number = step.number.map(|n| format!("{} ", fmt(n))).unwrap_or_default();
            if lane.is_empty() { format!("{number}{}", step.description) } else { format!("{number}{} ({lane})", step.description) }
        })
        .collect::<Vec<_>>()
        .join("; ");
    let label = match lang {
        "es" => format!(
            "{title}: {} en {}. {list}. {summary}.",
            count_of(lang, steps.len(), ("", ""), ("paso", "pasos")),
            count_of(lang, lanes.len(), ("", ""), ("carril", "carriles"))
        ),
        _ => format!(
            "{title}: {} in {}. {list}. {summary}.",
            count_of(lang, steps.len(), ("step", "steps"), ("", "")),
            count_of(lang, lanes.len(), ("lane", "lanes"), ("", ""))
        ),
    };
    Some(Drawing { width, height, label, font_size: FONT, shapes })
}

// ---------------------------------------------------------------------------------------------
// Value stream map

const UNIT: f64 = 190.0;
const VSM_BOX_W: f64 = 120.0;
const VSM_BOX_H: f64 = 96.0;

/// An inventory triangle centred at (x, y).
fn triangle(x: f64, y: f64) -> Shape {
    Shape::polygon(vec![[x, y - 16.0], [x + 16.0, y + 12.0], [x - 16.0, y + 12.0]], ColorRole::Paper, ColorRole::Limit, 1.4)
        .part("inventory")
}

fn value_stream(data: &Js, lang: &str) -> Option<Drawing> {
    let steps: Vec<&Js> = rows(data, "steps").iter().filter(|item| !txt(item, "process").trim().is_empty()).collect();
    if steps.is_empty() {
        return None;
    }
    let days_word = say(lang, "d", "d");
    let in_days = txt(data, "inventoryIn") == "days";
    let takt_time = takt(data, data);
    let finished = num(data, "finished");
    let product = txt(data, "product").trim();
    let name = say(lang, "Value stream map", "Mapa de la cadena de valor");
    let title = if product.is_empty() { name.to_owned() } else { format!("{name}: {product}") };
    let left = 16.0;
    let stream_end = left + steps.len() as f64 * UNIT + if finished.is_some() { 70.0 } else { 10.0 };
    let width = stream_end + 200.0;
    let mut shapes = vec![
        Shape::text(width / 2.0, FONT * 1.6, clip(&title, width - 16.0, FONT * 1.1), ColorRole::Text)
            .part("title")
            .anchor(Anchor::Middle)
            .bold(true)
            .size(FONT * 1.1),
    ];
    let mut customer = Vec::new();
    if let Some(demand) = num(data, "demand") {
        customer.push(match lang {
            "es" => format!("Demanda {} unidades al día", fmt(demand)),
            _ => format!("Demand {} units a day", fmt(demand)),
        });
    }
    if let Some(takt) = takt_time {
        customer.push(format!("Takt {} s", fmt(takt)));
    }
    if !customer.is_empty() {
        shapes.push(Shape::text(width / 2.0, FONT * 3.2, customer.join(" · "), ColorRole::Muted).part("customer").anchor(Anchor::Middle));
    }

    let tri_y = 104.0;
    let box_y = 66.0;
    let line_high = box_y + VSM_BOX_H + 44.0;
    let line_low = line_high + 28.0;
    let inventory_label = |units: Option<f64>, days: Option<f64>| -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(units) = units {
            lines.push(if in_days { format!("{} {days_word}", fmt(units)) } else { fmt(units) });
        }
        if let (Some(days), false) = (days, in_days) {
            lines.push(format!("{} {days_word}", fmt(days)));
        }
        lines
    };
    let mut timeline: Vec<Point> = Vec::new();
    for (k, item) in steps.iter().enumerate() {
        let x0 = left + k as f64 * UNIT;
        // The inventory before the box, and its stretch of the timeline, high.
        let (tx, days) = (x0 + 30.0, inventory_days(item, data));
        let units = num(item, "inventory");
        if units.is_some() {
            shapes.push(triangle(tx, tri_y));
            for (j, line) in inventory_label(units, days).iter().enumerate() {
                shapes.push(
                    Shape::text(tx, tri_y + 28.0 + j as f64 * (FONT + 1.0), line.clone(), ColorRole::Text)
                        .part("inventory-text")
                        .anchor(Anchor::Middle)
                        .size(FONT * 0.85),
                );
            }
        }
        timeline.push([x0, line_high]);
        timeline.push([x0 + 60.0, line_high]);
        if let Some(days) = days {
            shapes.push(
                Shape::text(x0 + 30.0, line_high - 5.0, format!("{} {days_word}", fmt(days)), ColorRole::Text)
                    .part("timeline-days")
                    .anchor(Anchor::Middle)
                    .size(FONT * 0.85),
            );
        }

        // The process box.
        let bx = x0 + 60.0;
        let cycle = num(item, "cycle");
        let over = matches!((cycle, takt_time), (Some(c), Some(t)) if c > t);
        let border = if over { ColorRole::Limit } else { ColorRole::Box };
        let process = txt(item, "process").trim();
        shapes.push(
            Shape::rect(bx, box_y, VSM_BOX_W, VSM_BOX_H, Some(ColorRole::Paper), border, if over { 2.0 } else { 1.4 })
                .part(if over { "process-over-takt" } else { "process" })
                .tip(process.to_owned()),
        );
        shapes.push(Shape::rect(bx, box_y, VSM_BOX_W, 22.0, Some(ColorRole::BoxFill), border, 1.0).part("process-head"));
        shapes.push(
            Shape::text(bx + VSM_BOX_W / 2.0, box_y + 15.0, clip(process, VSM_BOX_W - 8.0, FONT * 0.9), ColorRole::Text)
                .part("process-name")
                .anchor(Anchor::Middle)
                .bold(true)
                .size(FONT * 0.9),
        );
        let mut facts = Vec::new();
        if let Some(cycle) = cycle {
            facts.push(format!("{} {} s", say(lang, "C/T", "TC"), fmt(cycle)));
        }
        if let Some(changeover) = num(item, "changeover") {
            facts.push(format!("{} {} min", say(lang, "C/O", "CM"), fmt(changeover)));
        }
        if let Some(uptime) = num(item, "uptime") {
            facts.push(format!("{} {}%", say(lang, "Uptime", "Disp."), fmt(uptime)));
        }
        if let Some(operators) = num(item, "operators") {
            facts.push(format!("{} {}", say(lang, "Operators", "Operadores"), fmt(operators)));
        }
        for (j, fact) in facts.iter().enumerate() {
            shapes.push(
                Shape::text(bx + 8.0, box_y + 38.0 + j as f64 * (FONT + 2.0), clip(fact, VSM_BOX_W - 12.0, FONT * 0.85), ColorRole::Text)
                    .part("process-fact")
                    .size(FONT * 0.85),
            );
        }
        // Its cycle time on the timeline, low.
        timeline.push([bx, line_high]);
        timeline.push([bx, line_low]);
        timeline.push([bx + VSM_BOX_W, line_low]);
        timeline.push([bx + VSM_BOX_W, line_high]);
        if let Some(cycle) = cycle {
            shapes.push(
                Shape::text(bx + VSM_BOX_W / 2.0, line_low + FONT * 1.2, format!("{} s", fmt(cycle)), ColorRole::Text)
                    .part("timeline-cycle")
                    .anchor(Anchor::Middle)
                    .size(FONT * 0.85),
            );
        }
        // The flow to the next box (or to the finished goods), above the inventory between them.
        let from = bx + VSM_BOX_W;
        let to = if k + 1 < steps.len() { Some(from + UNIT - VSM_BOX_W) } else { finished.map(|_| from + 56.0) };
        if let Some(to) = to {
            let y = box_y + 12.0;
            shapes.push(Shape::line(from, y, to - 8.0, y, ColorRole::Text, 1.2).part("push"));
            shapes.push(arrow_head(to, y, 1.0, 0.0, ColorRole::Text));
        }
    }
    let last = left + steps.len() as f64 * UNIT;
    if finished.is_some() {
        let tx = last + 20.0;
        shapes.push(triangle(tx, tri_y));
        let days = if in_days { finished } else { num(data, "demand").filter(|d| *d > 0.0).and_then(|d| finished.map(|f| f / d)) };
        for (j, line) in inventory_label(finished, days).iter().enumerate() {
            shapes.push(
                Shape::text(tx, tri_y + 28.0 + j as f64 * (FONT + 1.0), line.clone(), ColorRole::Text)
                    .part("inventory-text")
                    .anchor(Anchor::Middle)
                    .size(FONT * 0.85),
            );
        }
        timeline.push([last - 10.0, line_high]);
        timeline.push([stream_end, line_high]);
        if let Some(days) = days {
            shapes.push(
                Shape::text(tx, line_high - 5.0, format!("{} {days_word}", fmt(days)), ColorRole::Text)
                    .part("timeline-days")
                    .anchor(Anchor::Middle)
                    .size(FONT * 0.85),
            );
        }
    }
    shapes.push(Shape::path(timeline, ColorRole::Text, 1.4).part("timeline"));

    // The totals at the end of the timeline.
    let tx = stream_end + 14.0;
    let mut totals = Vec::new();
    if let Some(lead) = lead_time(data, data) {
        totals.push(format!("{} {} {days_word}", say(lang, "Lead time", "Tiempo de entrega"), fmt(lead)));
    }
    if let Some(process) = process_time(data, data) {
        totals.push(format!("{} {} s", say(lang, "Process time", "Tiempo de proceso"), fmt(process)));
    }
    if let Some(pce) = cycle_efficiency(data, data) {
        totals.push(format!("{} {}%", say(lang, "Efficiency", "Eficiencia"), fmt(pce)));
    }
    if !totals.is_empty() {
        let h = totals.len() as f64 * (FONT + 4.0) + 12.0;
        shapes.push(Shape::rect(tx, line_high - 14.0, 180.0, h, Some(ColorRole::BoxFill), ColorRole::Box, 1.0).part("totals-box"));
        for (j, line) in totals.iter().enumerate() {
            shapes.push(
                Shape::text(tx + 8.0, line_high + 2.0 + j as f64 * (FONT + 4.0), clip(line, 168.0, FONT * 0.9), ColorRole::Text)
                    .part("totals")
                    .size(FONT * 0.9),
            );
        }
    }
    let height = line_low + 40.0;
    let list = steps
        .iter()
        .map(|item| match num(item, "cycle") {
            Some(cycle) => format!("{} ({} s)", txt(item, "process").trim(), fmt(cycle)),
            None => txt(item, "process").trim().to_owned(),
        })
        .collect::<Vec<_>>()
        .join(", ");
    let mut label = format!("{title}: {list}.");
    if let Some(days) = stream_inventory_days(data, data) {
        label.push_str(&match lang {
            "es" => format!(" {} días de inventario.", fmt(days)),
            _ => format!(" {} days of inventory.", fmt(days)),
        });
    }
    if !totals.is_empty() {
        label.push_str(&format!(" {}.", totals.join(", ")));
    }
    Some(Drawing { width, height, label, font_size: FONT, shapes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::{Kind, PRINT_PALETTE, drawing_to_svg};
    use statlab_data::json::parse;

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    fn texts(drawing: &Drawing, part: &str) -> Vec<String> {
        drawing
            .shapes
            .iter()
            .filter(|shape| shape.is_part(part))
            .filter_map(|shape| match &shape.kind {
                Kind::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn wrap_breaks_and_cuts_text() {
        assert_eq!(wrap("check the torque on every bolt", 12, 3), ["check the", "torque on", "every bolt"]);
        assert_eq!(wrap("check the torque on every bolt", 12, 2), ["check the", "torque on…"]);
        assert_eq!(wrap("Supercalifragilistic", 8, 2), ["Superca…"]);
        assert!(wrap("  ", 8, 2).is_empty());
        assert_eq!(fmt(14.004_629_6), "14");
        assert_eq!(fmt(0.033_057_85), "0.03306");
    }

    #[test]
    fn a_process_map_draws_lanes_steps_and_arrows() {
        let data = js(r#"{"process":"Order to ship","timeUnit":"min","lanes":[{"lane":"Sales"},{"lane":"Plant"},{"lane":"Idle"}],
            "steps":[
              {"step":2,"lane":"Plant","kind":"decision","description":"In stock?","next":"3, 4","time":1},
              {"step":1,"lane":"Sales","kind":"terminal","description":"Order in","time":2},
              {"step":3,"lane":"Plant","kind":"task","description":"Pick","valueAdding":true,"time":5,"next":"5"},
              {"step":4,"lane":"Buyer","kind":"wait","description":"Buy parts","time":12,"next":"2"},
              {"step":5,"lane":"Sales","kind":"terminal","description":"Ship"},
              {"step":null,"lane":"","kind":"","description":""}]}"#);
        let drawing = draw("process-map", &data, "en").unwrap();
        assert_eq!(texts(&drawing, "lane-name"), ["Sales", "Plant", "Idle", "Buyer"], "an unlisted lane is added after the listed ones");
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("step") || shape.is_part("step-value")).count(), 5);
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("step-value")).count(), 1);
        // 1 → 2 by order, 2 → 3 and 2 → 4 (the decision), 3 → 5, and 4 back to 2; Ship ends.
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("flow")).count(), 4);
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("flow-back")).count(), 1);
        let outline_of = |tip: &str| {
            let shape = drawing.shapes.iter().find(|shape| shape.tip.as_deref() == Some(tip)).unwrap();
            match &shape.kind {
                Kind::Polygon { points, .. } => points.len(),
                _ => 0,
            }
        };
        assert_eq!(outline_of("Decision: In stock?"), 4, "a decision is a diamond");
        assert_eq!(outline_of("Start or end: Order in"), 18, "a start or end is a capsule of two arcs");
        assert_eq!(outline_of("Task: Pick"), 4);
        // Times 1 + 2 + 5 + 12 = 20 min, 5 of them value-adding: 25%.
        assert_eq!(texts(&drawing, "totals"), ["5 steps · total time 20 min · value-adding 5 min (25%)"]);
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        for label in ["Order to ship", "In stock?", "Buy parts", "Buyer", "12 min", "Adds value"] {
            assert!(svg.contains(label), "{label}");
        }
        let es = draw("process-map", &data, "es").unwrap();
        assert!(texts(&es, "totals")[0].starts_with("5 pasos · tiempo total 20 min"));
        assert!(draw("process-map", &js(r#"{"steps":[{"description":"","kind":""}]}"#), "en").is_none());
    }

    #[test]
    fn a_value_stream_map_draws_boxes_inventory_and_timeline() {
        // The stream of the tools' tests: takt 135 s, 5, 3 and 2 days before the boxes and 4 of
        // finished goods, lead time 14.0046 days, process time 250 s, efficiency 0.03306%.
        let data = js(r#"{"product":"Brackets","demand":400,"available":54000,"inventoryIn":"units","finished":1600,"steps":[
            {"process":"Cut","inventory":2000,"cycle":40,"changeover":15,"uptime":90,"operators":1},
            {"process":"Weld","inventory":1200,"cycle":90},
            {"process":"Assemble","inventory":800,"cycle":150},
            {"process":"","inventory":null,"cycle":null}]}"#);
        let drawing = draw("vsm", &data, "en").unwrap();
        assert_eq!(texts(&drawing, "process-name"), ["Cut", "Weld", "Assemble"]);
        assert_eq!(texts(&drawing, "timeline-days"), ["5 d", "3 d", "2 d", "4 d"]);
        assert_eq!(texts(&drawing, "timeline-cycle"), ["40 s", "90 s", "150 s"]);
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("inventory")).count(), 4);
        // Assemble's 150 s is past the 135 s takt.
        assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("process-over-takt")).count(), 1);
        // 280 s of process time: lead time 14 + 280 / 54,000 = 14.0052 days, and efficiency
        // 100 × 280 / (14.0052 × 54,000) = 28,000 / 756,280 = 0.03702%.
        assert_eq!(texts(&drawing, "totals"), ["Lead time 14.01 d", "Process time 280 s", "Efficiency 0.03702%"]);
        assert_eq!(texts(&drawing, "customer"), ["Demand 400 units a day · Takt 135 s"]);
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        for label in ["Brackets", "C/T 40 s", "C/O 15 min", "Uptime 90%", "2000"] {
            assert!(svg.contains(label), "{label}");
        }
        assert!(texts(&draw("vsm", &data, "es").unwrap(), "totals")[0].starts_with("Tiempo de entrega"));
        assert!(draw("vsm", &js(r#"{"steps":[{"process":" "}]}"#), "en").is_none());
        assert!(draw("data-collection", &data, "en").is_none());
    }
}
