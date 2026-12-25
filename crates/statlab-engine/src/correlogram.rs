//! Autocorrelation, partial autocorrelation and cross correlation (P9, Stat › Time Series): how a
//! series moves with its own past, and how two series move together at a shift.
//!
//! - Autocorrelation at lag k: rₖ = Σₜ₌₁ⁿ⁻ᵏ (xₜ − x̄)(xₜ₊ₖ − x̄) / Σₜ (xₜ − x̄)² (Box, Jenkins, Reinsel and
//!   Ljung, Time Series Analysis, 5th ed., section 2.1.4), its standard error by Bartlett's formula
//!   SEₖ = √((1 + 2·Σₘ₌₁ᵏ⁻¹ rₘ²)/n), t = rₖ/SEₖ, the limits ±t(n − 1; 0.975)·SEₖ (as common quality
//!   software's methods page gives them), and Ljung and Box's Q = n(n + 2)·Σⱼ₌₁ᵏ rⱼ²/(n − j) with its
//!   p-value from chi-square on k degrees of freedom.
//! - Partial autocorrelation: φₖₖ by the Durbin-Levinson recursion on those rₖ (Box et al., section
//!   3.2.6), its standard error 1/√n, t = φₖₖ·√n and the limits ±t(n − 1; 0.975)/√n.
//! - Cross correlation of two series of one length: rₓᵧ(k) = Σₜ (xₜ₊ₖ − x̄)(yₜ − ȳ) / √(Σ(x − x̄)²·Σ(y − ȳ)²)
//!   over the t where both exist, so at lag k the first series at time t + k is paired with the
//!   second at time t, and a peak at a negative lag means the first series leads (as R's `ccf` and
//!   common quality software's help example give it); the limits ±2/√n.
//! - The default number of lags: n/4 for up to 240 values, √n + 45 above (at least 1), and for cross
//!   correlation √n + 10 each way, as common quality software takes them. At most n/2 lags (each way
//!   for cross correlation), where statsmodels stops too: past it fewer than half the values pair up
//!   and the limits no longer hold; and at most 1,000, which covers two yearly seasons of daily data
//!   and keeps 100,000 values at the most lags to a fraction of a second, since each lag sums over
//!   every value.
//! - The series may first be differenced at a lag d (xₜ − xₜ₋d), so a trend or a season does not hide
//!   the pattern; a series needs at least 3 values after that. Empty cells at the ends of a column
//!   are left out; a gap inside a series is refused, since the readings must be evenly spaced.
//! - Each series is centered on its first value plus the mean of the departures from it, and its
//!   deviations scaled by a power of two, so values a billion off keep the digits that differ and
//!   values near 1e±150 neither overflow nor underflow (values near the largest double are halved
//!   until their departures fit); the totals are correctly rounded, and each lag's sum of products
//!   and the running sums of Bartlett's and Ljung and Box's terms are compensated (each addition's
//!   rounding error kept by Knuth's two-sum), which agrees with a correctly rounded sum to the last
//!   bit or so at a twentieth of its cost.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::incomplete::gamma_inc;
use statlab_core::pymath::ldexp;
use statlab_core::scipy::t_quantile;
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most values a series may hold.
pub const MOST_VALUES: usize = 100_000;
/// The fewest values a series needs, after differences.
pub const FEWEST: usize = 3;
/// The most lags (each way, for cross correlation), whatever the length.
pub const MOST_LAGS: usize = 1000;

/// The most lags a series of n values may ask for: n/2, at most `MOST_LAGS`.
pub fn most_lags(n: usize) -> usize {
    (n / 2).min(MOST_LAGS)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelogramInput {
    pub values: Vec<Option<f64>>,
    /// The number of lags, or None for the default.
    #[serde(default)]
    pub lags: Option<f64>,
    /// Difference the series at this lag first (0 for none).
    #[serde(default)]
    pub difference: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossInput {
    pub x: Vec<Option<f64>>,
    pub y: Vec<Option<f64>>,
    #[serde(default)]
    pub lags: Option<f64>,
    #[serde(default)]
    pub difference: f64,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The default number of lags for the autocorrelation and partial autocorrelation functions.
pub fn default_lags(n: usize) -> usize {
    let lags = if n <= 240 { n / 4 } else { (n as f64).sqrt().floor() as usize + 45 };
    lags.max(1).min(most_lags(n))
}

/// The default number of lags each way for cross correlation.
pub fn default_cross_lags(n: usize) -> usize {
    ((n as f64).sqrt().floor() as usize + 10).min(most_lags(n))
}

/// A whole number of lags or a lag of differences from the input.
fn whole(value: f64, what: &str) -> Result<usize, EngineError> {
    if !(value.is_finite() && value >= 0.0 && value.fract() == 0.0 && value <= MOST_VALUES as f64) {
        return Err(EngineError::new(format!("The {what} must be a whole number.")));
    }
    Ok(value as usize)
}

/// The series without the empty cells at its ends, refused if it has a gap inside, then
/// differenced at the lag asked.
fn series(values: &[Option<f64>], difference: usize) -> Result<Vec<f64>, EngineError> {
    if values.len() > MOST_VALUES {
        return Err(EngineError::new(format!("A series may hold at most {MOST_VALUES} values.")));
    }
    let first = values.iter().position(Option::is_some);
    let last = values.iter().rposition(Option::is_some);
    let (Some(first), Some(last)) = (first, last) else { return Err(err("The series has no values.")) };
    let mut x = Vec::with_capacity(last + 1 - first);
    for (i, v) in values[first..=last].iter().enumerate() {
        match v {
            Some(v) if v.is_finite() => x.push(*v),
            _ => {
                return Err(EngineError::new(format!(
                    "The series has a missing value in row {}; the readings must be evenly spaced, so fill the gap or shorten the series.",
                    first + i + 1
                )));
            }
        }
    }
    if difference > 0 {
        if x.len() < difference + FEWEST {
            return Err(EngineError::new(format!("Differences at lag {difference} need at least {} values.", difference + FEWEST)));
        }
        x = (difference..x.len()).map(|t| x[t] - x[t - difference]).collect();
        if x.iter().any(|v| !v.is_finite()) {
            return Err(err("The differences are too large to work with."));
        }
    }
    if x.len() < FEWEST {
        return Err(EngineError::new(format!("A series needs at least {FEWEST} values.")));
    }
    Ok(x)
}

/// The mean, and the deviations from it scaled by a power of two (the scale cancels in every
/// correlation); None when every value is the same.
fn deviations(x: &[f64]) -> (f64, Option<Vec<f64>>) {
    // Values near the largest double can part by more than it: then work in eighths, which is
    // exact at that size and keeps every departure and deviation finite.
    let unit = if x.iter().all(|v| (v - x[0]).is_finite()) { 0 } else { 3 };
    let origin = ldexp(x[0], -unit);
    let departures: Vec<f64> = x.iter().map(|v| ldexp(*v, -unit) - origin).collect();
    let shift = fsum(departures.iter().copied()) / x.len() as f64;
    let d: Vec<f64> = departures.iter().map(|v| v - shift).collect();
    let mean = ldexp(origin + shift, unit);
    let largest = d.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    if largest == 0.0 || !largest.is_finite() {
        return (mean, None);
    }
    let exponent = largest.log2().floor() as i32;
    (mean, Some(d.iter().map(|v| ldexp(*v, -exponent)).collect()))
}

/// A running sum kept with its rounding error (Knuth's two-sum), so a long sum of products
/// keeps the digits a correctly rounded one does, at a small part of its cost.
#[derive(Default, Clone, Copy)]
struct Compensated {
    sum: f64,
    error: f64,
}

impl Compensated {
    fn add(&mut self, value: f64) {
        let sum = self.sum + value;
        let back = sum - self.sum;
        self.error += (self.sum - (sum - back)) + (value - back);
        self.sum = sum;
    }

    fn total(&self) -> f64 {
        self.sum + self.error
    }
}

/// Σₜ a[t]·b[t] over the shorter of the two, compensated.
fn dot(a: &[f64], b: &[f64]) -> f64 {
    let mut sum = Compensated::default();
    for (u, v) in a.iter().zip(b) {
        sum.add(u * v);
    }
    sum.total()
}

/// The number of lags asked, checked against the length.
fn lags_of(lags: Option<f64>, n: usize, default: usize) -> Result<usize, EngineError> {
    match lags {
        None => Ok(default),
        Some(lags) => {
            let lags = whole(lags, "number of lags")?;
            if lags < 1 || lags > most_lags(n) {
                return Err(EngineError::new(format!("With {n} values, ask for 1 to {} lags.", most_lags(n))));
            }
            Ok(lags)
        }
    }
}

/// The autocorrelations r₁ … r_K of a series' scaled deviations.
fn autocorrelations(d: &[f64], lags: usize) -> Vec<f64> {
    let total = fsum(d.iter().map(|v| v * v));
    (1..=lags).map(|k| dot(&d[..d.len() - k], &d[k..]) / total).collect()
}

/// The series, its mean, its deviations and the lags, shared by the autocorrelation functions.
fn prepare(input: &CorrelogramInput) -> Result<(usize, usize, usize, f64, Vec<f64>), EngineError> {
    let difference = whole(input.difference, "lag of the differences")?;
    let x = series(&input.values, difference)?;
    let n = x.len();
    let (mean, d) = deviations(&x);
    let Some(d) = d else {
        return Err(err(if difference > 0 {
            "Every difference is the same, so the series has no pattern to measure."
        } else {
            "Every value is the same, so the series has no pattern to measure."
        }));
    };
    let lags = lags_of(input.lags, n, default_lags(n))?;
    Ok((n, lags, difference, mean, d))
}

pub fn autocorrelation(input: &CorrelogramInput) -> Result<Value, EngineError> {
    let (n, lags, difference, mean, d) = prepare(input)?;
    let r = autocorrelations(&d, lags);
    let nf = n as f64;
    let critical = t_quantile(0.975, nf - 1.0);
    // Bartlett's and Ljung and Box's sums run from one lag to the next.
    let mut squares = Compensated::default();
    let mut terms = Compensated::default();
    let mut rows = Vec::with_capacity(lags);
    for (i, &rk) in r.iter().enumerate() {
        let k = i + 1;
        let se = ((1.0 + 2.0 * squares.total()) / nf).sqrt();
        squares.add(rk * rk);
        terms.add(rk * rk / (nf - k as f64));
        let q = nf * (nf + 2.0) * terms.total();
        rows.push(json!({
            "lag": k,
            "r": rk,
            "se": se,
            "t": rk / se,
            "limit": critical * se,
            "lbq": q,
            "df": k,
            "p": gamma_inc(k as f64 / 2.0, q / 2.0, true),
        }));
    }
    Ok(json!({ "n": n, "lags": lags, "difference": difference, "mean": mean, "tCritical": critical, "rows": rows }))
}

pub fn partial_autocorrelation(input: &CorrelogramInput) -> Result<Value, EngineError> {
    let (n, lags, difference, mean, d) = prepare(input)?;
    let r = autocorrelations(&d, lags);
    let nf = n as f64;
    let critical = t_quantile(0.975, nf - 1.0);
    let root = nf.sqrt();
    // Durbin-Levinson: φₖ,ⱼ from φₖ₋₁,ⱼ, one order at a time.
    let mut phi: Vec<f64> = Vec::with_capacity(lags);
    let mut rows = Vec::with_capacity(lags);
    for k in 1..=lags {
        let top = r[k - 1] - fsum((0..k - 1).map(|j| phi[j] * r[k - 2 - j]));
        let bottom = 1.0 - fsum((0..k - 1).map(|j| phi[j] * r[j]));
        let kk = top / bottom;
        let next: Vec<f64> = (0..k - 1).map(|j| phi[j] - kk * phi[k - 2 - j]).chain(std::iter::once(kk)).collect();
        phi = next;
        rows.push(json!({ "lag": k, "phi": kk, "t": kk * root }));
    }
    Ok(json!({
        "n": n,
        "lags": lags,
        "difference": difference,
        "mean": mean,
        "tCritical": critical,
        "se": 1.0 / root,
        "limit": critical / root,
        "rows": rows,
    }))
}

pub fn cross_correlation(input: &CrossInput) -> Result<Value, EngineError> {
    let difference = whole(input.difference, "lag of the differences")?;
    let x = series(&input.x, difference)?;
    let y = series(&input.y, difference)?;
    if x.len() != y.len() {
        return Err(EngineError::new(format!(
            "The two series must have the same number of values (the first has {}, the second {}).",
            x.len() + difference,
            y.len() + difference
        )));
    }
    let n = x.len();
    let (mean_x, dx) = deviations(&x);
    let (mean_y, dy) = deviations(&y);
    let (Some(dx), Some(dy)) = (dx, dy) else {
        return Err(err("Every value of a series is the same, so it cannot move with the other."));
    };
    let lags = lags_of(input.lags, n, default_cross_lags(n))?;
    let scale = fsum(dx.iter().map(|v| v * v)).sqrt() * fsum(dy.iter().map(|v| v * v)).sqrt();
    let rows: Vec<Value> = (-(lags as i64)..=lags as i64)
        .map(|k| {
            let sum = if k >= 0 {
                let k = k as usize;
                dot(&dx[k..], &dy[..n - k])
            } else {
                let k = (-k) as usize;
                dot(&dx[..n - k], &dy[k..])
            };
            json!({ "lag": k, "r": sum / scale })
        })
        .collect();
    Ok(json!({
        "n": n,
        "lags": lags,
        "difference": difference,
        "meanX": mean_x,
        "meanY": mean_y,
        "limit": 2.0 / (n as f64).sqrt(),
        "rows": rows,
    }))
}
