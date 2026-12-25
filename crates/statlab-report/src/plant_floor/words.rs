//! A station's alarms and state in plain language.

use statlab_data::format::format_number;
use statlab_data::js;
use statlab_data::plant_floor::{LimitsFrom, Readings, Station};
use statlab_data::regional::Regional;

use super::live::{Alarm, Live, Points, Signal, points};
use crate::i18n::{Lang, Localized, plant_floor as pf};
use crate::scripts::descriptive::data_decimals;
use crate::views::{Say, tick};

/// A reading as the screen writes it, with the station's decimals, or more when it has more: a
/// reading of 25.1004 is not to read as the 25.100 it is past.
pub fn shown(station: &Station, value: f64, regional: Regional) -> String {
    match station.decimals {
        Some(decimals) if !station.counts() => {
            let own = data_decimals(&[Some(statlab_data::worksheet::Value::Number(value))]);
            tick(value, decimals.max(own) as f64, regional)
        }
        _ => format_number(value, regional),
    }
}

/// The same with its unit.
pub fn with_unit(station: &Station, value: f64, regional: Regional) -> String {
    let value = shown(station, value, regional);
    if station.unit.is_empty() { value } else { format!("{value} {}", station.unit) }
}

/// The decimals the station's readings have, for what is worked out from them.
pub fn decimals(station: &Station, readings: &Readings) -> usize {
    station.decimals.unwrap_or_else(|| {
        readings
            .values
            .iter()
            .rev()
            .take(100)
            .flatten()
            .fold(0, |most, &x| most.max(data_decimals(&[Some(statlab_data::worksheet::Value::Number(x))])))
    })
}

/// A number the chart works out: two decimals more than the readings, at least 4 for a share.
fn worked(statistic: &str, value: f64, decimals: usize, regional: Regional) -> String {
    let decimals = match statistic {
        "p" | "u" => (decimals + 2).max(4),
        "i" | "np" | "c" => decimals,
        _ => decimals + 2,
    };
    tick(value, decimals as f64, regional)
}

fn what(statistic: &str) -> Localized {
    match statistic {
        "i" => pf::whatI,
        "xbar" => pf::whatXbar,
        "mr" => pf::whatMR,
        "p" => pf::whatP,
        "np" => pf::whatNP,
        "c" => pf::whatC,
        "u" => pf::whatU,
        _ => pf::whatSpread,
    }
}

/// An alarm's reason: a line that says what happened, and one that says what it means.
pub fn signal_words(
    signal: &Signal,
    alarm: &Alarm,
    station: &Station,
    readings: &Readings,
    regional: Regional,
    lang: Lang,
) -> (String, String) {
    let t = Say(lang);
    match signal {
        Signal::OutOfSpec { high, value, limit } => (
            t.v(pf::specTitle, &[("value", &with_unit(station, *value, regional))]),
            t.v(if *high { pf::specHigh } else { pf::specLow }, &[("limit", &with_unit(station, *limit, regional))]),
        ),
        Signal::Control { statistic, test, high, value, limit } => {
            let n = (alarm.point + 1).to_string();
            let before = alarm.point.to_string();
            let what = t.t(what(statistic));
            let vars: [(&str, &str); 3] = [("n", &n), ("before", &before), ("what", &what)];
            let pick = |up: Localized, down: Localized| if *high { up } else { down };
            let (title, why) = match test {
                1 => {
                    let decimals = decimals(station, readings);
                    let value = worked(statistic, *value, decimals, regional);
                    // The line a decimal finer, so a value just past it does not read as on it.
                    let limit = limit.map(|limit| worked(statistic, limit, decimals + 1, regional)).unwrap_or_default();
                    let title = match statistic.as_str() {
                        "i" => pick(pf::farIHigh, pf::farILow),
                        "xbar" => pick(pf::farXbarHigh, pf::farXbarLow),
                        "mr" => pf::farMR,
                        "p" | "np" => pick(pf::farPHigh, pf::farPLow),
                        "c" | "u" => pick(pf::farCHigh, pf::farCLow),
                        _ => pick(pf::farSpreadHigh, pf::farSpreadLow),
                    };
                    let better = !matches!(statistic.as_str(), "i" | "xbar");
                    let why = pick(pf::farAbove, if better { pf::farBetter } else { pf::farBelow });
                    return (t.v(title, &vars), t.v(why, &[("value", &value), ("limit", &limit)]));
                }
                2 => (pick(pf::sideHigh, pf::sideLow), pf::sideWhy),
                3 => (pick(pf::trendHigh, pf::trendLow), pf::trendWhy),
                4 => (pf::zigzag, pf::zigzagWhy),
                5 => (pick(pf::twoHigh, pf::twoLow), pf::twoWhy),
                6 => (pick(pf::fourHigh, pf::fourLow), pf::fourWhy),
                7 => (pf::huddle, pf::huddleWhy),
                _ => (pf::avoid, pf::avoidWhy),
            };
            (t.v(title, &vars), t.t(why))
        }
        Signal::PreControl { decision, high, running } => {
            let (title, why) = match (decision.as_str(), running) {
                ("adjust", true) => (if *high { pf::pcAdjustHigh } else { pf::pcAdjustLow }, pf::pcAdjustWhy),
                ("adjust", false) => (pf::pcNotReady, pf::pcNotReadyWhy),
                ("stop", _) => (pf::pcStop, pf::pcStopWhy),
                _ => (pf::pcScatter, pf::pcScatterWhy),
            };
            (t.t(title), t.t(why))
        }
    }
}

/// What the next entry is: "Reading 24", "Sample 5: reading 2 of 5", "Sample 12".
pub fn next_words(station: &Station, readings: &Readings, lang: Lang) -> String {
    let t = Say(lang);
    let (rows, size) = (readings.rows(), station.subgroup());
    let n = (rows / size + 1).to_string();
    if size > 1 {
        return t.v(pf::nextOfSample, &[("n", &n), ("k", &(rows % size + 1).to_string()), ("size", &size.to_string())]);
    }
    t.v(if station.counts() { pf::nextSample } else { pf::nextReading }, &[("n", &n)])
}

/// Where the chart's lines come from, or how long they still take; none for Pre-Control.
pub fn limits_words(station: &Station, readings: &Readings, live: Option<&Live>, lang: Lang) -> Option<String> {
    let t = Say(lang);
    if station.pre_control() {
        return None;
    }
    let Some(limits) = station.limits else {
        let count = points(station, readings);
        if count >= station.points {
            return Some(t.t(pf::limitsFlat));
        }
        let text = if station.counts() || (station.lsl.is_none() && station.usl.is_none()) { pf::limitsWaitCounts } else { pf::limitsWait };
        return Some(t.v(text, &[("n", &count.to_string()), ("points", &station.points.to_string())]));
    };
    if station.from == LimitsFrom::Known {
        return Some(t.t(pf::limitsKnown));
    }
    let mut text = t.v(pf::limitsFrom, &[("points", &limits.points.to_string())]);
    if let Some(live) = live.filter(|live| !live.odd.is_empty()) {
        let list: Vec<String> = live.odd.iter().take(8).map(|point| (point + 1).to_string()).collect();
        text.push(' ');
        text.push_str(&t.v(if live.odd.len() == 1 { pf::limitsOdd } else { pf::limitsOddMany }, &[("list", &list.join(", "))]));
    }
    Some(text)
}

/// What the station asks of the operator now.
pub fn state_words(live: &Live, lang: Lang) -> String {
    let t = Say(lang);
    match live.waiting().count() {
        0 => {}
        1 => return t.t(pf::waitingOne),
        n => return t.v(pf::waitingMany, &[("n", &n.to_string())]),
    }
    match &live.points {
        Points::Zones { half: true, .. } => t.t(pf::pcHalf),
        Points::Zones { running: true, .. } => t.t(pf::pcRunning),
        Points::Zones { count, .. } => t.v(pf::pcQualify, &[("k", &js::number_to_string(*count as f64))]),
        Points::Control { .. } => t.t(pf::steady),
    }
}
