//! The Python that several of v1's scripts share (src/analyses/pythonParts.ts), translated line by
//! line: histogram bars centred on round numbers (`BINS_CODE`), the quartiles (`QUARTILES_CODE`)
//! and Tukey's box (`BOX_CODE`); and `PyDict`, a Python dict's keys in order.

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use statlab_core::fsum;
use statlab_core::sum::np_quantile_weibull;

use crate::EngineError;

/// A Python dict with string keys, in the order they were first set: setting a key again replaces
/// its value in place, as `{"a": 1, "b": 2, "a": 3}` is `{"a": 3, "b": 2}`.
#[derive(Debug, Clone, PartialEq)]
pub struct PyDict<T>(pub Vec<(String, T)>);

impl<T> PyDict<T> {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn insert(&mut self, key: &str, value: T) {
        match self.0.iter_mut().find(|(name, _)| name == key) {
            Some(entry) => entry.1 = value,
            None => self.0.push((key.to_owned(), value)),
        }
    }
}

/// What a Python dict literal such as `charts = {...}` keeps of a list of named entries: for a name
/// given twice, the last entry's data at the first one's place, so data given earlier is never
/// worked out (and never refused).
pub fn dict_literal<T>(items: &[T], name: fn(&T) -> &str) -> Vec<&T> {
    let mut kept: Vec<&T> = Vec::new();
    for item in items {
        match kept.iter_mut().find(|k| name(k) == name(item)) {
            Some(k) => *k = item,
            None => kept.push(item),
        }
    }
    kept
}

/// `math.fsum`, which raises where `fsum` gives NaN or an infinity: `ValueError` for both
/// infinities, `OverflowError` for finite values whose total is too large.
pub fn py_fsum(values: &[f64]) -> Result<f64, EngineError> {
    let total = fsum(values.iter().copied());
    let mut finite = true;
    let mut nan = false;
    for v in values {
        finite &= v.is_finite();
        nan |= v.is_nan();
    }
    if (total.is_nan() && !nan) || (total.is_infinite() && finite) {
        return Err(EngineError::new("The values add up to more than the largest number there is (about 1.8e308)."));
    }
    Ok(total)
}

impl<T> Default for PyDict<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Serialize> Serialize for PyDict<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Histogram bars: their edges, one more than their counts (both empty with no data).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bins {
    pub edges: Vec<f64>,
    pub counts: Vec<u64>,
}

/// 10^k for 0 <= k <= 22, each exact.
const POW10: [f64; 23] =
    [1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22];

/// Python's `10 ** k` for an integer k: exact (an int) from 0 up, `pow(10.0, k)` below, which
/// Pyodide rounds correctly; so does 1 / 10^−k down to 10^−22, where the libm crate's `powf` in
/// WebAssembly can be an ulp off (at k = −11, −17, −20 and −21).
pub(crate) fn ten_to(k: f64) -> f64 {
    if (0.0..=22.0).contains(&k) {
        POW10[k as usize]
    } else if (-22.0..0.0).contains(&k) {
        1.0 / POW10[(-k) as usize]
    } else {
        10f64.powf(k)
    }
}

/// The error where v1's Python raises dividing the data into equal widths: `math.log10` of a width
/// that underflowed to 0, or `math.floor` of one that overflowed to infinity.
pub(crate) fn no_equal_widths() -> EngineError {
    EngineError::new("These values are too close to 0 or too far apart to divide into intervals of equal width.")
}

/// |x|·10^d rounded half to even to a whole number, worked out exactly from x's binary digits
/// (x = m·2^e, so x·10^d = m·5^d·2^(e+d)); None when it is 2^53 or more.
fn scaled_round(x: f64, d: u32) -> Option<f64> {
    let bits = x.abs().to_bits();
    let (exponent, fraction) = (((bits >> 52) & 0x7ff) as i32, bits & ((1 << 52) - 1));
    let (m, e) = if exponent == 0 { (fraction, -1074) } else { (fraction | (1 << 52), exponent - 1075) };
    let product = u128::from(m) * 5u128.pow(d);
    let shift = e + d as i32;
    let whole = if shift >= 0 {
        if shift >= 53 || product >= (1u128 << 53) >> shift {
            return None;
        }
        product << shift
    } else if shift <= -128 {
        0
    } else {
        let s = shift.unsigned_abs();
        let (quotient, rest, half) = (product >> s, product & ((1u128 << s) - 1), 1u128 << (s - 1));
        if rest > half || (rest == half && quotient & 1 == 1) { quotient + 1 } else { quotient }
    };
    (whole < 1 << 53).then_some(whole as f64)
}

/// Python's `round(x, digits)`: the decimal with that many digits closest to x's exact value, ties
/// to even, read back as the nearest double (CPython works through the decimal string; here the
/// whole number of 10^−digits is exact and the one division rounds correctly). Past 22 digits, as
/// for the bars of values near 1e-200, through the decimal string too: Rust writes x's exact value
/// to that many decimals and reads the nearest double back (a tie needs x's binary digits to end
/// exactly there, which they cannot below 10^−22).
fn round_to(x: f64, digits: usize) -> f64 {
    if !x.is_finite() {
        return x;
    }
    if digits > 22 {
        return format!("{x:.digits$}").parse().unwrap_or(x);
    }
    match scaled_round(x, digits as u32) {
        Some(whole) => (whole / POW10[digits]).copysign(x),
        // A number this large has no digits that fine to round away.
        None => x,
    }
}

/// `float(f"{x:.12g}")`: x to 12 significant digits.
pub(crate) fn significant_12(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let mut power = x.abs().log10().floor();
    if x.abs() >= ten_to(power + 1.0) {
        power += 1.0;
    } else if x.abs() < ten_to(power) {
        power -= 1.0;
    }
    let digits = 11.0 - power;
    if digits >= 0.0 {
        round_to(x, digits as usize)
    } else {
        // 1e12 and up, which a histogram's width never reaches in practice: close, not exact.
        let unit = ten_to(-digits);
        (x / unit).round_ties_even() * unit
    }
}

/// Python's `max(a, b)`: a unless b is larger.
pub(crate) fn py_max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// 1, 2 or 5 times a power of ten, at least raw; an error where the Python raises (raw 0 or
/// infinite) or finds none (raw so small its power of ten underflows to 0).
fn nice(raw: f64) -> Result<f64, EngineError> {
    if !(raw > 0.0 && raw.is_finite()) {
        return Err(no_equal_widths());
    }
    let power = ten_to(raw.log10().floor());
    for unit in [1.0, 2.0, 5.0, 10.0] {
        if raw <= unit * power * (1.0 + 1e-9) {
            return Ok(unit * power);
        }
    }
    Err(no_equal_widths())
}

/// Bars of equal width centred on round numbers: about √n of them (5 to 25), never narrower than
/// the data's own resolution, so data recorded to 0.01 never leave every other bar empty. A value on
/// the edge between two bars counts in the right one; one on the outer edge of the last bar, in it.
/// `data` is sorted.
pub fn histogram(data: &[f64], resolution: f64) -> Result<Bins, EngineError> {
    let n = data.len();
    if n == 0 {
        return Ok(Bins { edges: Vec::new(), counts: Vec::new() });
    }
    let (lo, hi) = (data[0], data[n - 1]);
    let mut width;
    if hi > lo {
        let bars = ((n as f64).sqrt().ceil()).clamp(5.0, 25.0);
        width = py_max(nice((hi - lo) / bars)?, resolution);
        // Rounding the width up can leave fewer than 5 bars (0.03 becomes 0.05); then take the next
        // smaller round width (5 → 2, 2 → 1, 1 → 0.5), if the data's resolution allows it.
        let lead = (width / ten_to((width.log10() + 1e-9).floor())).round_ties_even();
        let smaller = significant_12(width * if lead == 5.0 { 0.4 } else { 0.5 });
        if (hi / width).round_ties_even() - (lo / width).round_ties_even() + 1.0 < 5.0 && smaller >= resolution * (1.0 - 1e-9) {
            width = smaller;
        }
    } else {
        width = py_max(resolution, if lo != 0.0 { nice(lo.abs() * 0.1)? } else { 1.0 });
    }
    let first = (lo / width).round_ties_even() * width - width / 2.0;
    let bars = (((hi / width).round_ties_even() * width + width / 2.0 - first) / width).round_ties_even();
    // Near the largest double the top edge overflows, and the count of bars with it.
    if !(first.is_finite() && bars.is_finite() && bars <= 1e6) {
        return Err(no_equal_widths());
    }
    let bars = bars as usize;
    // Edges rounded to the width's decimals: 25.01, not 25.009999999999998, so a value recorded as
    // 25.01 compares equal to the edge it sits on.
    let digits = (1.0 - width.log10().floor()).max(0.0) as usize;
    let edges: Vec<f64> = (0..=bars).map(|i| round_to(first + i as f64 * width, digits)).collect();
    // np.searchsorted(edges, data, side="right") − 1, clipped to the bars, then np.bincount.
    let mut counts = vec![0; bars.max(1)];
    let top = bars.saturating_sub(1);
    for &x in data {
        let index = edges.partition_point(|edge| *edge <= x).saturating_sub(1);
        counts[index.min(top)] += 1;
    }
    counts.truncate(bars);
    Ok(Bins { edges, counts })
}

/// Q1, median and Q3 at rank (n + 1)p of the sorted data, interpolating between neighbours
/// (definition 6 of Hyndman and Fan, 1996; NIST/SEMATECH e-Handbook, section 7.2.6.2).
pub fn quartiles(data: &[f64]) -> (f64, f64, f64) {
    (np_quantile_weibull(data, 0.25), np_quantile_weibull(data, 0.5), np_quantile_weibull(data, 0.75))
}

/// Tukey's box: whiskers to the lowest and highest values within 1.5 × IQR of the box, and the
/// values beyond them, the outliers, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Whiskers {
    pub low: f64,
    pub high: f64,
    pub outliers: Vec<f64>,
}

/// Whiskers to the lowest and highest values within 1.5 × IQR of the box (Tukey, 1977); the values
/// beyond them are outliers. `data` is sorted.
pub fn tukey_box(data: &[f64], q1: f64, q3: f64) -> Whiskers {
    let (low_fence, high_fence) = (q1 - 1.5 * (q3 - q1), q3 + 1.5 * (q3 - q1));
    let inside: Vec<f64> = data.iter().copied().filter(|x| *x >= low_fence && *x <= high_fence).collect();
    Whiskers {
        low: inside.iter().copied().reduce(f64::min).unwrap_or(q1),
        high: inside.iter().copied().reduce(f64::max).unwrap_or(q3),
        outliers: data.iter().copied().filter(|x| *x < low_fence || *x > high_fence).collect(),
    }
}

/// `np.linspace(start, stop, num)` for num >= 2 and start != stop: i·step + start with step =
/// (stop − start)/(num − 1), and the last point exactly `stop`.
pub(crate) fn linspace(start: f64, stop: f64, num: usize) -> Vec<f64> {
    let step = (stop - start) / (num - 1) as f64;
    let mut out: Vec<f64> = (0..num).map(|i| i as f64 * step + start).collect();
    out[num - 1] = stop;
    out
}

/// Values within the range squares keep: their sizes at most 1e150 and, when they differ at all,
/// their spread at least 1e-150. Beyond, a standard deviation's squares overflow or underflow and
/// the results would be noise, so the command refuses them with what to do.
pub(crate) fn in_square_range<'a>(values: impl IntoIterator<Item = &'a f64>) -> Result<(), crate::EngineError> {
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in values {
        if v.is_finite() {
            low = low.min(v);
            high = high.max(v);
        }
    }
    if low > high {
        return Ok(());
    }
    if low.abs() > 1e150 || high.abs() > 1e150 {
        return Err(crate::EngineError::new(
            "Values beyond 1e150 in size are too large to work with here: record them in larger units (divide them all by the same power of ten).",
        ));
    }
    if high > low && high - low < 1e-150 {
        return Err(crate::EngineError::new(
            "Values that differ by less than 1e-150 are too close to work with here: record them in smaller units (multiply them all by the same power of ten).",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_as_python_does() {
        // Python: round(x, d), from the exact binary value, ties to even.
        for (x, digits, python) in [
            (0.5, 0, 0.0),
            (1.5, 0, 2.0),
            (2.5, 0, 2.0),
            (-0.5, 0, -0.0),
            (0.125, 2, 0.12),
            (0.375, 2, 0.38),
            (2.675, 2, 2.67),
            (24.995, 2, 25.0),
            (24.974999999999998, 3, 24.975),
            (25.009999999999998, 2, 25.01),
            (1.0000000000005, 12, 1.000000000001),
            (-1.23456, 3, -1.235),
            (1e300, 2, 1e300),
            (5e-324, 5, 0.0),
            (123_456_789.123_456_8, 4, 123456789.1235),
        ] {
            let found = round_to(x, digits);
            assert_eq!(found.to_bits(), f64::to_bits(python), "round({x}, {digits}) = {found}, Python {python}");
        }
    }

    #[test]
    fn keeps_twelve_significant_digits_as_python_does() {
        // Python: float(f"{x:.12g}").
        for (x, python) in [
            (0.1 + 0.2, 0.3),
            (1.0 / 3.0, 0.333333333333),
            (0.020000000000000004, 0.02),
            (9.9999999999995, 10.0),
            (4.000000000000001e-11, 4e-11),
            (123456.78901234567, 123456.789012),
        ] {
            assert_eq!(significant_12(x).to_bits(), f64::to_bits(python), "{x}");
        }
    }
}
