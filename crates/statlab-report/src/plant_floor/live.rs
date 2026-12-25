//! What the engine is asked about a station's readings and what its answer means there: the chart to
//! draw, the alarms and which still wait for an answer, and the limits once there are enough points.
//!
//! An alarm is a point the engine's own tests flag, or a reading beyond the specification, or a
//! Pre-Control decision to adjust or stop, from the row where the station began. It waits until what
//! was found or done is written beside its reading, in the worksheet; so nothing is remembered here
//! that a reload could lose. Once a point is explained the tests that count points in a row start
//! again after it, as Pre-Control's rules start again after an adjustment: the engine is asked for
//! the same chart with a stage beginning after each explained point.

use serde_json::{Value, json};
use statlab_data::json::{self, Js};
use statlab_data::plant_floor::{Found, Limits, LimitsFrom, Readings, Station};

use crate::scripts::control_charts::{chosen_tests, panels, test_k};

/// A request for the engine.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub command: String,
    pub input: Value,
}

/// The command a station's chart is, which also draws it in the Output pane.
pub fn command(station: &Station) -> String {
    let chart = &station.chart;
    if station.pre_control() {
        "stat.dominant-cause.pre-control".to_owned()
    } else if station.counts() {
        format!("stat.control-charts.attributes.{chart}")
    } else if chart == "i-mr" {
        format!("stat.control-charts.individuals.{chart}")
    } else {
        format!("stat.control-charts.subgroups.{chart}")
    }
}

/// The method that estimates σ from subgroups, the control charts' usual one for each chart.
pub fn sigma_method(station: &Station) -> &'static str {
    if station.chart == "xbar-s" { "sbar" } else { "rbar" }
}

/// How many points of the chart the readings complete: a subgroup still filling is not one yet.
pub fn points(station: &Station, readings: &Readings) -> usize {
    readings.rows() / station.subgroup()
}

/// The point a row belongs to.
pub fn point_of(station: &Station, row: usize) -> usize {
    row / station.subgroup()
}

/// The last row of a point, where its answer is written.
pub fn row_of(station: &Station, point: usize) -> usize {
    (point + 1) * station.subgroup() - 1
}

/// The first `count` points as one of the engine's charts.
fn data(station: &Station, readings: &Readings, name: &str, count: usize, stages: Vec<usize>) -> Value {
    if station.counts() {
        let mut chart = json!({ "name": name, "counts": readings.values[..count], "stages": stages });
        if station.sized() {
            chart["sizes"] = json!(readings.sizes[..count]);
        }
        chart
    } else if station.subgroup() > 1 {
        let subgroups: Vec<&[Option<f64>]> = readings.values.chunks_exact(station.subgroup()).take(count).collect();
        json!({ "name": name, "subgroups": subgroups, "stages": stages })
    } else {
        json!({ "name": name, "values": readings.values[..count], "stages": stages })
    }
}

/// What to ask the engine now; none while there is no point yet.
pub fn question(station: &Station, readings: &Readings) -> Option<Question> {
    let count = points(station, readings);
    if count == 0 || readings.values.iter().all(Option::is_none) {
        return None;
    }
    if station.pre_control() {
        let input = json!({ "readings": readings.values, "lsl": station.lsl, "usl": station.usl, "target": station.target });
        return Some(Question { command: command(station), input });
    }
    // The points as they are, for the chart; and, with limits, again with the tests starting over
    // after each explained point, for the alarms; without them, the first ones the limits wait for.
    let mut charts = vec![data(station, readings, "all", count, vec![0])];
    if station.limits.is_some() {
        let mut stages = vec![0];
        stages.extend(
            (0..count)
                .filter(|&point| readings.explained[point * station.subgroup()..=row_of(station, point)].contains(&true))
                .map(|p| p + 1),
        );
        stages.retain(|&start| start < count);
        charts.push(data(station, readings, "alarms", count, stages));
    } else if count >= station.points {
        charts.push(data(station, readings, "first", station.points, vec![0]));
    }
    let tests: Vec<f64> = station.tests.iter().map(|&test| f64::from(test)).collect();
    let tests: Vec<Value> = chosen_tests(&tests).iter().map(|&test| json!([test as u32, test_k(test).unwrap_or(0.0) as u32])).collect();
    let input = json!({
        "chart": station.chart,
        "charts": charts,
        "tests": tests,
        "sigma": sigma_method(station),
        "historical": {
            "mean": [station.limits.map(|limits| limits.mean)],
            "sigma": [station.limits.and_then(|limits| limits.sigma)],
        },
    });
    Some(Question { command: command(station), input })
}

/// One panel of a control chart as the engine answers it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Panel {
    pub statistic: String,
    pub values: Vec<Option<f64>>,
    pub center: Vec<Option<f64>>,
    pub ucl: Vec<Option<f64>>,
    pub lcl: Vec<Option<f64>>,
    /// The points each test flags.
    pub tests: Vec<(u8, Vec<usize>)>,
}

/// The chart's points as they are to be drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Points {
    Control {
        panels: Vec<Panel>,
        sizes: Option<Vec<Option<f64>>>,
    },
    Zones {
        zones: Vec<Option<String>>,
        lower: Option<f64>,
        upper: Option<f64>,
        /// The readings after which production started, and those that ended in a signal.
        qualified: Vec<usize>,
        /// Whether production is running; if not, how many greens in a row there are.
        running: bool,
        count: usize,
        /// Whether the first reading of a pair waits for its second.
        half: bool,
    },
}

/// Why a reading raises an alarm.
#[derive(Clone, Debug, PartialEq)]
pub enum Signal {
    /// The reading itself is beyond the specification.
    OutOfSpec { high: bool, value: f64, limit: f64 },
    /// A test for special causes, on one of the chart's panels.
    Control { statistic: String, test: u8, high: bool, value: f64, limit: Option<f64> },
    /// A Pre-Control decision: "adjust" (with its side, and whether production was running),
    /// "stop" (a red) or "stopVariation" (yellows on both sides).
    PreControl { decision: String, high: bool, running: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alarm {
    /// The row (from 0) of the reading it is about, where the answer goes, and its point.
    pub row: usize,
    pub point: usize,
    pub signals: Vec<Signal>,
    pub explained: bool,
}

/// What the engine's answer says about the station.
#[derive(Clone, Debug, PartialEq)]
pub struct Live {
    pub points: Points,
    /// Every alarm since the station began, in order.
    pub alarms: Vec<Alarm>,
    /// Points the limits came from that stood out from them, numbered from 0.
    pub odd: Vec<usize>,
}

impl Live {
    /// The alarms that still wait for an answer, the oldest first.
    pub fn waiting(&self) -> impl Iterator<Item = &Alarm> {
        self.alarms.iter().filter(|alarm| !alarm.explained)
    }

    /// Whether one of the waiting alarms was not waiting before: a sound is due.
    pub fn new_since(&self, before: &[Alarm]) -> bool {
        new_since(&self.alarms, before)
    }
}

/// Whether an alarm waits among these that did not among those before.
pub fn new_since(alarms: &[Alarm], before: &[Alarm]) -> bool {
    let waited = |alarm: &Alarm| before.iter().any(|old| old.row == alarm.row && old.signals == alarm.signals);
    alarms.iter().any(|alarm| !alarm.explained && !waited(alarm))
}

fn numbers(value: Option<&Js>) -> Vec<Option<f64>> {
    json::array(value).unwrap_or_default().iter().map(|x| json::number(Some(x)).filter(|x| x.is_finite())).collect()
}

fn places(value: Option<&Js>) -> Vec<usize> {
    numbers(value).into_iter().flatten().map(|x| x as usize).collect()
}

fn read_panels(station: &Station, chart: &Js) -> Option<Vec<Panel>> {
    let all = chart.get("panels")?;
    panels(&station.chart)
        .iter()
        .map(|&statistic| {
            let panel = all.get(statistic)?;
            let tests = panel.get("tests");
            Some(Panel {
                statistic: statistic.to_owned(),
                values: numbers(panel.get("values")),
                center: numbers(panel.get("center")),
                ucl: numbers(panel.get("ucl")),
                lcl: numbers(panel.get("lcl")),
                // Two moving ranges in a row share a reading, so they run high or low together in a
                // process that never changed: only a range past its limit is an alarm at the machine.
                tests: (1..=if statistic == "mr" { 1 } else { 8 })
                    .filter_map(|test: u8| Some((test, places(Some(json::get(tests, &test.to_string())?)))))
                    .collect(),
            })
        })
        .collect()
}

/// The limits the station takes from now on, once it has the points it waits for: the first ones,
/// or every point so far while the first show no spread at all. None while they wait, and once set.
pub fn new_limits(station: &Station, readings: &Readings, answer: &Js) -> Option<Limits> {
    if station.limits.is_some() || station.pre_control() {
        return None;
    }
    let count = points(station, readings);
    let of = |name: &str, points: usize| {
        let stage = json::array(answer.get(name)?.get("stages"))?.first()?;
        let mean = json::number(stage.get("mean")).filter(|x| x.is_finite())?;
        let sigma = json::number(stage.get("sigma")).filter(|&sigma| sigma.is_finite() && sigma > 0.0);
        // Counts take their spread from their rate, which must leave one.
        let spread =
            if station.counts() { mean > 0.0 && !(matches!(station.chart.as_str(), "p" | "np") && mean >= 1.0) } else { sigma.is_some() };
        spread.then_some(Limits { mean, sigma: if station.counts() { None } else { sigma }, points })
    };
    // "first" is there only when the points are.
    answer.get("first")?;
    of("first", station.points).or_else(|| of("all", count))
}

/// Take new limits: the points they came from are not judged by them, nor those there before the
/// station began.
pub fn take_limits(station: &mut Station, limits: Limits) {
    station.limits = Some(limits);
    station.judged = station.start.max(limits.points * station.subgroup());
}

/// Bring the station back in step with its columns after readings were taken away (an undo at the
/// station, or in the worksheet): limits whose own points are no longer all there wait for them
/// again, and a reading written anew is judged. Whether anything changed.
pub fn settle(station: &mut Station, readings: &Readings) -> bool {
    let before = (station.limits, station.start, station.judged);
    let rows = readings.rows();
    station.start = station.start.min(rows);
    if station.from == LimitsFrom::Estimate && station.limits.is_some_and(|limits| limits.points * station.subgroup() > rows) {
        station.limits = None;
    }
    station.judged = station.judged.min(rows).max(station.start);
    before != (station.limits, station.start, station.judged)
}

/// Whether the reading is beyond the specification.
fn out_of_spec(station: &Station, value: f64) -> Option<Signal> {
    if station.counts() {
        return None;
    }
    let high = station.usl.filter(|&usl| value > usl).map(|limit| Signal::OutOfSpec { high: true, value, limit });
    high.or_else(|| station.lsl.filter(|&lsl| value < lsl).map(|limit| Signal::OutOfSpec { high: false, value, limit }))
}

/// The readings beyond the specification since the station began: what can be told without the
/// engine, before the first point is whole or while the engine starts.
pub fn spec_alarms(station: &Station, readings: &Readings) -> Vec<Alarm> {
    let mut alarms = Vec::new();
    for (row, value) in readings.values.iter().enumerate().skip(station.start) {
        if let Some(signal) = value.and_then(|value| out_of_spec(station, value)) {
            raise(&mut alarms, station, readings, row, signal);
        }
    }
    alarms
}

/// Add a signal to its row's alarm, after those already there.
fn raise(alarms: &mut Vec<Alarm>, station: &Station, readings: &Readings, row: usize, signal: Signal) {
    if let Some(alarm) = alarms.iter_mut().find(|alarm| alarm.row == row) {
        alarm.signals.push(signal);
        return;
    }
    let explained = readings.explained.get(row).copied().unwrap_or(false);
    alarms.push(Alarm { row, point: point_of(station, row), signals: vec![signal], explained });
}

/// A run's direction: which side of the center line, or for a trend whether it rises.
fn upwards(panel: &Panel, test: u8, point: usize) -> bool {
    let value = panel.values[point].unwrap_or(f64::NAN);
    if test == 3 {
        return panel.values[..point].iter().rev().find_map(|v| *v).is_some_and(|before| value > before);
    }
    panel.center[point].is_some_and(|center| value > center)
}

/// What the engine's answer means at the station; none when it is not an answer to its question.
pub fn read(station: &Station, readings: &Readings, answer: &Js) -> Option<Live> {
    let mut alarms = spec_alarms(station, readings);
    if station.pre_control() {
        return read_zones(station, readings, answer, alarms);
    }
    let all = answer.get("all")?;
    let mut drawn = read_panels(station, all)?;
    let count = points(station, readings);
    if drawn.iter().any(|panel| [&panel.values, &panel.center, &panel.ucl, &panel.lcl].iter().any(|list| list.len() != count)) {
        return None;
    }
    let sizes = station.sized().then(|| numbers(all.get("sizes")));
    // The first point the limits judge.
    let judged = if station.limits.is_some() { point_of(station, station.judged) } else { count };
    let mut odd: Vec<usize> = Vec::new();
    let judging = answer.get("alarms").and_then(|chart| read_panels(station, chart));
    for (k, panel) in drawn.iter_mut().enumerate() {
        let flags = std::mem::take(&mut panel.tests);
        let Some(judging) = judging.as_ref().map(|panels| &panels[k]) else { continue };
        // Before the station judged, the points as they stand; from there on, those of the alarms.
        panel.tests = judging
            .tests
            .iter()
            .map(|(test, points)| {
                let before = flags.iter().find(|(other, _)| other == test).map_or(&[][..], |(_, points)| points);
                let before = before.iter().filter(|&&point| point < judged);
                (*test, before.chain(points.iter().filter(|&&point| point >= judged)).copied().collect())
            })
            .collect();
        for (test, points) in &flags {
            // The points the limits were worked out from, set against them: the station's first, or
            // all those it goes on from (a baseline in another column is not on this chart).
            let from = match station.limits {
                Some(limits) if station.from == LimitsFrom::Estimate || limits.points == judged => limits.points,
                _ => 0,
            };
            if *test == 1 && from > 0 {
                odd.extend(points.iter().filter(|&&point| point < judged && point + from >= judged));
            }
        }
        for point in judged..count {
            // One reason a panel: the lowest test, as the chart marks it.
            let flagged = |point: usize| judging.tests.iter().filter(move |(_, points)| points.contains(&point)).map(|(test, _)| *test);
            let Some(test) = flagged(point).next() else { continue };
            // A run that goes on past its alarm says nothing new until that one is answered.
            if test != 1 && point > judged && flagged(point - 1).any(|before| before == test) {
                continue;
            }
            let high = upwards(judging, test, point);
            let limit = if high { panel.ucl[point] } else { panel.lcl[point] };
            let value = panel.values[point].unwrap_or(f64::NAN);
            let signal = Signal::Control { statistic: panel.statistic.clone(), test, high, value, limit };
            raise(&mut alarms, station, readings, row_of(station, point), signal);
        }
    }
    odd.sort_unstable();
    odd.dedup();
    alarms.sort_by_key(|alarm| alarm.row);
    Some(Live { points: Points::Control { panels: drawn, sizes }, alarms, odd })
}

fn read_zones(station: &Station, readings: &Readings, answer: &Js, mut alarms: Vec<Alarm>) -> Option<Live> {
    let zones: Vec<Option<String>> =
        json::array(answer.get("zones"))?.iter().map(|zone| json::text(Some(zone)).map(str::to_owned)).collect();
    let steps = json::array(answer.get("steps"))?;
    let mut qualified = Vec::new();
    for step in steps {
        let Some(&row) = places(step.get("readings")).last() else { continue };
        let decision = json::text(step.get("decision")).unwrap_or_default();
        match decision {
            "qualified" => qualified.push(row),
            "adjust" | "stop" | "stopVariation" if row >= station.start => {
                let signal = Signal::PreControl {
                    decision: decision.to_owned(),
                    high: json::is(step.get("side"), "high"),
                    running: json::is(step.get("phase"), "running"),
                };
                raise(&mut alarms, station, readings, row, signal);
            }
            _ => {}
        }
    }
    alarms.sort_by_key(|alarm| alarm.row);
    let points = Points::Zones {
        zones,
        lower: json::number(answer.get("lowerLine")),
        upper: json::number(answer.get("upperLine")),
        qualified,
        running: matches!(answer.get("running"), Some(Js::Bool(true))),
        count: json::number(answer.get("count")).unwrap_or(0.0) as usize,
        half: steps.last().is_some_and(|step| json::is(step.get("decision"), "incomplete")),
    };
    Some(Live { points, alarms, odd: Vec::new() })
}

/// The settings of the station's chart for the Output pane: the same columns, tests and limits.
pub fn output_settings(station: &Station, found: &Found) -> Value {
    if station.pre_control() {
        return json!({ "column": found.value, "lsl": station.lsl, "usl": station.usl, "target": station.target });
    }
    let subgroup = match found.size {
        Some(size) => json!({ "kind": "column", "column": size }),
        None => json!({ "kind": "number", "value": station.subgroup() }),
    };
    let known = |value: Option<f64>| value.map_or_else(|| json!([]), |value| json!([value]));
    json!({
        "columns": [found.value],
        "layout": "column",
        "subgroup": subgroup,
        "stage": -1,
        "tests": station.tests,
        "sigma": sigma_method(station),
        "historical": {
            "mean": known(station.limits.map(|limits| limits.mean)),
            "sigma": known(station.limits.and_then(|limits| limits.sigma)),
        },
    })
}
