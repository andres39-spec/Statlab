//! The drawings of the workspace's define tools: the project plan as a Gantt chart, the CTQ tree
//! from needs to drivers to requirements, and the stakeholders on a grid of influence against
//! impact.

use crate::charts::axes::{clip, text_width};
use crate::charts::shapes::{Anchor, ColorRole, Drawing, Shape};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::workspace::tools::define::{attitude_score, day_number};
use statlab_data::workspace::{num, rows, txt};

/// A define tool's drawing, or `None` for a tool with none.
pub fn draw(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    match kind {
        "plan" => gantt(data, lang),
        "ctq-tree" => ctq_tree(data, lang),
        "stakeholders" => stakeholder_grid(data, lang),
        _ => None,
    }
}

const FONT: f64 = 12.0;

fn tr(lang: &str, en: &'static str, es: &'static str) -> &'static str {
    if lang == "es" { es } else { en }
}

fn number(x: f64) -> String {
    if x.is_finite() { js::number_to_string(x) } else { super::NO_VALUE.to_owned() }
}

/// A day number as YYYY-MM-DD.
fn iso(day: i64) -> String {
    let (year, month, date) = js::civil_from_days(day);
    format!("{year:04}-{month:02}-{date:02}")
}

// The Gantt chart.

const GANTT_WIDTH: f64 = 760.0;
const LABELS: f64 = 210.0;
const CHART_LEFT: f64 = 220.0;
const CHART_RIGHT: f64 = 742.0;
const ROW: f64 = 24.0;
const MOST_TICKS: usize = 6;

/// The calendar's marks: each day number with its label. Steps of 1, 2, 7 or 14 days from the
/// first day, else of 1, 2, 3 or 6 months or 1, 2, 5 or 10 years from the first of a month, the
/// first that gives at most six marks; past that, the first and last days alone.
fn calendar_ticks(first: i64, last: i64) -> Vec<(i64, String)> {
    for step in [1, 2, 7, 14] {
        if (last - first) / step < MOST_TICKS as i64 {
            return (0..).map(|k| first + k * step).take_while(|day| *day <= last).map(|day| (day, iso(day))).collect();
        }
    }
    let (year, month, _) = js::civil_from_days(first);
    let start = year * 12 + month - 1;
    for step in [1, 2, 3, 6, 12, 24, 60, 120] {
        let start = start + (step - start.rem_euclid(step)) % step;
        let days: Vec<(i64, String)> = (0..)
            .map(|k| start + k * step)
            .map(|months| (js::days_from_civil(months.div_euclid(12), months.rem_euclid(12) + 1, 1), months))
            .take_while(|(day, _)| *day <= last)
            .filter(|(day, _)| *day >= first)
            .map(|(day, months)| (day, format!("{:04}-{:02}", months.div_euclid(12), months.rem_euclid(12) + 1)))
            .collect();
        if days.len() <= MOST_TICKS {
            return days;
        }
    }
    vec![(first, iso(first)), (last, iso(last))]
}

/// The plan's tasks on the calendar: one bar each from its start to the end of its last day, the
/// share done shaded, under the name of its phase when the phase changes. Tasks without both dates
/// in order are left out (the table lists them). Today is not drawn, so a report is the same
/// whenever it is made.
fn gantt(data: &Js, lang: &str) -> Option<Drawing> {
    let tasks: Vec<(&Js, i64, i64)> = rows(data, "tasks")
        .iter()
        .filter_map(|row| Some((row, day_number(txt(row, "start"))?, day_number(txt(row, "end"))?)))
        .filter(|(_, start, end)| end >= start)
        .collect();
    let first = tasks.iter().map(|(_, start, _)| *start).min()?;
    let last = tasks.iter().map(|(_, _, end)| *end).max()?;
    let days = (last + 1 - first) as f64;
    let x_of = |day: i64| CHART_LEFT + (day - first) as f64 / days * (CHART_RIGHT - CHART_LEFT);
    let small = FONT * 0.92;
    let mut shapes = Vec::new();
    let top = 30.0;

    // The rows: a phase's heading where the phase changes, then each task.
    enum Line<'a> {
        Phase(&'a str),
        Task(&'a Js, i64, i64),
    }
    let mut lines = Vec::new();
    let mut phase = "";
    for (row, start, end) in &tasks {
        let this = txt(row, "phase").trim();
        if !this.is_empty() && this != phase {
            lines.push(Line::Phase(this));
        }
        phase = this;
        lines.push(Line::Task(row, *start, *end));
    }
    let bottom = top + lines.len() as f64 * ROW;

    for (day, label) in calendar_ticks(first, last) {
        let x = x_of(day);
        shapes.push(Shape::line(x, top - 4.0, x, bottom, ColorRole::Grid, 1.0).part("grid"));
        shapes.push(Shape::text(x, top - 10.0, label, ColorRole::Muted).part("tick").anchor(Anchor::Middle).size(small));
    }
    shapes.push(Shape::line(CHART_LEFT, top, CHART_LEFT, bottom, ColorRole::Axis, 1.0).part("axis"));

    for (k, line) in lines.iter().enumerate() {
        let y = top + k as f64 * ROW;
        let (row, start, end) = match *line {
            Line::Task(row, start, end) => (row, start, end),
            Line::Phase(heading) => {
                shapes.push(
                    Shape::text(8.0, y + ROW / 2.0 + FONT * 0.35, clip(heading, LABELS - 8.0, FONT), ColorRole::Text)
                        .part("phase")
                        .bold(true)
                        .tip(heading.to_owned()),
                );
                continue;
            }
        };
        let indent = if txt(row, "phase").trim().is_empty() { 8.0 } else { 20.0 };
        let name = txt(row, "task").trim();
        let owner = txt(row, "owner").trim();
        shapes.push(
            Shape::text(indent, y + ROW / 2.0 + FONT * 0.35, clip(name, LABELS - indent, FONT), ColorRole::Text)
                .part("task")
                .tip(if owner.is_empty() { name.to_owned() } else { format!("{name} ({owner})") }),
        );
        let (x1, x2) = (x_of(start), x_of(end + 1));
        let done = num(row, "done").map(|done| done.clamp(0.0, 100.0));
        let mut tip = format!("{name}: {} {} {}", iso(start), tr(lang, "to", "a"), iso(end));
        if let Some(done) = done {
            tip.push_str(&format!(", {}% {}", number(js::round(done)), tr(lang, "done", "hecho")));
        }
        shapes.push(Shape::rect(x1, y + 5.0, x2 - x1, ROW - 10.0, Some(ColorRole::BoxFill), ColorRole::Box, 1.0).part("bar").tip(tip));
        if let Some(done) = done {
            if done > 0.0 {
                shapes.push(
                    Shape::rect(x1, y + 5.0, (x2 - x1) * done / 100.0, ROW - 10.0, Some(ColorRole::Box), ColorRole::Box, 0.0).part("done"),
                );
            }
            let label = format!("{}%", number(js::round(done)));
            let shape = if x2 + 4.0 + text_width(&label, small) <= GANTT_WIDTH - 2.0 {
                Shape::text(x2 + 4.0, y + ROW / 2.0 + small * 0.35, label, ColorRole::Muted)
            } else {
                Shape::text(x1 - 4.0, y + ROW / 2.0 + small * 0.35, label, ColorRole::Muted).anchor(Anchor::End)
            };
            shapes.push(shape.part("percent").size(small));
        }
    }
    let label = format!(
        "{} {} {} {}",
        tr(lang, "Gantt chart of the project plan, from", "Diagrama de Gantt del plan del proyecto, del"),
        iso(first),
        tr(lang, "to", "al"),
        iso(last)
    );
    Some(Drawing { width: GANTT_WIDTH, height: js::round(bottom + 10.0), label, font_size: FONT, shapes })
}

// The CTQ tree.

const TREE_WIDTH: f64 = 760.0;
const LEAF: f64 = 42.0;
const BOX: f64 = 34.0;
/// The columns' left edges and widths: needs, drivers, requirements.
const NEED: (f64, f64) = (8.0, 196.0);
const DRIVER: (f64, f64) = (262.0, 196.0);
const CTQ: (f64, f64) = (516.0, 236.0);

/// A requirement's measure, target and limits on one line.
fn spec_line(row: &Js, lang: &str) -> String {
    let mut parts = Vec::new();
    let measure = txt(row, "measure").trim();
    if !measure.is_empty() {
        parts.push(measure.to_owned());
    }
    if let Some(target) = num(row, "target") {
        parts.push(format!("{} {}", tr(lang, "target", "objetivo"), number(target)));
    }
    match (num(row, "lower"), num(row, "upper")) {
        (Some(lower), Some(upper)) => parts.push(format!("{} {} {}", number(lower), tr(lang, "to", "a"), number(upper))),
        (Some(lower), None) => parts.push(format!("≥ {}", number(lower))),
        (None, Some(upper)) => parts.push(format!("≤ {}", number(upper))),
        (None, None) => {}
    }
    parts.join(" · ")
}

/// A box of the tree with one line of text, or two when `detail` is not empty.
fn tree_box(shapes: &mut Vec<Shape>, (x, w): (f64, f64), cy: f64, text: &str, detail: &str, part: &str) {
    let named = !text.is_empty();
    shapes.push(
        Shape::rect(x, cy - BOX / 2.0, w, BOX, Some(if named { ColorRole::BoxFill } else { ColorRole::Paper }), ColorRole::Box, 1.0)
            .part(part),
    );
    let shown = if named { text } else { "—" };
    let tip = if detail.is_empty() { shown.to_owned() } else { format!("{shown}: {detail}") };
    let y = if detail.is_empty() { cy + FONT * 0.35 } else { cy - 2.0 };
    shapes.push(
        Shape::text(x + 8.0, y, clip(shown, w - 16.0, FONT), if named { ColorRole::Text } else { ColorRole::Muted })
            .part(&format!("{part}-text"))
            .bold(named && part != "ctq")
            .tip(tip),
    );
    if !detail.is_empty() {
        let small = FONT * 0.85;
        shapes.push(Shape::text(x + 8.0, cy + small + 1.0, clip(detail, w - 16.0, small), ColorRole::Muted).part("ctq-spec").size(small));
    }
}

/// An elbow from the right edge of one box to the left edge of the next.
fn elbow(shapes: &mut Vec<Shape>, from: (f64, f64), to: (f64, f64)) {
    let middle = (from.0 + to.0) / 2.0;
    shapes.push(Shape::path(vec![[from.0, from.1], [middle, from.1], [middle, to.1], [to.0, to.1]], ColorRole::Axis, 1.2).part("link"));
}

/// The CTQ tree from left to right: each need, its drivers and their requirements, one row of the
/// table to each requirement, the rows grouped by need and then by driver in the order they first
/// appear.
fn ctq_tree(data: &Js, lang: &str) -> Option<Drawing> {
    type Drivers<'a> = Vec<(&'a str, Vec<&'a Js>)>;
    let mut needs: Vec<(&str, Drivers)> = Vec::new();
    for row in rows(data, "rows") {
        let (need, driver, ctq) = (txt(row, "need").trim(), txt(row, "driver").trim(), txt(row, "ctq").trim());
        if need.is_empty() && driver.is_empty() && ctq.is_empty() {
            continue;
        }
        let index = needs.iter().position(|(name, _)| *name == need).unwrap_or_else(|| {
            needs.push((need, Vec::new()));
            needs.len() - 1
        });
        let drivers = &mut needs[index].1;
        let index = drivers.iter().position(|(name, _)| *name == driver).unwrap_or_else(|| {
            drivers.push((driver, Vec::new()));
            drivers.len() - 1
        });
        drivers[index].1.push(row);
    }
    if needs.is_empty() {
        return None;
    }
    let top = 30.0;
    let mut shapes = Vec::new();
    for ((x, _), heading) in [
        (NEED, tr(lang, "Need", "Necesidad")),
        (DRIVER, tr(lang, "Driver", "Impulsor")),
        (CTQ, tr(lang, "Requirement (CTQ)", "Requisito (CTQ)")),
    ] {
        shapes.push(Shape::text(x, top - 12.0, heading, ColorRole::Muted).part("heading").bold(true));
    }
    let mut leaf = 0usize;
    for (need, drivers) in &needs {
        let mut driver_centers = Vec::new();
        for (driver, requirements) in drivers {
            let mut centers = Vec::new();
            for row in requirements {
                let cy = top + (leaf as f64 + 0.5) * LEAF;
                leaf += 1;
                tree_box(&mut shapes, CTQ, cy, txt(row, "ctq").trim(), &spec_line(row, lang), "ctq");
                centers.push(cy);
            }
            let cy = (centers[0] + centers[centers.len() - 1]) / 2.0;
            for center in &centers {
                elbow(&mut shapes, (DRIVER.0 + DRIVER.1, cy), (CTQ.0, *center));
            }
            tree_box(&mut shapes, DRIVER, cy, driver, "", "driver");
            driver_centers.push(cy);
        }
        let cy = (driver_centers[0] + driver_centers[driver_centers.len() - 1]) / 2.0;
        for center in &driver_centers {
            elbow(&mut shapes, (NEED.0 + NEED.1, cy), (DRIVER.0, *center));
        }
        tree_box(&mut shapes, NEED, cy, need, "", "need");
    }
    let product = txt(data, "product").trim();
    let label = if product.is_empty() {
        tr(lang, "CTQ tree: needs, drivers and requirements", "Árbol CTQ: necesidades, impulsores y requisitos").to_owned()
    } else {
        format!("{} {product}", tr(lang, "CTQ tree of", "Árbol CTQ de"))
    };
    Some(Drawing { width: TREE_WIDTH, height: js::round(top + leaf as f64 * LEAF + 8.0), label, font_size: FONT, shapes })
}

// The stakeholder grid.

const GRID_WIDTH: f64 = 640.0;
const GRID_HEIGHT: f64 = 520.0;
const PLOT_LEFT: f64 = 64.0;
const PLOT_TOP: f64 = 20.0;
const PLOT_SIZE_X: f64 = 556.0;
const PLOT_SIZE_Y: f64 = 440.0;

/// A score from 1 to 5 on the plot's scale from 0.5 to 5.5.
fn scaled(value: f64) -> f64 {
    (value - 0.5) / 5.0
}

/// The stakeholders by impact (across) and influence (up), the grid split at 3 into four corners:
/// manage closely, keep satisfied, keep informed and monitor. Stakeholders at the same spot are
/// listed one under the other.
fn stakeholder_grid(data: &Js, lang: &str) -> Option<Drawing> {
    let score = |row: &Js, key: &str| num(row, key).filter(|x| (1.0..=5.0).contains(x));
    let people: Vec<(&Js, f64, f64)> = rows(data, "people")
        .iter()
        .filter(|row| !txt(row, "name").trim().is_empty())
        .filter_map(|row| Some((row, score(row, "impact")?, score(row, "influence")?)))
        .collect();
    if people.is_empty() {
        return None;
    }
    let x_of = |v: f64| PLOT_LEFT + scaled(v) * PLOT_SIZE_X;
    let y_of = |v: f64| PLOT_TOP + PLOT_SIZE_Y - scaled(v) * PLOT_SIZE_Y;
    let small = FONT * 0.92;
    let (right, bottom) = (PLOT_LEFT + PLOT_SIZE_X, PLOT_TOP + PLOT_SIZE_Y);
    let mut shapes = vec![Shape::rect(PLOT_LEFT, PLOT_TOP, PLOT_SIZE_X, PLOT_SIZE_Y, None, ColorRole::Axis, 1.0).part("frame")];
    shapes.push(Shape::line(x_of(3.0), PLOT_TOP, x_of(3.0), bottom, ColorRole::Axis, 1.0).part("divider").dash(true));
    shapes.push(Shape::line(PLOT_LEFT, y_of(3.0), right, y_of(3.0), ColorRole::Axis, 1.0).part("divider").dash(true));
    let corners = [
        (PLOT_LEFT + 8.0, PLOT_TOP + 16.0, Anchor::Start, tr(lang, "Keep satisfied", "Mantener satisfechos")),
        (right - 8.0, PLOT_TOP + 16.0, Anchor::End, tr(lang, "Manage closely", "Gestionar de cerca")),
        (PLOT_LEFT + 8.0, bottom - 8.0, Anchor::Start, tr(lang, "Monitor", "Vigilar")),
        (right - 8.0, bottom - 8.0, Anchor::End, tr(lang, "Keep informed", "Mantener informados")),
    ];
    for (x, y, anchor, text) in corners {
        shapes.push(Shape::text(x, y, text, ColorRole::Muted).part("quadrant").anchor(anchor).bold(true));
    }
    for v in 1..=5 {
        let v = f64::from(v);
        shapes.push(Shape::text(x_of(v), bottom + 16.0, number(v), ColorRole::Muted).part("tick").anchor(Anchor::Middle).size(small));
        shapes.push(
            Shape::text(PLOT_LEFT - 8.0, y_of(v) + small * 0.35, number(v), ColorRole::Muted).part("tick").anchor(Anchor::End).size(small),
        );
    }
    shapes.push(
        Shape::text(PLOT_LEFT + PLOT_SIZE_X / 2.0, bottom + 36.0, tr(lang, "Impact on them", "Impacto en ellos"), ColorRole::Text)
            .part("axis-title")
            .anchor(Anchor::Middle),
    );
    shapes.push(
        Shape::text(22.0, PLOT_TOP + PLOT_SIZE_Y / 2.0, tr(lang, "Influence", "Influencia"), ColorRole::Text)
            .part("axis-title")
            .anchor(Anchor::Middle)
            .rotate(-90.0),
    );
    let mut placed: Vec<(f64, f64)> = Vec::new();
    for (row, impact, influence) in people {
        let (x, y) = (x_of(impact), y_of(influence));
        let below = placed.iter().filter(|spot| **spot == (impact, influence)).count() as f64;
        placed.push((impact, influence));
        let name = txt(row, "name").trim();
        let attitude = |key: &str| {
            attitude_score(txt(row, key)).map(|score| match score as i64 {
                -2 => tr(lang, "opposed", "en contra"),
                -1 => tr(lang, "doubtful", "con dudas"),
                0 => tr(lang, "neutral", "neutral"),
                1 => tr(lang, "supportive", "a favor"),
                _ => tr(lang, "champion", "impulsor"),
            })
        };
        let mut tip = format!(
            "{name}: {} {}, {} {}",
            tr(lang, "impact", "impacto"),
            number(impact),
            tr(lang, "influence", "influencia"),
            number(influence)
        );
        if let Some(now) = attitude("current") {
            tip.push_str(&format!(", {} {now}", tr(lang, "now", "ahora")));
        }
        if let Some(wanted) = attitude("wanted") {
            tip.push_str(&format!(", {} {wanted}", tr(lang, "needed", "se necesita")));
        }
        if below == 0.0 {
            shapes.push(Shape::circle(x, y, 6.0, Some(ColorRole::Point), ColorRole::Paper, 1.5).part("person").tip(tip.clone()));
        }
        let text = clip(name, 150.0, small);
        let ty = y + small * 0.35 + below * (small + 3.0);
        let label = if x + 10.0 + text_width(&text, small) <= right - 4.0 {
            Shape::text(x + 10.0, ty, text, ColorRole::Text)
        } else {
            Shape::text(x - 10.0, ty, text, ColorRole::Text).anchor(Anchor::End)
        };
        shapes.push(label.part("name").size(small).tip(tip));
    }
    let label = tr(lang, "Stakeholders by influence and impact", "Partes interesadas por influencia e impacto").to_owned();
    Some(Drawing { width: GRID_WIDTH, height: GRID_HEIGHT, label, font_size: FONT, shapes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::shapes::{Kind, PRINT_PALETTE, drawing_to_svg};
    use crate::workspace::tool_drawing;
    use statlab_data::json::parse;

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    fn parts<'a>(drawing: &'a Drawing, part: &str) -> Vec<&'a Shape> {
        drawing.shapes.iter().filter(|shape| shape.is_part(part)).collect()
    }

    fn rect(shape: &Shape) -> (f64, f64, f64, f64) {
        match shape.kind {
            Kind::Rect { x, y, w, h, .. } => (x, y, w, h),
            _ => panic!("not a rectangle"),
        }
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} against {b}");
    }

    const PLAN: &str = r#"{"tasks":[
        {"task":"Charter","phase":"Define","owner":"Ana","start":"2027-01-04","end":"2027-01-15","done":100},
        {"task":"SIPOC","phase":"Define","owner":"","start":"2027-01-11","end":"2027-01-15","done":null},
        {"task":"Gage study","phase":"Measure","owner":"Luis","start":"2027-01-18","end":"2027-02-12","done":25},
        {"task":"No dates","phase":"Measure","owner":"","start":"","end":"","done":0}]}"#;

    #[test]
    fn the_gantt_chart_puts_each_task_on_the_calendar() {
        let drawing = tool_drawing("plan", &js(PLAN), "en").unwrap();
        // 4 January to 12 February, both counted: 28 + 12 = 40 days across 522 units.
        let per_day = (CHART_RIGHT - CHART_LEFT) / 40.0;
        let bars = parts(&drawing, "bar");
        assert_eq!(bars.len(), 3, "the task without dates is left out");
        let (x, _, w, _) = rect(bars[0]);
        close(x, CHART_LEFT);
        close(w, 12.0 * per_day);
        // SIPOC starts 7 days in and lasts 5.
        let (x, _, w, _) = rect(bars[1]);
        close(x, CHART_LEFT + 7.0 * per_day);
        close(w, 5.0 * per_day);
        // The gage study is 26 days, a quarter of them shaded.
        let (x, _, w, _) = rect(bars[2]);
        close(x + w, CHART_RIGHT);
        let done = parts(&drawing, "done");
        assert_eq!(done.len(), 2, "the charter and the gage study have some done");
        close(rect(done[1]).2, 26.0 * per_day / 4.0);
        // Two phase headings and three tasks: five rows.
        assert_eq!(parts(&drawing, "phase").len(), 2);
        assert_eq!(drawing.height, js::round(30.0 + 5.0 * ROW + 10.0));
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        for text in ["Charter", "Gage study", "Define", "Measure", "100%", "25%", "Luis", "2027-01-04", "Gantt chart"] {
            assert!(svg.contains(text), "{text} in {svg}");
        }
        assert!(!svg.contains("No dates"));
        let spanish = drawing_to_svg(&tool_drawing("plan", &js(PLAN), "es").unwrap(), &PRINT_PALETTE);
        assert!(spanish.contains("Diagrama de Gantt") && spanish.contains("hecho"), "{spanish}");
    }

    #[test]
    fn the_gantt_chart_needs_a_dated_task() {
        assert!(tool_drawing("plan", &js(r#"{"tasks":[]}"#), "en").is_none());
        assert!(tool_drawing("plan", &js(r#"{"tasks":[{"task":"x","start":"2027-02-01","end":"2027-01-01"}]}"#), "en").is_none());
        assert!(tool_drawing("plan", &Js::Null, "en").is_none());
    }

    #[test]
    fn the_calendar_marks_days_weeks_or_months() {
        let day = |text: &str| day_number(text).unwrap();
        // Five days: a mark each day.
        let ticks = calendar_ticks(day("2027-01-04"), day("2027-01-08"));
        assert_eq!(
            ticks.iter().map(|(_, label)| label.as_str()).collect::<Vec<_>>(),
            ["2027-01-04", "2027-01-05", "2027-01-06", "2027-01-07", "2027-01-08"]
        );
        // 40 days: 39 / 7 = 5 steps of a week, six marks.
        let ticks = calendar_ticks(day("2027-01-04"), day("2027-02-12"));
        assert_eq!(ticks.len(), 6);
        assert_eq!(ticks[1].1, "2027-01-11");
        // A year from mid-January: monthly marks would be 12 (1 February to 1 January); every two
        // months from January, the first left out as before the start, gives 6.
        let ticks = calendar_ticks(day("2027-01-15"), day("2028-01-14"));
        assert_eq!(
            ticks.iter().map(|(_, label)| label.as_str()).collect::<Vec<_>>(),
            ["2027-03", "2027-05", "2027-07", "2027-09", "2027-11", "2028-01"]
        );
        assert!(ticks.iter().all(|(d, _)| *d >= day("2027-01-15")));
        // Past ten years a mark, only the ends.
        assert_eq!(
            calendar_ticks(day("2000-01-01"), day("2400-01-01")),
            [(day("2000-01-01"), "2000-01-01".to_owned()), (day("2400-01-01"), "2400-01-01".to_owned())]
        );
    }

    const TREE: &str = r#"{"product":"Jam jars","rows":[
        {"need":"Full jars","driver":"Weight","ctq":"Net fill","measure":"g","target":502,"lower":500,"upper":505},
        {"need":"Full jars","driver":"Weight","ctq":"Headspace","measure":"mm","target":null,"lower":null,"upper":12},
        {"need":"Full jars","driver":"Look","ctq":"Fill line visible","measure":"","target":null,"lower":null,"upper":null},
        {"need":"No leaks","driver":"Seal","ctq":"Torque","measure":"N·m","target":null,"lower":2.5,"upper":null},
        {"need":"","driver":"","ctq":"","measure":"","target":null,"lower":null,"upper":null}]}"#;

    #[test]
    fn the_ctq_tree_groups_requirements_by_driver_and_need() {
        let drawing = tool_drawing("ctq-tree", &js(TREE), "en").unwrap();
        assert_eq!(parts(&drawing, "need").len(), 2);
        assert_eq!(parts(&drawing, "driver").len(), 3);
        assert_eq!(parts(&drawing, "ctq").len(), 4, "the empty row is left out");
        // Each requirement and each driver has its elbow: 4 + 3.
        assert_eq!(parts(&drawing, "link").len(), 7);
        // Weight sits midway between its two requirements' rows: (0.5 + 1.5) / 2 rows down.
        let weight = rect(parts(&drawing, "driver")[0]);
        close(weight.1 + BOX / 2.0, 30.0 + LEAF);
        // Full jars sits midway between Weight (row 1) and Look (row 2.5): 1.75 rows.
        close(rect(parts(&drawing, "need")[0]).1 + BOX / 2.0, 30.0 + 1.75 * LEAF);
        assert_eq!(drawing.height, js::round(30.0 + 4.0 * LEAF + 8.0));
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        for text in
            ["Full jars", "No leaks", "Weight", "Seal", "Net fill", "g · target 502 · 500 to 505", "mm · ≤ 12", "N·m · ≥ 2.5", "Jam jars"]
        {
            assert!(svg.contains(text), "{text} in {svg}");
        }
        let spanish = drawing_to_svg(&tool_drawing("ctq-tree", &js(TREE), "es").unwrap(), &PRINT_PALETTE);
        assert!(spanish.contains("objetivo 502 · 500 a 505") && spanish.contains("Necesidad"), "{spanish}");
        assert!(tool_drawing("ctq-tree", &js(r#"{"rows":[{"need":" ","driver":"","ctq":""}]}"#), "en").is_none());
    }

    #[test]
    fn a_requirement_without_a_need_hangs_from_an_empty_box() {
        let drawing = tool_drawing("ctq-tree", &js(r#"{"rows":[{"need":"","driver":"","ctq":"Delivery in 2 days"}]}"#), "en").unwrap();
        assert_eq!(parts(&drawing, "need").len(), 1);
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        assert!(svg.contains("Delivery in 2 days") && svg.contains("—"));
    }

    const PEOPLE: &str = r#"{"people":[
        {"name":"Plant manager","role":"Sponsor","impact":2,"influence":5,"current":"supportive","wanted":"champion","plan":""},
        {"name":"Operators, shift B","role":"","impact":5,"influence":2,"current":"doubtful","wanted":"supportive","plan":""},
        {"name":"Quality lead","role":"","impact":5,"influence":2,"current":"","wanted":"","plan":""},
        {"name":"Finance","role":"","impact":1,"influence":1,"current":"neutral","wanted":"neutral","plan":""},
        {"name":"No scores","role":"","impact":null,"influence":4},
        {"name":"","role":"","impact":3,"influence":3}]}"#;

    #[test]
    fn the_stakeholder_grid_places_each_person_by_impact_and_influence() {
        let drawing = tool_drawing("stakeholders", &js(PEOPLE), "en").unwrap();
        let points = parts(&drawing, "person");
        // Four people with scores, two at the same spot share one mark.
        assert_eq!(points.len(), 3);
        assert_eq!(parts(&drawing, "name").len(), 4);
        // Impact 2 is (2 − 0.5) / 5 = 0.3 across; influence 5 is 0.9 up.
        match points[0].kind {
            Kind::Circle { cx, cy, .. } => {
                close(cx, PLOT_LEFT + 0.3 * PLOT_SIZE_X);
                close(cy, PLOT_TOP + PLOT_SIZE_Y - 0.9 * PLOT_SIZE_Y);
            }
            _ => panic!("not a point"),
        }
        let svg = drawing_to_svg(&drawing, &PRINT_PALETTE);
        for text in [
            "Plant manager",
            "Operators, shift B",
            "Quality lead",
            "Finance",
            "Manage closely",
            "Keep satisfied",
            "Monitor",
            "Keep informed",
            "now doubtful",
            "needed champion",
        ] {
            assert!(svg.contains(text), "{text} in {svg}");
        }
        assert!(!svg.contains("No scores"));
        let spanish = drawing_to_svg(&tool_drawing("stakeholders", &js(PEOPLE), "es").unwrap(), &PRINT_PALETTE);
        assert!(spanish.contains("Gestionar de cerca") && spanish.contains("Influencia") && spanish.contains("ahora con dudas"));
        assert!(tool_drawing("stakeholders", &js(r#"{"people":[{"name":"x","impact":9,"influence":2}]}"#), "en").is_none());
    }

    #[test]
    fn the_other_define_tools_have_no_drawing() {
        for kind in ["charter", "sipoc", "voc", "raci", "benefits", "action-plan"] {
            assert!(tool_drawing(kind, &js("{}"), "en").is_none(), "{kind}");
        }
    }
}
