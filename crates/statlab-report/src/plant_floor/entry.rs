//! What an operator, a gauge or the clipboard sends, read as readings, and the question asked
//! before a reading far outside anything plausible goes into the worksheet.

use statlab_data::js;
use statlab_data::plant_floor::{Readings, Station};

/// A number as a gauge or a keypad sends it. A point or a comma is always the decimal mark: neither
/// ever types thousands, so 25,01 and 25.01 are the same reading whatever the computer's language.
/// A sign, a unit after it, and the letters and channel numbers some gauges send before it
/// ("01A+00012.345") are allowed; none when there is no number, or no telling which one it is.
pub fn read_number(text: &str) -> Option<f64> {
    let text: String = js::trim(text).chars().map(|c| if c == '\u{2212}' { '-' } else { c }).collect();
    // Written as a program would, with an exponent.
    let plain = text.replace(',', ".");
    if plain.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c))
        && plain.chars().all(|c| c.is_ascii_digit() || "+-.eE".contains(c))
    {
        return plain.parse::<f64>().ok().filter(|x| x.is_finite());
    }
    // Each run of digits and marks, with whether a sign stands before it or a mark inside it.
    let chars: Vec<char> = text.chars().collect();
    let mut runs: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_digit() || (matches!(chars[i], '.' | ',') && chars.get(i + 1).is_some_and(char::is_ascii_digit));
        if !starts {
            i += 1;
            continue;
        }
        let sign = i.checked_sub(1).map(|at| chars[at]).filter(|c| matches!(c, '+' | '-'));
        let from = i;
        while i < chars.len() && (chars[i].is_ascii_digit() || matches!(chars[i], '.' | ',')) {
            i += 1;
        }
        let run: String = chars[from..i].iter().collect();
        // A mark that ends the number ends a sentence instead.
        let run = run.trim_end_matches(['.', ',']).to_owned();
        let marks = run.matches(['.', ',']).count();
        if marks > 1 {
            return None;
        }
        let telling = sign.is_some() || marks == 1;
        runs.push((format!("{}{}", if sign == Some('-') { "-" } else { "" }, run.replace(',', ".")), telling));
    }
    let only = |runs: &[&(String, bool)]| if let [one] = runs { one.0.parse::<f64>().ok() } else { None };
    only(&runs.iter().collect::<Vec<_>>()).or_else(|| only(&runs.iter().filter(|(_, telling)| *telling).collect::<Vec<_>>()))
}

/// A whole number: digits and nothing else, since the mark in "1,000" could be read either way.
fn read_whole(text: &str) -> Option<f64> {
    let text = js::trim(text);
    (!text.is_empty() && text.chars().all(|c| c.is_ascii_digit())).then(|| text.parse::<f64>().ok()).flatten().filter(|x| x.is_finite())
}

/// An entry of the station's kind: a count is digits alone.
pub fn read_value(station: &Station, text: &str) -> Option<f64> {
    if station.counts() { read_whole(text) } else { read_number(text) }
}

/// The number inspected: whole where parts are counted, a length or an area for defects per unit.
pub fn read_size(station: &Station, text: &str) -> Option<f64> {
    if station.chart == "u" { read_number(text) } else { read_whole(text) }
}

/// A pasted block as readings in order: one on each line, or apart by tabs, semicolons or spaces.
/// The first text that is not a number comes back as the error, so nothing is left out unsaid.
pub fn read_pasted(text: &str) -> Result<Vec<f64>, String> {
    let mut readings = Vec::new();
    for line in text.split(['\n', '\r', '\t', ';']).map(js::trim).filter(|line| !line.is_empty()) {
        // "25.01 mm" is one reading; "25.01 25.03" is two.
        let apart: Vec<Option<f64>> = line.split_whitespace().map(|piece| if is_bare(piece) { read_number(piece) } else { None }).collect();
        if apart.len() > 1 && apart.iter().all(Option::is_some) {
            readings.extend(apart.into_iter().flatten());
            continue;
        }
        readings.push(read_number(line).ok_or_else(|| line.chars().take(40).collect::<String>())?);
    }
    Ok(readings)
}

/// Only digits, marks and a sign.
fn is_bare(piece: &str) -> bool {
    piece.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '+' | '-' | '\u{2212}'))
}

/// Why an entry cannot be a reading of the station's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A count is a whole number, 0 or more.
    NotACount,
    /// More defective than inspected.
    MoreThanInspected,
    /// The number inspected is above 0, and whole where parts are counted.
    BadSize,
}

/// Whether the engine's chart can take the entry; what a keypad must not let through.
pub fn refusal(station: &Station, value: f64, size: Option<f64>) -> Option<Refusal> {
    if !station.counts() {
        return None;
    }
    if station.sized() && !size.is_some_and(|size| size > 0.0 && size.is_finite() && (station.chart == "u" || size.fract() == 0.0)) {
        return Some(Refusal::BadSize);
    }
    if value < 0.0 || value.fract() != 0.0 {
        return Some(Refusal::NotACount);
    }
    (matches!(station.chart.as_str(), "p" | "np") && size.is_some_and(|size| value > size)).then_some(Refusal::MoreThanInspected)
}

/// A reading nobody would expect: ask before writing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doubt {
    /// The reading it may have been, a decimal mark away.
    pub instead: Option<f64>,
}

/// How many standard deviations from the center a reading must be to be asked about. An alarm comes
/// at 3; a tool that breaks may give 6 or 7. Past 8 a slip of the finger is likelier.
const FAR: f64 = 8.0;

/// What readings have been like: what is implausible beyond `low` or `high`.
fn plausible(station: &Station, readings: &Readings, size: Option<f64>) -> Vec<(f64, f64)> {
    let seen: Vec<f64> = readings.values.iter().flatten().copied().collect();
    let mut ranges = Vec::new();
    if station.counts() {
        // A count about the usual rate, by its own scatter (Poisson's, a little wider than the
        // binomial's), and never fewer than 10 asked about.
        let units = if station.sized() { size.unwrap_or(1.0) } else { 1.0 };
        let average = || {
            let total: f64 = seen.iter().sum();
            let units: f64 = if station.sized() { readings.sizes.iter().flatten().sum() } else { seen.len() as f64 };
            (seen.len() >= 5 && units > 0.0).then(|| total / units)
        };
        if let Some(rate) = station.limits.map(|limits| limits.mean).or_else(average) {
            let expected = rate * units;
            ranges.push((f64::NEG_INFINITY, (expected + 10.0 * expected.sqrt()).max(10.0)));
        }
        return ranges;
    }
    match station.limits {
        Some(limits) => {
            if let Some(sigma) = limits.sigma {
                ranges.push((limits.mean - FAR * sigma, limits.mean + FAR * sigma));
            }
        }
        None if seen.len() >= 5 => {
            let (low, high) = seen.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &x| (low.min(x), high.max(x)));
            if high > low {
                ranges.push((low - 3.0 * (high - low), high + 3.0 * (high - low)));
            }
        }
        None => {}
    }
    if let (Some(lsl), Some(usl)) = (station.lsl, station.usl) {
        // A whole tolerance past the limit.
        ranges.push((lsl - (usl - lsl), usl + (usl - lsl)));
    }
    ranges
}

/// Whether to ask before writing the reading, and what it may have been instead.
pub fn doubt(station: &Station, readings: &Readings, value: f64, size: Option<f64>) -> Option<Doubt> {
    let ranges = plausible(station, readings, size);
    let fits = |x: f64| ranges.iter().all(|&(low, high)| (low..=high).contains(&x));
    if fits(value) {
        return None;
    }
    // A decimal mark left out or put in the wrong place: the same digits a power of ten away, when
    // just one such reading would be ordinary.
    let shifted = |power: i32| format!("{}e{power}", js::number_to_string(value)).parse::<f64>().ok().filter(|&x| fits(x));
    let mut near = if station.counts() { vec![] } else { [-1, -2, -3, -4, 1, 2, 3].into_iter().filter_map(shifted).collect::<Vec<_>>() };
    Some(Doubt { instead: if near.len() == 1 { near.pop() } else { None } })
}
