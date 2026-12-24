//! Stat › Quality Tools › Run chart, Chunky-data check and Cause-and-effect diagram. Translations of
//! the Python in src/analyses/runChart.ts, chunky.ts and causeEffect.ts, line by line, with d2 and
//! d3 from statlab-core's `constants`, CPython's `math.fsum`, and exact whole numbers of any size
//! for `increment_of`, where Python's Decimal and int do the work.

use serde::{Deserialize, Serialize};
use statlab_core::constants::range_constants;
use statlab_core::pymath::erfc;
use statlab_core::sum::{np_median, np_sum, sort_floats};

use crate::EngineError;
use crate::descriptive::present;
use crate::parts::{PyDict, dict_literal, py_fsum};

/// One chart's or check's data, as the scripts' `charts` hold it: single values, or subgroups.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Series {
    pub name: String,
    pub values: Option<Vec<Option<f64>>>,
    pub subgroups: Option<Vec<Vec<Option<f64>>>>,
}

fn data_error() -> EngineError {
    EngineError::new("The input is not what this command takes: a chart has neither values nor subgroups.")
}

/// A missing value (None) as the scripts' nan.
fn nan_for_missing(values: &[Option<f64>]) -> Vec<f64> {
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        out.push(value.unwrap_or(f64::NAN));
    }
    out
}

// ——— Run chart ———

/// The run chart script's variables: `charts`, and `plot`, "mean" or "median".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunChartInput {
    pub charts: Vec<Series>,
    pub plot: String,
}

/// Runs about the median.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunsAbout {
    pub runs: usize,
    pub expected: f64,
    pub above: usize,
    pub below: usize,
    pub on_median: usize,
    pub longest: usize,
    pub first: usize,
    pub last: usize,
    pub z: Option<f64>,
    pub clustering: Option<f64>,
    pub mixtures: Option<f64>,
}

/// Runs up or down.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunsUpDown {
    pub runs: usize,
    pub expected: f64,
    pub flat: usize,
    pub longest: usize,
    pub first: usize,
    pub last: usize,
    pub z: Option<f64>,
    pub trends: Option<f64>,
    pub oscillation: Option<f64>,
}

/// One chart in the run chart's `result`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunChartRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    pub points: Vec<f64>,
    pub median: Option<f64>,
    pub about: Option<RunsAbout>,
    pub updown: Option<RunsUpDown>,
}

/// P(Z <= z) for a standard normal Z.
fn phi(z: f64) -> f64 {
    0.5 * erfc(-z / std::f64::consts::SQRT_2)
}

/// The points: each value, or each subgroup's mean or median (nan for a subgroup with no values),
/// and the observations behind them.
fn points_of(chart: &Series, plot: &str) -> Result<(Vec<f64>, Vec<f64>), EngineError> {
    if let Some(values) = &chart.values {
        let x = nan_for_missing(values);
        return Ok((x.clone(), x));
    }
    let subgroups = chart.subgroups.as_ref().ok_or_else(data_error)?;
    let (mut points, mut observations) = (Vec::with_capacity(subgroups.len()), Vec::new());
    for group in subgroups {
        let mut g = present(group);
        if g.is_empty() {
            points.push(f64::NAN);
        } else if plot == "median" {
            sort_floats(&mut g);
            points.push(np_median(&g));
        } else {
            points.push(py_fsum(&g)? / g.len() as f64);
        }
        observations.extend_from_slice(&nan_for_missing(group));
    }
    Ok((points, observations))
}

/// Runs of equal flags, each as (flag, first, last) (positions counting from 0).
fn stretches(flags: &[bool]) -> Vec<(bool, usize, usize)> {
    let mut out: Vec<(bool, usize, usize)> = Vec::new();
    for (k, &flag) in flags.iter().enumerate() {
        match out.last_mut() {
            Some(run) if run.0 == flag => run.2 = k,
            _ => out.push((flag, k, k)),
        }
    }
    out
}

/// The first of the longest runs, as Python's `max` with a key gives it.
fn longest(runs: &[(bool, usize, usize)]) -> (usize, usize) {
    let mut best = (runs[0].1, runs[0].2);
    for run in runs {
        if run.2 - run.1 > best.1 - best.0 {
            best = (run.1, run.2);
        }
    }
    best
}

/// Python's true division of two whole numbers: exact up to 2^53, where both convert exactly and
/// the one division rounds correctly; beyond, within a unit or two in the last place.
fn int_div(a: i128, b: i128) -> f64 {
    a as f64 / b as f64
}

/// Runs above and below the median: m points above it, n on or below it (a point on the median
/// belongs to the run below), N = m + n, E(R) = 1 + 2mn/N and Var(R) = 2mn(2mn − N) / (N²(N − 1)).
fn runs_about_median(x: &[f64], place: &[usize], median: f64) -> RunsAbout {
    let mut above = Vec::with_capacity(x.len());
    let (mut m, mut on_median) = (0, 0);
    for &v in x {
        above.push(v > median);
        m += usize::from(v > median);
        on_median += usize::from(v == median);
    }
    let big_n = x.len();
    let n = big_n - m;
    let runs = stretches(&above);
    let (first, last) = longest(&runs);
    let (two_mn, total) = (2 * (m as i128) * (n as i128), big_n as i128);
    let expected = 1.0 + int_div(two_mn, total);
    let numerator = two_mn * (two_mn - total);
    let variance = if big_n > 1 { int_div(numerator, total * total * (total - 1)) } else { 0.0 };
    // Exactly 0 when the numerator is.
    let z = (big_n > 1 && numerator > 0).then(|| (runs.len() as f64 - expected) / variance.sqrt());
    RunsAbout {
        runs: runs.len(),
        expected,
        above: m,
        below: n,
        on_median,
        longest: last - first + 1,
        first: place[first],
        last: place[last],
        z,
        clustering: z.map(phi),
        mixtures: z.map(|z| phi(-z)),
    }
}

/// Runs up and runs down. A step to an equal value neither rises nor falls, so it is left out: the
/// test runs on the points with each repeat of the value before it dropped, N of them, as the runs
/// up and down are defined for distinct neighbours. E(V) = (2N − 1)/3 and Var(V) = (16N − 29)/90.
/// The longest run counts its points, one more than its steps. With fewer than two distinct
/// neighbours there is no step to test, and no p-value.
fn runs_up_down(x: &[f64], place: &[usize]) -> Option<RunsUpDown> {
    if x.len() < 2 {
        return None;
    }
    let (mut kept, mut at) = (vec![x[0]], vec![place[0]]);
    let mut flat = 0;
    for k in 1..x.len() {
        if x[k] == x[k - 1] {
            flat += 1;
        } else {
            kept.push(x[k]);
            at.push(place[k]);
        }
    }
    let big_n = kept.len();
    if big_n < 2 {
        return Some(RunsUpDown {
            runs: 0,
            expected: 0.0,
            flat,
            longest: x.len(),
            first: place[0],
            last: place[x.len() - 1],
            z: None,
            trends: None,
            oscillation: None,
        });
    }
    let mut rising = Vec::with_capacity(big_n - 1);
    for k in 1..big_n {
        rising.push(kept[k] > kept[k - 1]);
    }
    let runs = stretches(&rising);
    let (first, last) = longest(&runs);
    let expected = (2 * big_n - 1) as f64 / 3.0;
    let z = (runs.len() as f64 - expected) / ((16 * big_n - 29) as f64 / 90.0).sqrt();
    Some(RunsUpDown {
        runs: runs.len(),
        expected,
        flat,
        longest: last - first + 2,
        first: at[first],
        last: at[last + 1],
        z: Some(z),
        trends: Some(phi(z)),
        oscillation: Some(phi(-z)),
    })
}

/// The run chart's `result`: the points, their median (the center line) and both tests, over the
/// points there are, for each chart by name.
pub fn run_chart(input: &RunChartInput) -> Result<PyDict<RunChartRow>, EngineError> {
    let mut result = PyDict::new();
    for chart in dict_literal(&input.charts, series_name) {
        let (points, observations) = points_of(chart, &input.plot)?;
        let (mut place, mut x) = (Vec::new(), Vec::new());
        for (k, &point) in points.iter().enumerate() {
            if !point.is_nan() {
                place.push(k);
                x.push(point);
            }
        }
        let mut observed = 0;
        for v in &observations {
            observed += usize::from(!v.is_nan());
        }
        let mut row = RunChartRow { n: observed, missing: observations.len() - observed, points, median: None, about: None, updown: None };
        if !x.is_empty() {
            let mut sorted = x.clone();
            sort_floats(&mut sorted);
            let median = np_median(&sorted);
            row.median = Some(median);
            row.about = Some(runs_about_median(&x, &place, median));
            row.updown = runs_up_down(&x, &place);
        }
        result.insert(&chart.name, row);
    }
    Ok(result)
}

// ——— Chunky-data check ———

/// The chunky-data check's variables: `charts`, and the measurement `increment` (None finds it).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChunkyInput {
    pub charts: Vec<Series>,
    pub increment: Option<f64>,
}

/// The range chart's limits for one subgroup size, and the possible values of the range within them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChunkyLimits {
    pub n: u32,
    pub ranges: usize,
    pub zeros: usize,
    pub center: f64,
    pub ucl: f64,
    pub lcl: Option<f64>,
    pub values: f64,
    pub verdict: &'static str,
}

/// One check in the chunky-data check's `result`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChunkyRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    pub increment: Option<f64>,
    pub distinct: usize,
    pub ranges: Vec<f64>,
    pub sigma: Option<f64>,
    pub center: Vec<f64>,
    pub ucl: Vec<f64>,
    pub lcl: Vec<f64>,
    pub limits: Vec<ChunkyLimits>,
}

/// A whole number of any size, as base-2^64 digits, least significant first, with no zero digits
/// on top (zero has none): what Python's int does for `increment_of`.
#[derive(Clone, PartialEq)]
pub(crate) struct Whole(Vec<u64>);

impl Whole {
    pub(crate) fn from(value: u64) -> Self {
        let mut out = Whole(vec![value]);
        out.trim();
        out
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// self × factor + carry.
    fn mul_add(&mut self, factor: u64, carry: u64) {
        let mut carry = u128::from(carry);
        for digit in &mut self.0 {
            let product = u128::from(*digit) * u128::from(factor) + carry;
            *digit = product as u64;
            carry = product >> 64;
        }
        if carry > 0 {
            self.0.push(carry as u64);
        }
        self.trim();
    }

    /// self × 10^power.
    pub(crate) fn times_ten_to(&mut self, mut power: u32) {
        while power > 0 {
            let step = power.min(19);
            self.mul_add(10u64.pow(step), 0);
            power -= step;
        }
    }

    /// Divide by `divisor` in place, giving the remainder.
    fn div_rem(&mut self, divisor: u64) -> u64 {
        let mut rest = 0u128;
        for digit in self.0.iter_mut().rev() {
            let current = (rest << 64) | u128::from(*digit);
            *digit = (current / u128::from(divisor)) as u64;
            rest = current % u128::from(divisor);
        }
        self.trim();
        rest as u64
    }

    pub(crate) fn less_than(&self, other: &Whole) -> bool {
        if self.0.len() != other.0.len() {
            return self.0.len() < other.0.len();
        }
        for k in (0..self.0.len()).rev() {
            if self.0[k] != other.0[k] {
                return self.0[k] < other.0[k];
            }
        }
        false
    }

    pub(crate) fn add(&self, other: &Whole) -> Whole {
        let mut out = Vec::with_capacity(self.0.len().max(other.0.len()) + 1);
        let mut carry = 0u128;
        for k in 0..self.0.len().max(other.0.len()) {
            let sum = u128::from(*self.0.get(k).unwrap_or(&0)) + u128::from(*other.0.get(k).unwrap_or(&0)) + carry;
            out.push(sum as u64);
            carry = sum >> 64;
        }
        out.push(carry as u64);
        let mut out = Whole(out);
        out.trim();
        out
    }

    /// self − other, for other no larger.
    pub(crate) fn sub(&self, other: &Whole) -> Whole {
        let mut out = Vec::with_capacity(self.0.len());
        let mut borrow = 0u64;
        for k in 0..self.0.len() {
            let (step, under) = self.0[k].overflowing_sub(*other.0.get(k).unwrap_or(&0));
            let (step, under_again) = step.overflowing_sub(borrow);
            out.push(step);
            borrow = u64::from(under || under_again);
        }
        let mut out = Whole(out);
        out.trim();
        out
    }

    fn trailing_zeros(&self) -> u32 {
        let mut bits = 0;
        for &digit in &self.0 {
            if digit != 0 {
                return bits + digit.trailing_zeros();
            }
            bits += 64;
        }
        bits
    }

    fn shift_right(&mut self, bits: u32) {
        let (words, bits) = ((bits / 64) as usize, bits % 64);
        if words > 0 {
            for k in 0..self.0.len() {
                self.0[k] = if k + words < self.0.len() { self.0[k + words] } else { 0 };
            }
        }
        if bits > 0 {
            for k in 0..self.0.len() {
                let high = if k + 1 < self.0.len() { self.0[k + 1] << (64 - bits) } else { 0 };
                self.0[k] = (self.0[k] >> bits) | high;
            }
        }
        self.trim();
    }

    fn shift_left(&mut self, bits: u32) {
        let (words, bits) = ((bits / 64) as usize, bits % 64);
        if bits > 0 {
            let mut carry = 0;
            for digit in &mut self.0 {
                let next = *digit >> (64 - bits);
                *digit = (*digit << bits) | carry;
                carry = next;
            }
            self.0.push(carry);
        }
        if words > 0 {
            let length = self.0.len();
            self.0.resize(length + words, 0);
            for k in (0..length).rev() {
                self.0[k + words] = self.0[k];
                self.0[k] = 0;
            }
        }
        self.trim();
    }

    /// The greatest common divisor, by Stein's binary algorithm.
    fn gcd(mut a: Whole, mut b: Whole) -> Whole {
        if a.is_zero() {
            return b;
        }
        if b.is_zero() {
            return a;
        }
        let shift = a.trailing_zeros().min(b.trailing_zeros());
        let zeros = a.trailing_zeros();
        a.shift_right(zeros);
        loop {
            let zeros = b.trailing_zeros();
            b.shift_right(zeros);
            if b.less_than(&a) {
                std::mem::swap(&mut a, &mut b);
            }
            b = b.sub(&a);
            if b.is_zero() {
                break;
            }
        }
        a.shift_left(shift);
        a
    }

    /// The decimal digits, most significant first (none for zero).
    fn decimal(&self) -> Vec<u8> {
        let mut rest = self.clone();
        let mut digits = Vec::new();
        while !rest.is_zero() {
            let mut chunk = rest.div_rem(10_000_000_000_000_000_000);
            for _ in 0..19 {
                digits.push(b'0' + (chunk % 10) as u8);
                chunk /= 10;
            }
        }
        while digits.last() == Some(&b'0') {
            digits.pop();
        }
        digits.reverse();
        digits
    }
}

/// `f"{x:.12g}"` as Python's Decimal reads it, for finite x: its sign, and its value to 12
/// significant digits as a whole number of at most 12 digits, without trailing zeros, times a
/// power of ten; zero as 0 × 10^0. Worked out from x's exact decimal expansion
/// (x = m·2^e = m·5^−e·10^e), rounded half to even, as CPython formats.
fn g12(x: f64) -> (bool, u64, i32) {
    let negative = x.is_sign_negative();
    let bits = x.abs().to_bits();
    let (exponent, fraction) = (((bits >> 52) & 0x7ff) as i32, bits & ((1 << 52) - 1));
    let (m, e) = if exponent == 0 { (fraction, -1074) } else { (fraction | (1 << 52), exponent - 1075) };
    if m == 0 {
        return (negative, 0, 0);
    }
    let mut exact = Whole::from(m);
    let mut power = 0;
    if e >= 0 {
        exact.shift_left(e as u32);
    } else {
        let mut fives = -e as u32;
        while fives > 0 {
            let step = fives.min(27);
            exact.mul_add(5u64.pow(step), 0);
            fives -= step;
        }
        power = e;
    }
    let digits = exact.decimal();
    let (mut whole, mut power) = if digits.len() <= 12 {
        (digits.iter().fold(0u64, |w, d| w * 10 + u64::from(d - b'0')), power)
    } else {
        let head = digits[..12].iter().fold(0u64, |w, d| w * 10 + u64::from(d - b'0'));
        let rest = &digits[12..];
        let up = match rest[0] {
            b'6'..=b'9' => true,
            b'5' => rest[1..].iter().any(|&d| d != b'0') || head % 2 == 1,
            _ => false,
        };
        (head + u64::from(up), power + (digits.len() - 12) as i32)
    };
    while whole % 10 == 0 {
        whole /= 10;
        power += 1;
    }
    (negative, whole, power)
}

/// The step between recorded values: the greatest common divisor of their differences, from the
/// values as written to 12 significant digits (so 0.1 + 0.2 counts as 0.3). None if all are equal.
pub fn increment_of(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let written: Vec<(bool, u64, i32)> = values.iter().map(|&v| g12(v)).collect();
    // The finest power of ten among them; any lower one gives the same step.
    let exponent = written.iter().map(|w| w.2).min().unwrap_or(0);
    let whole_of = |&(negative, digits, power): &(bool, u64, i32)| {
        let mut whole = Whole::from(digits);
        whole.times_ten_to((power - exponent) as u32);
        (negative && !whole.is_zero(), whole)
    };
    let first = whole_of(&written[0]);
    let mut step = Whole(Vec::new());
    for w in &written {
        let (negative, whole) = whole_of(w);
        // |w − first|, from the signs and sizes.
        let difference = if negative != first.0 {
            whole.add(&first.1)
        } else if whole.less_than(&first.1) {
            first.1.sub(&whole)
        } else {
            whole.sub(&first.1)
        };
        step = Whole::gcd(step, difference);
    }
    if step.is_zero() {
        return None;
    }
    // float(Decimal(step).scaleb(exponent)), correctly rounded as serde_json reads a number.
    let mut text = step.decimal();
    text.push(b'e');
    if exponent < 0 {
        text.push(b'-');
    }
    let start = text.len();
    let mut power = exponent.unsigned_abs();
    loop {
        text.insert(start, b'0' + (power % 10) as u8);
        power /= 10;
        if power == 0 {
            break;
        }
    }
    // The same reader as every command's input, so that no second copy of serde_json's parser comes in.
    // It refuses a number past the largest double, which Python's float(Decimal) makes infinite.
    Some(serde_json::from_str(std::str::from_utf8(&text).ok()?).unwrap_or(f64::INFINITY))
}

fn series_name(series: &Series) -> &str {
    &series.name
}

/// How many different values there are as written to 12 significant digits (−0 apart from 0, as
/// their text differs): each as one number that keeps its sign, digits and power apart.
fn distinct_written(values: &[f64]) -> usize {
    let mut keys = Vec::with_capacity(values.len());
    for &v in values {
        let (negative, digits, power) = g12(v);
        keys.push(((u64::from(negative) << 50) | (((power + 512) as u64) << 40) | digits) as f64);
    }
    sort_floats(&mut keys);
    let mut count = 0;
    for k in 0..keys.len() {
        count += usize::from(k == 0 || keys[k] != keys[k - 1]);
    }
    count
}

fn domain_error() -> EngineError {
    EngineError::new("The range chart's limits are too large to count the possible values within them.")
}

/// The values the range can take, multiples of the increment with zero included, from the lower
/// limit (from zero when the chart has none) up to the upper limit, limits included; an error where
/// Python's `math.floor` or `math.ceil` raises (an infinite or undefined limit).
pub fn possible_values(increment: Option<f64>, lcl: Option<f64>, ucl: f64) -> Result<f64, EngineError> {
    let Some(increment) = increment else {
        // All the values are equal: the only range is zero.
        return Ok(1.0);
    };
    let (low, high) = (lcl.unwrap_or(0.0) / increment - 1e-9, ucl / increment + 1e-9);
    if !low.is_finite() || !high.is_finite() {
        return Err(domain_error());
    }
    let (first, last) = (low.ceil(), high.floor());
    Ok((last - first + 1.0).max(0.0))
}

/// Wheeler's rule: with subgroups of 2 and with moving ranges, three or fewer possible values mean
/// chunky data and four is the borderline; with subgroups of 3 or more, four or fewer mean chunky
/// data and five is the borderline. Fewer than the threshold is severe chunkiness.
fn verdict(count: f64, n: u32) -> &'static str {
    let threshold = if n == 2 { 3.0 } else { 4.0 };
    if count > threshold + 1.0 {
        "adequate"
    } else if count == threshold + 1.0 {
        "borderline"
    } else if count == threshold {
        "chunky"
    } else {
        "severe"
    }
}

/// NumPy's `np.ptp`: the largest less the smallest.
fn ptp(values: &[f64]) -> f64 {
    let (mut low, mut high) = (values[0], values[0]);
    for &v in values {
        if v < low {
            low = v;
        }
        if v > high {
            high = v;
        }
    }
    high - low
}

/// The range chart, point by point, from σ within subgroups estimated by the average range
/// (weighted by d2²/d3² when the subgroups differ in size), and the possible values of the range
/// within its limits for each subgroup size.
fn check(chart: &Series, increment: Option<f64>) -> Result<ChunkyRow, EngineError> {
    let (data, ranges, sizes, total) = if let Some(values) = &chart.values {
        let x = nan_for_missing(values);
        let data = present(values);
        // The moving range of each value and the one before; none where either is missing. (With
        // no values at all, NumPy's concatenate still gives the one nan.)
        let (mut ranges, mut sizes) = (vec![f64::NAN], vec![0]);
        for k in 1..x.len() {
            let range = (x[k] - x[k - 1]).abs();
            ranges.push(range);
            sizes.push(if range.is_nan() { 0 } else { 2 });
        }
        (data, ranges, sizes, x.len())
    } else {
        let subgroups = chart.subgroups.as_ref().ok_or_else(data_error)?;
        let (mut data, mut ranges, mut sizes, mut total) = (Vec::new(), Vec::new(), Vec::new(), 0);
        for group in subgroups {
            let g = present(group);
            ranges.push(if g.len() >= 2 { ptp(&g) } else { f64::NAN });
            sizes.push(if g.len() >= 2 { g.len() as u32 } else { 0 });
            total += group.len();
            data.extend_from_slice(&g);
        }
        (data, ranges, sizes, total)
    };
    let step = if increment.is_some() { increment } else { increment_of(&data) };
    let length = ranges.len();
    let mut row = ChunkyRow {
        n: data.len(),
        missing: total - data.len(),
        increment: step,
        distinct: distinct_written(&data),
        ranges,
        sigma: None,
        center: vec![f64::NAN; length],
        ucl: vec![f64::NAN; length],
        lcl: vec![f64::NAN; length],
        limits: Vec::new(),
    };
    let mut used = Vec::new();
    for (k, &n) in sizes.iter().enumerate() {
        if n >= 2 {
            used.push(k);
        }
    }
    if used.is_empty() {
        return Ok(row);
    }
    let (mut terms, mut weights) = (Vec::with_capacity(used.len()), Vec::with_capacity(used.len()));
    for &k in &used {
        let (d2, d3) = range_constants(sizes[k]);
        let weight = (d2 * d2) / (d3 * d3);
        terms.push(weight * row.ranges[k] / d2);
        weights.push(weight);
    }
    let sigma = np_sum(&terms) / np_sum(&weights);
    row.sigma = Some(sigma);
    // Each subgroup size once, smallest first (an insertion, as there are few).
    let mut kinds: Vec<u32> = Vec::new();
    for &k in &used {
        let n = sizes[k];
        if !kinds.contains(&n) {
            let at = kinds.iter().position(|&other| other > n).unwrap_or(kinds.len());
            kinds.insert(at, n);
        }
    }
    for n in kinds {
        let (d2n, d3n) = range_constants(n);
        let (upper, lower) = ((d2n + 3.0 * d3n) * sigma, (d2n - 3.0 * d3n) * sigma);
        let lower = (lower > 0.0).then_some(lower);
        let (mut count, mut zeros) = (0, 0);
        for &k in &used {
            if sizes[k] == n {
                (row.center[k], row.ucl[k], row.lcl[k]) = (d2n * sigma, upper, lower.unwrap_or(f64::NAN));
                count += 1;
                zeros += usize::from(row.ranges[k] == 0.0);
            }
        }
        let values = possible_values(step, lower, upper)?;
        row.limits.push(ChunkyLimits {
            n,
            ranges: count,
            zeros,
            center: d2n * sigma,
            ucl: upper,
            lcl: lower,
            values,
            verdict: verdict(values, n),
        });
    }
    Ok(row)
}

/// The chunky-data check's `result`: each check by name.
pub fn chunky_check(input: &ChunkyInput) -> Result<PyDict<ChunkyRow>, EngineError> {
    let mut result = PyDict::new();
    for chart in dict_literal(&input.charts, series_name) {
        result.insert(&chart.name, check(chart, input.increment)?);
    }
    Ok(result)
}

// ——— Cause-and-effect diagram ———

/// A branch: its label and the cells of its column of causes (None for an empty cell).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    pub label: String,
    pub cells: Vec<Option<String>>,
}

/// The diagram script's variables: `effect`, `branches` and `drop_empty`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CauseEffectInput {
    pub effect: String,
    pub branches: Vec<Branch>,
    pub drop_empty: bool,
}

/// A branch as the diagram shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BranchOutput {
    pub label: String,
    pub causes: Vec<String>,
}

/// The diagram's `result`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CauseEffectOutput {
    pub effect: String,
    pub branches: Vec<BranchOutput>,
}

/// Most causes a branch keeps (`MAX_CAUSES` in src/analyses/causeEffect.ts).
const MAX_CAUSES: usize = 200;

/// Python's `str.strip()`: Unicode white space, and the separators U+001C to U+001F, which Python
/// counts as white space and Rust does not.
fn py_strip(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

/// A branch's causes: blank cells and repeats left out, in the order they first appear.
fn causes_of(cells: &[Option<String>]) -> Vec<String> {
    let mut causes: Vec<String> = Vec::new();
    for cell in cells {
        let text = py_strip(cell.as_deref().unwrap_or(""));
        if !text.is_empty() && !causes.iter().any(|cause| cause == text) {
            causes.push(text.to_owned());
        }
    }
    causes.truncate(MAX_CAUSES);
    causes
}

/// The diagram's `result`: the effect, and each branch with its causes.
pub fn cause_effect(input: &CauseEffectInput) -> CauseEffectOutput {
    let mut branches = Vec::with_capacity(input.branches.len());
    for branch in &input.branches {
        let causes = causes_of(&branch.cells);
        if !(input.drop_empty && causes.is_empty()) {
            branches.push(BranchOutput { label: branch.label.clone(), causes });
        }
    }
    CauseEffectOutput { effect: input.effect.clone(), branches }
}
