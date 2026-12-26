//! The live chart: the station's last points on the control charts' own drawing, or Pre-Control's,
//! at the size of the screen. An answered alarm keeps its red square and gains a ✓ below it; a
//! reading out of specification on an I-MR chart is ringed.

use statlab_data::plant_floor::{Readings, Station};
use statlab_data::regional::Regional;

use super::live::{Alarm, Live, Points, Signal, row_of};
use super::words::{decimals, shown, state_words, with_unit};
use crate::charts::control_chart::{ChartSize, ControlChartInput, control_chart_panels_sized};
use crate::charts::pre_control::{PreControlInput, PreControlLook, ZoneKind, pre_control_drawing_sized};
use crate::charts::shapes::{Anchor, ColorRole, Drawing, Kind, Shape, stack_drawings};
use crate::i18n::{Lang, Localized, plant_floor as pf};
use crate::views::control_chart::{drawn_panel, family_of};
use crate::views::results::{ControlChartRow, ControlPanelResult, PanelTest};
use crate::views::{Say, chart_decimal};

/// The screen's room for the chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub width: f64,
    pub height: f64,
    pub font: f64,
    /// How many of the last points to show.
    pub last: usize,
}

/// What the chart's marks mean, for those it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Marks {
    pub alarm: bool,
    pub explained: bool,
    pub spec: bool,
}

/// The chart with the marks it carries; none before the first point.
pub fn live_chart(
    station: &Station,
    readings: &Readings,
    live: &Live,
    look: Look,
    regional: Regional,
    lang: Lang,
) -> Option<(Drawing, Marks)> {
    let t = Say(lang);
    let count = match &live.points {
        Points::Control { panels, .. } => panels.first()?.values.len(),
        Points::Zones { zones, .. } => zones.len(),
    };
    let from = count.saturating_sub(look.last.max(2));
    let last = readings.values.iter().rev().find_map(|value| *value)?;
    let label = t.v(
        pf::chartLabel,
        &[
            ("measure", &station.measure),
            ("n", &count.to_string()),
            ("value", &with_unit(station, last, regional)),
            ("state", &state_words(live, lang)),
        ],
    );
    let (mut drawing, first_panel) = match &live.points {
        Points::Control { .. } => control(station, readings, live, from, look, regional, t)?,
        Points::Zones { .. } => zones(station, readings, live, from, look, regional, t)?,
    };
    drawing.label = label;
    let marks = mark(&mut drawing, first_panel, station, live, from, count, look);
    Some((drawing, marks))
}

type Drawn = (Drawing, Vec<Vec<usize>>);

fn control(station: &Station, readings: &Readings, live: &Live, from: usize, look: Look, regional: Regional, t: Say) -> Option<Drawn> {
    let Points::Control { panels, sizes } = &live.points else { return None };
    let cut = |list: &[Option<f64>]| list.get(from..).unwrap_or_default().to_vec();
    let family = family_of(&station.chart);
    let count = panels.first()?.values.len();
    let shown: Vec<ControlPanelResult> = panels
        .iter()
        .map(|panel| ControlPanelResult {
            statistic: panel.statistic.clone(),
            values: cut(&panel.values),
            center: cut(&panel.center),
            ucl: cut(&panel.ucl),
            lcl: cut(&panel.lcl),
            tests: panel
                .tests
                .iter()
                .map(|(test, points)| PanelTest {
                    test: f64::from(*test),
                    points: points.iter().filter(|&&point| point >= from).map(|point| point - from).collect(),
                })
                .collect(),
        })
        .collect();
    let row = ControlChartRow {
        name: station.measure.clone(),
        decimals: if station.counts() { 0.0 } else { decimals(station, readings) as f64 },
        n: count as f64,
        missing: 0.0,
        // Points keep their own numbers when the first ones have left the screen.
        labels: Some((from..count).map(|point| (point + 1).to_string()).collect()),
        sizes: sizes.as_deref().map(cut),
        rows: (from..count).map(|point| (((point * station.subgroup()) + 1) as f64, (row_of(station, point) + 1) as f64)).collect(),
        stages: Vec::new(),
        panels: Vec::new(),
    };
    let drawn: Vec<_> = shown.iter().map(|panel| drawn_panel(panel, &row, family, regional, t)).collect();
    let title = if station.unit.is_empty() { station.measure.clone() } else { format!("{} ({})", station.measure, station.unit) };
    let panels_high = (look.height - look.font * 2.4) / shown.len() as f64;
    let input = ControlChartInput {
        title: title.clone(),
        subtitle: None,
        label: String::new(),
        x_title: String::new(),
        panels: drawn.iter().map(|panel| panel.panel()).collect(),
        stages: Vec::new(),
        x_labels: row.labels.clone(),
        decimal: chart_decimal(regional),
    };
    let drawings = control_chart_panels_sized(&input, ChartSize { width: look.width, panel_height: panels_high, font: look.font });
    let drawing = stack_drawings(&drawings, &title)?;
    let points = shown.iter().map(|panel| present(&panel.values, from)).collect();
    Some((drawing, points))
}

/// The points drawn, in the order of their marks.
fn present(values: &[Option<f64>], from: usize) -> Vec<usize> {
    values.iter().enumerate().filter(|(_, value)| value.is_some()).map(|(i, _)| i + from).collect()
}

fn zones(station: &Station, readings: &Readings, live: &Live, from: usize, look: Look, regional: Regional, t: Say) -> Option<Drawn> {
    use crate::views::plain::pre_control as words;
    let Points::Zones { zones, lower, upper, qualified, .. } = &live.points else { return None };
    let values = readings.values.get(from..)?.to_vec();
    let kinds: Vec<Option<ZoneKind>> = zones.get(from..)?.iter().map(|zone| zone.as_deref().and_then(ZoneKind::of)).collect();
    let names = [words::pcZoneGreen, words::pcZoneYellow, words::pcZoneRed].map(|name| t.t(name));
    let line = |name: Localized, at: Option<f64>| at.map(|at| (at, format!("{}={}", t.t(name), shown(station, at, regional))));
    let title = if station.unit.is_empty() { station.measure.clone() } else { format!("{} ({})", station.measure, station.unit) };
    let tip = |i: usize| {
        let zone = match kinds[i] {
            Some(ZoneKind::Green) => names[0].as_str(),
            Some(ZoneKind::Yellow) => names[1].as_str(),
            Some(ZoneKind::Red) => names[2].as_str(),
            None => "",
        };
        format!("{}: {} ({zone})", from + i + 1, values[i].map(|value| with_unit(station, value, regional)).unwrap_or_default())
    };
    let in_view = |rows: Vec<usize>| rows.into_iter().filter(|&row| row >= from).map(|row| row - from).collect::<Vec<_>>();
    let decided = |alarm: &&Alarm| alarm.signals.iter().any(|signal| matches!(signal, Signal::PreControl { .. }));
    let input = PreControlInput {
        title,
        x_title: String::new(),
        y_title: String::new(),
        label: String::new(),
        values: values.clone(),
        zones: kinds.clone(),
        lsl: line(words::pcLineLsl, station.lsl),
        usl: line(words::pcLineUsl, station.usl),
        lower_line: line(words::pcLineLower, *lower),
        upper_line: line(words::pcLineUpper, *upper),
        zone_names: names.clone(),
        qualified: in_view(qualified.clone()),
        signals: in_view(live.alarms.iter().filter(decided).map(|alarm| alarm.row).collect()),
        decimal: chart_decimal(regional),
        tip: &tip,
    };
    let drawing =
        pre_control_drawing_sized(&input, PreControlLook { width: look.width, height: look.height, font: look.font, first: from + 1 });
    Some((drawing, vec![present(&values, from)]))
}

/// The middle and half the size of a point's mark.
fn middle(shape: &Shape) -> Option<(f64, f64, f64)> {
    match &shape.kind {
        Kind::Circle { cx, cy, r, .. } => Some((*cx, *cy, *r)),
        Kind::Rect { x, y, w, h, .. } => Some((x + w / 2.0, y + h / 2.0, w / 2.0)),
        _ => None,
    }
}

/// Add the ✓ of the answered alarms and the ring of the readings out of specification.
fn mark(drawing: &mut Drawing, drawn: Vec<Vec<usize>>, station: &Station, live: &Live, from: usize, count: usize, look: Look) -> Marks {
    let mut marks = Marks::default();
    let zones = matches!(live.points, Points::Zones { .. });
    let mut added = Vec::new();
    // The points' marks come panel by panel, in the order of the points.
    let mut places = drawing.shapes.iter().filter(|shape| shape.is_part("point") || shape.is_part("alarm"));
    for (k, points) in drawn.iter().enumerate() {
        for &point in points {
            let Some(shape) = places.next() else { break };
            let Some((x, y, r)) = middle(shape) else { continue };
            marks.alarm |= shape.is_part("alarm");
            let mut of_point = live.alarms.iter().filter(|alarm| alarm.point == point && (from..count).contains(&point)).peekable();
            if of_point.peek().is_none() {
                continue;
            }
            // On the panel that raised it, or on the first when the specification did.
            let here = |signal: &Signal| match signal {
                Signal::Control { statistic, .. } => {
                    matches!(&live.points, Points::Control { panels, .. } if panels[k].statistic == *statistic)
                }
                _ => k == 0,
            };
            for alarm in of_point {
                if k == 0
                    && !zones
                    && station.subgroup() == 1
                    && alarm.signals.iter().any(|signal| matches!(signal, Signal::OutOfSpec { .. }))
                {
                    added.push(Shape::circle(x, y, r + look.font * 0.3, None, ColorRole::Limit, 1.6).part("out-of-spec"));
                    marks.spec = true;
                }
                if alarm.explained && alarm.signals.iter().any(here) {
                    added.push(
                        Shape::text(x, y + r + look.font * 1.15, "✓", ColorRole::Text)
                            .part("explained")
                            .anchor(Anchor::Middle)
                            .size(look.font)
                            .bold(true),
                    );
                    marks.explained = true;
                }
            }
        }
    }
    drawing.shapes.extend(added);
    marks
}
