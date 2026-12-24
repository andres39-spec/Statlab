//! Pre-Control (P5): readings in production order against zones set from the specification, the
//! qualification and two-piece sampling rules applied step by step, and the chance of each
//! decision for a normal process, after Satterthwaite's "A simple, effective process control
//! method" (Rath & Strong report 54-1, 1954) and Bhote and Bhote, World Class Quality (2nd ed.,
//! 2000, ch. 15).
//!
//! - The zones: with both limits, the pre-control lines at LSL + T/4 and USL − T/4 (T = USL − LSL)
//!   bound the green zone, the middle half of the tolerance; yellow runs from a line to its
//!   limit, red lies beyond the limits. With one limit, the line lies halfway between the limit
//!   and the target (0 for an upper limit when no target is given), green on the safe side.
//!   A reading on a line is green, one on a limit yellow. A reading is set against a line in
//!   decimal, exactly, from the shortest digits of the reading and the limits as they are written,
//!   so 13.63 lies on the line of 13.54 to 13.66 as on paper, where the doubles' line is
//!   13.629999999999999.
//! - Qualification, at the start and after every adjustment or stop: five greens in a row start
//!   production; a yellow starts the count again, and a second yellow in a row or a red calls for
//!   an adjustment, after which qualification starts over.
//! - Running: two consecutive readings at a time. Both green, or one green and one yellow,
//!   continue; both yellow on the same side call for an adjustment; yellows on opposite sides
//!   call for a stop to reduce the variation; any red calls for a stop. Each of these sends the
//!   process back to qualification.
//! - Frequency: about six pairs between adjustments; the pairs each running stretch took before
//!   it ended are counted, so the spacing can be set to a sixth of the time between stops.
//! - The chance of each decision for a normal process: for a centered process at Cpk 1.0, 1.33,
//!   1.67 and 2.0 (σ = T/(6·Cpk), or the distance from the target to the limit over 3·Cpk with one
//!   limit), and for the readings' own mean and standard deviation; each with the chance a pair
//!   signals once the mean has moved onto a pre-control line.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::scipy::ndtr;
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most readings Pre-Control takes.
pub const MOST_READINGS: usize = 100_000;
/// Greens in a row that qualify the process.
pub const QUALIFYING: usize = 5;
/// The capability indices of the table of chances, besides the readings' own.
pub const TABLE_CPKS: [f64; 4] = [1.0, 1.33, 1.67, 2.0];

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreControlInput {
    pub readings: Vec<Option<f64>>,
    #[serde(default)]
    pub lsl: Option<f64>,
    #[serde(default)]
    pub usl: Option<f64>,
    /// With one limit, the best value; with an upper limit alone, 0 when not given.
    #[serde(default)]
    pub target: Option<f64>,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// A pre-control line as k·line = Σ cᵢ·vᵢ over the limits (and target) as written, with the line
/// as a double for the output: the upper line of two limits is 4·line = 3·USL + LSL.
#[derive(Debug, Clone, Copy)]
struct Line {
    value: f64,
    k: i128,
    terms: [(i128, f64); 2],
}

impl Line {
    fn new(value: f64, k: i128, terms: [(i128, f64); 2]) -> Self {
        Line { value, k, terms }
    }

    /// How x compares with the line, worked exactly in decimal from the shortest digits of x and of
    /// the values the line comes from: k·x against Σ cᵢ·vᵢ, each side a whole number of the smallest
    /// power of ten among them.
    fn compare(&self, x: f64) -> std::cmp::Ordering {
        let parts = [(self.k, x), (-self.terms[0].0, self.terms[0].1), (-self.terms[1].0, self.terms[1].1)];
        let written: Vec<(i128, i32)> = parts.iter().map(|&(_, v)| crate::gage_accuracy::written(v)).collect();
        let base = written.iter().filter(|(d, _)| *d != 0).map(|(_, e)| *e).min().unwrap_or(0);
        let (mut above, mut below) = (Vec::new(), Vec::new());
        for (&(c, _), &(d, e)) in parts.iter().zip(&written) {
            let product = c * d;
            if product == 0 {
                continue;
            }
            let side = if product > 0 { &mut above } else { &mut below };
            *side = add(side, &scaled(product.unsigned_abs(), (e - base) as u32));
        }
        magnitude(&above, &below)
    }
}

/// Base 10⁹, least significant limb first.
const LIMB: u64 = 1_000_000_000;

/// n·10^shift as limbs of base 10⁹.
fn scaled(mut n: u128, shift: u32) -> Vec<u64> {
    let mut limbs = vec![0u64; (shift / 9) as usize];
    let factor = 10u128.pow(shift % 9);
    let mut carry: u128 = 0;
    // n·factor may pass 128 bits, so multiply limb by limb.
    let mut digits = Vec::new();
    while n > 0 {
        digits.push((n % u128::from(LIMB)) as u64);
        n /= u128::from(LIMB);
    }
    for digit in digits {
        let value = u128::from(digit) * factor + carry;
        limbs.push((value % u128::from(LIMB)) as u64);
        carry = value / u128::from(LIMB);
    }
    while carry > 0 {
        limbs.push((carry % u128::from(LIMB)) as u64);
        carry /= u128::from(LIMB);
    }
    limbs
}

fn add(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut sum = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0;
    for i in 0..a.len().max(b.len()) {
        let value = a.get(i).copied().unwrap_or(0) + b.get(i).copied().unwrap_or(0) + carry;
        sum.push(value % LIMB);
        carry = value / LIMB;
    }
    if carry > 0 {
        sum.push(carry);
    }
    sum
}

/// How two whole numbers in limbs compare.
fn magnitude(a: &[u64], b: &[u64]) -> std::cmp::Ordering {
    let trim = |x: &[u64]| x.len() - x.iter().rev().take_while(|&&limb| limb == 0).count();
    let (la, lb) = (trim(a), trim(b));
    la.cmp(&lb).then_with(|| a[..la].iter().rev().cmp(b[..lb].iter().rev()))
}

/// The zones: the limits and pre-control lines, each side present or not.
#[derive(Debug, Clone, Copy)]
struct Zones {
    lsl: Option<f64>,
    usl: Option<f64>,
    lower_line: Option<Line>,
    upper_line: Option<Line>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Zone {
    Green,
    YellowLow,
    YellowHigh,
    RedLow,
    RedHigh,
}

impl Zone {
    fn name(self) -> &'static str {
        match self {
            Zone::Green => "green",
            Zone::YellowLow => "yellowLow",
            Zone::YellowHigh => "yellowHigh",
            Zone::RedLow => "redLow",
            Zone::RedHigh => "redHigh",
        }
    }
    fn yellow(self) -> bool {
        matches!(self, Zone::YellowLow | Zone::YellowHigh)
    }
    fn red(self) -> bool {
        matches!(self, Zone::RedLow | Zone::RedHigh)
    }
    fn high(self) -> bool {
        matches!(self, Zone::YellowHigh | Zone::RedHigh)
    }
}

impl Zones {
    fn of(&self, x: f64) -> Zone {
        if self.usl.is_some_and(|u| x > u) {
            Zone::RedHigh
        } else if self.lsl.is_some_and(|l| x < l) {
            Zone::RedLow
        } else if self.upper_line.is_some_and(|u| u.compare(x).is_gt()) {
            Zone::YellowHigh
        } else if self.lower_line.is_some_and(|l| l.compare(x).is_lt()) {
            Zone::YellowLow
        } else {
            Zone::Green
        }
    }
}

/// P(a < Z ≤ b) for a standard normal Z, a ≤ b (either may be infinite), from the tail on the side
/// where both bounds lie, so small chances keep their digits.
fn between(a: f64, b: f64) -> f64 {
    if a >= 0.0 {
        ndtr(-a) - ndtr(-b)
    } else if b <= 0.0 {
        ndtr(b) - ndtr(a)
    } else {
        1.0 - ndtr(a) - ndtr(-b)
    }
}

/// The limits and lines as offsets from an anchor (the lower limit with both limits or a lower one
/// alone, the target with an upper one alone), each a multiple of the quarter or half tolerance
/// worked once, so the chances do not take the rounding of the lines as doubles far from 0.
#[derive(Debug, Clone, Copy)]
struct Offsets {
    lsl: Option<f64>,
    lower: Option<f64>,
    upper: Option<f64>,
    usl: Option<f64>,
}

/// The chance of each zone for readings from a normal distribution whose mean is `d` from the
/// anchor, with standard deviation `sigma`: (green, yellow low, yellow high, red low, red high).
fn zone_chances(at: &Offsets, d: f64, sigma: f64) -> [f64; 5] {
    let z = |x: Option<f64>, missing: f64| x.map_or(missing, |x| (x - d) / sigma);
    let (l, ll, ul, u) = (
        z(at.lsl, f64::NEG_INFINITY),
        z(at.lower.or(at.lsl), f64::NEG_INFINITY),
        z(at.upper.or(at.usl), f64::INFINITY),
        z(at.usl, f64::INFINITY),
    );
    [between(ll, ul), between(l, ll), between(ul, u), ndtr(l), ndtr(-u)]
}

/// The chances of a pair's decisions and of qualifying at the first five readings, from the
/// zones' chances: continue, adjust (both yellow on one side), stop (yellows on opposite sides or
/// a red), and qualify.
fn decision_chances(p: [f64; 5]) -> Value {
    let [g, yl, yh, rl, rh] = p;
    let r = rl + rh;
    let pair_continue = g * g + 2.0 * g * (yl + yh);
    let adjust = yl * yl + yh * yh;
    let stop = 2.0 * yl * yh + r * (2.0 - r);
    json!({
        "pGreen": g,
        "pYellow": yl + yh,
        "pRed": r,
        "pContinue": pair_continue,
        "pAdjust": adjust,
        "pStop": stop,
        "pQualify": g.powi(QUALIFYING as i32),
    })
}

/// The first value, the mean's departure from it and the standard deviation, from the departures from the first value, so values far from
/// 0 keep the digits that differ.
fn mean_sd(values: &[f64]) -> (f64, f64, f64) {
    let n = values.len() as f64;
    let origin = values[0];
    let departures: Vec<f64> = values.iter().map(|v| v - origin).collect();
    let shift = fsum(departures.iter().copied()) / n;
    let sd = (fsum(departures.iter().map(|d| (d - shift) * (d - shift))) / (n - 1.0)).sqrt();
    (origin, shift, sd)
}

pub fn pre_control(input: &PreControlInput) -> Result<Value, EngineError> {
    let finite = |x: Option<f64>| x.filter(|x| x.is_finite());
    let (lsl, usl, target) = (finite(input.lsl), finite(input.usl), finite(input.target));
    let (zones, sides, center, offsets, anchor) = match (lsl, usl) {
        (None, None) => return Err(err("Give at least one specification limit.")),
        (Some(l), Some(u)) => {
            if l >= u {
                return Err(err("The lower specification limit must be below the upper one."));
            }
            if target.is_some() {
                return Err(err("With both limits the zones come from the tolerance; leave the target out."));
            }
            let quarter = (u - l) / 4.0;
            if !quarter.is_finite() || quarter == 0.0 {
                return Err(err("The tolerance is too wide or too narrow to work with."));
            }
            let offsets = Offsets { lsl: Some(0.0), lower: Some(quarter), upper: Some(3.0 * quarter), usl: Some(4.0 * quarter) };
            let lines = (Line::new(l + quarter, 4, [(3, l), (1, u)]), Line::new(u - quarter, 4, [(3, u), (1, l)]));
            (Zones { lsl, usl, lower_line: Some(lines.0), upper_line: Some(lines.1) }, "both", l + 2.0 * quarter, offsets, l)
        }
        (None, Some(u)) => {
            let base = target.unwrap_or(0.0);
            if base >= u {
                return Err(err("With only an upper limit, the target (0 if none is given) must be below it."));
            }
            let half = (u - base) / 2.0;
            if !half.is_finite() || half == 0.0 {
                return Err(err("The tolerance is too wide or too narrow to work with."));
            }
            let offsets = Offsets { lsl: None, lower: None, upper: Some(half), usl: Some(2.0 * half) };
            let line = Line::new(base + half, 2, [(1, base), (1, u)]);
            (Zones { lsl: None, usl, lower_line: None, upper_line: Some(line) }, "upper", base, offsets, base)
        }
        (Some(l), None) => {
            let Some(base) = target.filter(|t| *t > l) else {
                return Err(err("With only a lower limit, give a target above it."));
            };
            let half = (base - l) / 2.0;
            if !half.is_finite() || half == 0.0 {
                return Err(err("The tolerance is too wide or too narrow to work with."));
            }
            let offsets = Offsets { lsl: Some(0.0), lower: Some(half), upper: None, usl: None };
            let line = Line::new(l + half, 2, [(1, l), (1, base)]);
            (Zones { lsl, usl: None, lower_line: Some(line), upper_line: None }, "lower", base, offsets, l)
        }
    };
    if input.readings.len() > MOST_READINGS {
        return Err(EngineError::new(format!("Pre-Control takes at most {MOST_READINGS} readings.")));
    }
    let present: Vec<(usize, f64)> = input.readings.iter().enumerate().filter_map(|(i, x)| finite(*x).map(|x| (i, x))).collect();
    if present.is_empty() {
        return Err(err("Give at least one reading."));
    }
    let zone_of: Vec<Value> = input.readings.iter().map(|x| finite(*x).map_or(Value::Null, |x| json!(zones.of(x).name()))).collect();

    // The rules, step by step.
    let mut steps: Vec<Value> = Vec::new();
    let mut qualifying = true;
    let (mut count, mut last_yellow) = (0usize, false);
    let (mut pairs, mut stretch) = (0usize, 0usize);
    let mut stretches: Vec<usize> = Vec::new();
    let mut tally = [0usize; 6]; // qualified, continue, adjust (running), stop (red), stop (variation), adjust (qualification)
    let mut k = 0;
    while k < present.len() {
        if qualifying {
            let (i, x) = present[k];
            let zone = zones.of(x);
            let decision = if zone.red() || (zone.yellow() && last_yellow) {
                count = 0;
                last_yellow = false;
                tally[5] += 1;
                "adjust"
            } else if zone.yellow() {
                count = 0;
                last_yellow = true;
                "restart"
            } else {
                count += 1;
                last_yellow = false;
                if count == QUALIFYING {
                    qualifying = false;
                    stretch = 0;
                    tally[0] += 1;
                    "qualified"
                } else {
                    "count"
                }
            };
            let side = (decision == "adjust").then(|| if zone.high() { "high" } else { "low" });
            steps.push(json!({ "phase": "qualification", "readings": [i], "decision": decision, "count": count, "side": side }));
            k += 1;
        } else {
            if k + 1 >= present.len() {
                steps
                    .push(json!({ "phase": "running", "readings": [present[k].0], "decision": "incomplete", "count": null, "side": null }));
                break;
            }
            let ((i, a), (j, b)) = (present[k], present[k + 1]);
            let (za, zb) = (zones.of(a), zones.of(b));
            pairs += 1;
            stretch += 1;
            let (decision, side) = if za.red() || zb.red() {
                let red = if za.red() { za } else { zb };
                tally[3] += 1;
                ("stop", Some(if red.high() { "high" } else { "low" }))
            } else if za.yellow() && zb.yellow() {
                if za == zb {
                    tally[2] += 1;
                    ("adjust", Some(if za.high() { "high" } else { "low" }))
                } else {
                    tally[4] += 1;
                    ("stopVariation", None)
                }
            } else {
                tally[1] += 1;
                ("continue", None)
            };
            if decision != "continue" {
                qualifying = true;
                count = 0;
                last_yellow = false;
                stretches.push(stretch);
            }
            steps.push(json!({ "phase": "running", "readings": [i, j], "decision": decision, "count": null, "side": side }));
            k += 2;
        }
    }

    let counted = |wanted: fn(Zone) -> bool| present.iter().filter(|(_, x)| wanted(zones.of(*x))).count();
    let greens = counted(|z| z == Zone::Green);
    let yellows = counted(Zone::yellow);
    let reds = counted(Zone::red);
    let pairs_between = (!stretches.is_empty()).then(|| stretches.iter().sum::<usize>() as f64 / stretches.len() as f64);

    // The chances: centered processes at the table's indices, then the readings' own; each mean as
    // its offset from the anchor.
    let middle = match sides {
        "both" => 2.0 * offsets.lower.unwrap_or(0.0),
        "upper" => 0.0,
        _ => 2.0 * offsets.lower.unwrap_or(0.0),
    };
    let spread = |cpk: f64| -> f64 {
        match sides {
            "both" => offsets.usl.unwrap_or(0.0) / (6.0 * cpk),
            "upper" => offsets.usl.unwrap_or(0.0) / (3.0 * cpk),
            _ => middle / (3.0 * cpk),
        }
    };
    // The line a drifting mean reaches first: the nearer one with both limits.
    let line_near = |d: f64| -> f64 {
        match (offsets.lower, offsets.upper) {
            (Some(l), Some(u)) => {
                if d - l < u - d {
                    l
                } else {
                    u
                }
            }
            (Some(l), None) => l,
            (None, Some(u)) => u,
            _ => d,
        }
    };
    let row = |cpk: f64, d: f64, sigma: f64, own: bool| -> Value {
        let mut r = decision_chances(zone_chances(&offsets, d, sigma));
        let shifted = decision_chances(zone_chances(&offsets, line_near(d), sigma));
        r["pCatch"] = json!(1.0 - shifted["pContinue"].as_f64().unwrap_or(f64::NAN));
        r["cpk"] = json!(cpk);
        r["own"] = json!(own);
        r["mean"] = json!(anchor + d);
        r["sigma"] = json!(sigma);
        r
    };
    let mut table: Vec<Value> = TABLE_CPKS.iter().map(|&cpk| row(cpk, middle, spread(cpk), false)).collect();
    let values: Vec<f64> = present.iter().map(|(_, x)| *x).collect();
    let mut estimate = Value::Null;
    if values.len() >= 2 {
        let (origin, shift, sd) = mean_sd(&values);
        let mean = origin + shift;
        if sd > 0.0 && sd.is_finite() {
            // The mean's offset from the anchor, its departure from the first reading added last.
            let d = (origin - anchor) + shift;
            let cpk = match sides {
                "both" => (offsets.usl.unwrap_or(0.0) - d).min(d) / (3.0 * sd),
                "upper" => (offsets.usl.unwrap_or(0.0) - d) / (3.0 * sd),
                _ => d / (3.0 * sd),
            };
            estimate = json!({ "n": values.len(), "mean": mean, "sd": sd, "cpk": cpk });
            let mut own = row(cpk, d, sd, true);
            own["mean"] = json!(mean);
            table.push(own);
        }
    }

    Ok(json!({
        "sides": sides,
        "lsl": lsl,
        "usl": usl,
        "center": center,
        "lowerLine": zones.lower_line.map(|line| line.value),
        "upperLine": zones.upper_line.map(|line| line.value),
        "zones": zone_of,
        "steps": steps,
        "readings": present.len(),
        "greens": greens,
        "yellows": yellows,
        "reds": reds,
        "qualified": tally[0],
        "pairs": pairs,
        "continues": tally[1],
        "adjustments": tally[2],
        "stops": tally[3],
        "variationStops": tally[4],
        "qualificationAdjustments": tally[5],
        "stretches": stretches,
        "pairsBetween": pairs_between,
        "running": !qualifying,
        "count": if qualifying { json!(count) } else { Value::Null },
        "estimate": estimate,
        "table": table,
    }))
}
