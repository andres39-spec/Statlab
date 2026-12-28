//! Stat › Quality Tools › Johnson transformation (P11): one of Johnson's three curves that makes
//! data follow a normal distribution, chosen by the quantile ratio (Slifker and Shapiro, "The
//! Johnson system: selection and parameter estimation", Technometrics 22, 1980, 239–246) over the
//! values of z that Chou, Polansky and Mason try ("Transforming non-normal data to normality in
//! statistical process control", Journal of Quality Technology 30, 1998, 133–141).
//!
//! For a z, the values at −3z, −z, z and 3z of a normal's scale, x₋₃, x₋₁, x₁ and x₃, are those of
//! rank nΦ(ζ) + ½, interpolated (Slifker and Shapiro's own rule), and
//! m = x₃ − x₁, n = x₋₁ − x₋₃, p = x₁ − x₋₁. The ratio mn/p² picks the curve:
//!
//! - below 1, SB, bounded both ways: y = γ + η ln((x − ε)/(λ + ε − x)), ε < x < ε + λ;
//! - above 1, SU, unbounded: y = γ + η asinh((x − ε)/λ);
//! - 1 itself (to 1e-9), SL, the lognormal bounded below: y = γ + η ln(x − ε), x > ε;
//!
//! with the four quantiles solved for γ, η, λ and ε. z runs from 0.25 to 1.25 by 0.01; a z whose
//! outer quantiles lie beyond the data (nΦ(−3z) < ½), or whose curve does not cover every value,
//! is passed over. The curve kept has the smallest Anderson-Darling statistic, so the largest
//! p-value, for its transformed values against a normal with their own mean and standard deviation
//! (the first z of equals), and it counts only when that p-value is above the criterion (0.10
//! unless given). Data already normal at the criterion need no transformation, and data no curve
//! serves get none.
//!
//! The work is done on (x − x₍₁₎)/2^k, x₍₁₎ the smallest value and 2^k the power of two nearest the
//! range, so values a billion off keep the digits that differ and values near 1e±150 neither
//! overflow nor underflow.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::scipy::ndtr;
use statlab_core::sum::sort_floats;

use crate::EngineError;
use crate::capability_more::{mean, sd};
use crate::normality::{PValue, anderson_darling, anderson_darling_p};

/// The most values the transformation takes.
pub const MOST_VALUES: usize = 100_000;
/// The most points a probability plot draws.
const MOST_POINTS: usize = 150;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JohnsonInput {
    /// The column, a row each, or the rows of several columns one after another; null for missing.
    pub values: Vec<Option<f64>>,
    /// A transformation counts only when its p-value is above this.
    #[serde(default = "tenth")]
    pub criterion: f64,
}

fn tenth() -> f64 {
    0.10
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// Johnson's curves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    Bounded,
    Lognormal,
    Unbounded,
}

impl Curve {
    pub fn id(self) -> &'static str {
        match self {
            Curve::Bounded => "SB",
            Curve::Lognormal => "SL",
            Curve::Unbounded => "SU",
        }
    }
}

/// The four quantiles at a z: the ranks they were taken at, and the values, each less the smallest
/// value and in the units of `Sample`.
#[derive(Clone, Copy, Debug)]
pub struct Quantiles {
    pub values: [f64; 4],
    pub ratio: f64,
}

/// A fitted curve. `epsilon` and `lambda` are in the units of the sample it came from.
#[derive(Clone, Copy, Debug)]
pub struct Johnson {
    pub curve: Curve,
    pub gamma: f64,
    pub eta: f64,
    epsilon: f64,
    lambda: f64,
    origin: f64,
    unit: f64,
}

impl Johnson {
    /// The transformed value, or none for a value outside the curve's range: `Err(true)` above it
    /// and `Err(false)` below.
    pub fn transform(&self, x: f64) -> Result<f64, bool> {
        self.of((x - self.origin) / self.unit)
    }

    fn of(&self, d: f64) -> Result<f64, bool> {
        let past = d - self.epsilon;
        match self.curve {
            Curve::Unbounded => Ok(self.gamma + self.eta * (past / self.lambda).asinh()),
            _ if past.is_nan() || past <= 0.0 => Err(false),
            Curve::Lognormal => Ok(self.gamma + self.eta * past.ln()),
            Curve::Bounded => {
                let left = self.lambda - past;
                if left > 0.0 { Ok(self.gamma + self.eta * (past / left).ln()) } else { Err(true) }
            }
        }
    }

    /// The value whose transform is y, less the smallest value of the sample.
    pub fn inverse_offset(&self, y: f64) -> f64 {
        let u = (y - self.gamma) / self.eta;
        let past = match self.curve {
            Curve::Unbounded => self.lambda * u.sinh(),
            Curve::Lognormal => u.exp(),
            Curve::Bounded => self.lambda / (1.0 + (-u).exp()),
        };
        (self.epsilon + past) * self.unit
    }

    pub fn inverse(&self, y: f64) -> f64 {
        self.origin + self.inverse_offset(y)
    }

    /// The transform's slope at x, which must be in the curve's range.
    pub fn slope(&self, x: f64) -> f64 {
        let past = (x - self.origin) / self.unit - self.epsilon;
        let slope = match self.curve {
            Curve::Unbounded => 1.0 / past.hypot(self.lambda),
            Curve::Lognormal => 1.0 / past,
            Curve::Bounded => self.lambda / (past * (self.lambda - past)),
        };
        self.eta * slope / self.unit
    }

    /// γ in the data's own units (SL's takes in the unit's logarithm).
    pub fn gamma_in_units(&self) -> f64 {
        if self.curve == Curve::Lognormal { self.gamma - self.eta * self.unit.ln() } else { self.gamma }
    }

    /// ε, the lower end of SB and SL and the center of SU.
    pub fn location(&self) -> f64 {
        self.origin + self.epsilon * self.unit
    }

    /// λ, SB's width and SU's scale.
    pub fn scale(&self) -> Option<f64> {
        (self.curve != Curve::Lognormal).then_some(self.lambda * self.unit)
    }

    /// The range the curve covers.
    pub fn range(&self) -> (Option<f64>, Option<f64>) {
        match self.curve {
            Curve::Unbounded => (None, None),
            Curve::Lognormal => (Some(self.location()), None),
            Curve::Bounded => (Some(self.location()), Some(self.origin + (self.epsilon + self.lambda) * self.unit)),
        }
    }
}

/// Sorted values less their smallest, in units of a power of two near their range.
pub struct Sample {
    d: Vec<f64>,
    origin: f64,
    unit: f64,
}

/// What a z gave.
#[derive(Clone, Copy, Debug)]
pub struct Tried {
    pub z: f64,
    pub quantiles: Option<Quantiles>,
    pub fitted: Option<(Johnson, f64)>,
}

/// The search over z: each z tried, and the place of the best among them.
pub struct Search {
    pub tried: Vec<Tried>,
    pub best: Option<usize>,
}

impl Sample {
    /// From values in order that are not all the same.
    pub fn new(sorted: &[f64]) -> Sample {
        let origin = sorted[0];
        let range = sorted[sorted.len() - 1] - origin;
        let unit = 2f64.powi(range.log2().round().clamp(-1022.0, 1022.0) as i32);
        Sample { d: sorted.iter().map(|x| (x - origin) / unit).collect(), origin, unit }
    }

    /// The value at rank nΦ(−u) + ½ from the bottom, or from the top; none beyond the data.
    fn quantile(&self, u: f64, top: bool) -> Option<f64> {
        let n = self.d.len();
        let rank = n as f64 * ndtr(-u) + 0.5;
        let i = rank.floor() as usize;
        if i < 1 || i >= n {
            return None;
        }
        let at = |k: usize| if top { self.d[n - k] } else { self.d[k - 1] };
        Some(at(i) + (rank - i as f64) * (at(i + 1) - at(i)))
    }

    pub fn quantiles(&self, z: f64) -> Option<Quantiles> {
        let values = [self.quantile(3.0 * z, false)?, self.quantile(z, false)?, self.quantile(z, true)?, self.quantile(3.0 * z, true)?];
        let (m, n, p) = (values[3] - values[2], values[1] - values[0], values[2] - values[1]);
        Some(Quantiles { values, ratio: m * n / (p * p) })
    }

    /// The curve through the four quantiles at z.
    fn curve(&self, z: f64, q: &Quantiles) -> Option<Johnson> {
        let [far_low, low, high, far_high] = q.values;
        let (m, n, p) = (far_high - high, low - far_low, high - low);
        if m <= 0.0 || n <= 0.0 || p <= 0.0 {
            return None;
        }
        let middle = 0.5 * (low + high);
        let (curve, gamma, eta, epsilon, lambda) = if (q.ratio - 1.0).abs() <= 1e-9 {
            let r = m / p;
            if r <= 1.0 + 1e-9 {
                return None; // symmetric, or skewed the way SL cannot be
            }
            let eta = 2.0 * z / r.ln();
            (Curve::Lognormal, eta * ((r - 1.0) / (p * r.sqrt())).ln(), eta, middle - 0.5 * p * (r + 1.0) / (r - 1.0), 0.0)
        } else if q.ratio < 1.0 {
            let (a, b) = (p / m, p / n);
            let d = (p * p - m * n) / (m * n);
            // (1 + a)(1 + b) − 4
            let u = d + (a + b - 2.0);
            if u <= 0.0 {
                return None;
            }
            let eta = z / (0.5 * u.sqrt()).asinh();
            let gamma = eta * ((b - a) * u.sqrt() / (2.0 * d)).asinh();
            let lambda = p * (u * (u + 4.0)).sqrt() / d;
            (Curve::Bounded, gamma, eta, middle - 0.5 * lambda + p * (b - a) / (2.0 * d), lambda)
        } else {
            let (a, b) = (m / p, n / p);
            let w = a + b - 2.0;
            let d = (m * n - p * p) / (p * p);
            if w <= 0.0 {
                return None;
            }
            let eta = z / (0.5 * w.sqrt()).asinh();
            let gamma = eta * ((b - a) / (2.0 * d.sqrt())).asinh();
            let lambda = 2.0 * p * d.sqrt() / (w * (w + 4.0).sqrt());
            (Curve::Unbounded, gamma, eta, middle + p * (b - a) / (2.0 * w), lambda)
        };
        let usable =
            [gamma, eta, epsilon, lambda].iter().all(|v| v.is_finite()) && eta > 0.0 && (curve == Curve::Lognormal || lambda > 0.0);
        usable.then_some(Johnson { curve, gamma, eta, epsilon, lambda, origin: self.origin, unit: self.unit })
    }

    /// Every transformed value, or none when the curve does not cover them all.
    pub fn transformed(&self, johnson: &Johnson) -> Option<Vec<f64>> {
        self.d.iter().map(|d| johnson.of(*d).ok().filter(|y| y.is_finite())).collect()
    }

    /// Every z from 0.25 to 1.25 by 0.01, and the one whose transformed values have the smallest A².
    pub fn search(&self) -> Search {
        let mut tried = Vec::with_capacity(101);
        let mut best: Option<(usize, f64)> = None;
        for i in 0..=100 {
            let z = f64::from(25 + i) / 100.0;
            let quantiles = self.quantiles(z);
            let fitted = quantiles.as_ref().and_then(|q| self.curve(z, q)).and_then(|johnson| {
                let y = self.transformed(&johnson)?;
                let s = sd(&y);
                let a2 = if s > 0.0 { anderson_darling(&y, mean(&y), s) } else { f64::NAN };
                a2.is_finite().then_some((johnson, a2))
            });
            if let Some((_, a2)) = fitted
                && best.is_none_or(|(_, least)| a2 < least)
            {
                best = Some((tried.len(), a2));
            }
            tried.push(Tried { z, quantiles, fitted });
        }
        Search { tried, best: best.map(|(i, _)| i) }
    }
}

/// The places of the values a probability plot draws: all of them, or the 25 at each end and 100
/// spread evenly in normal scores between.
pub(crate) fn drawn(n: usize) -> Vec<usize> {
    if n <= MOST_POINTS {
        return (0..n).collect();
    }
    let score = |i: usize| normal_inv_cdf((i as f64 + 0.7) / (n as f64 + 0.4));
    let (from, to) = (score(25), score(n - 26));
    let mut kept: Vec<usize> = (0..25).collect();
    for k in 0..100 {
        let place = ndtr(from + (to - from) * k as f64 / 99.0) * (n as f64 + 0.4) - 0.7;
        kept.push((place.round() as usize).clamp(25, n - 26));
    }
    kept.extend(n - 25..n);
    kept.dedup();
    kept
}

/// The percent each value a plot draws stands for.
pub(crate) fn shares(n: usize) -> Vec<f64> {
    drawn(n).into_iter().map(|i| 100.0 * (i as f64 + 0.7) / (n as f64 + 0.4)).collect()
}

/// The normal probability plot of sorted values: the values drawn and their normal scores at
/// (i − 0.3)/(n + 0.4).
pub(crate) fn normal_plot(sorted: &[f64]) -> Value {
    let n = sorted.len();
    let places = drawn(n);
    let xs: Vec<f64> = places.iter().map(|i| sorted[*i]).collect();
    let scores: Vec<f64> = places.iter().map(|i| normal_inv_cdf((*i as f64 + 0.7) / (n as f64 + 0.4))).collect();
    json!({ "xs": xs, "scores": scores })
}

pub(crate) fn p_value((p, bound): PValue) -> Value {
    json!({ "value": p, "bound": bound })
}

/// The values that are there, checked, in order.
pub(crate) fn sorted_values(values: &[Option<f64>], least: usize, most: usize, few: EngineError) -> Result<Vec<f64>, EngineError> {
    let mut x: Vec<f64> = values.iter().flatten().copied().collect();
    if x.len() > most {
        return Err(EngineError::new(format!("The analysis takes at most {most} values.")));
    }
    if x.iter().any(|v| !v.is_finite() || v.abs() > 1e200) {
        return Err(err("A value is too large to analyze."));
    }
    if x.len() < least {
        return Err(few);
    }
    sort_floats(&mut x);
    if x[0] == x[x.len() - 1] {
        return Err(err("The values do not vary, so there is no distribution to fit."));
    }
    // Squares of the range must stay within the doubles.
    if (x[x.len() - 1] - x[0]).abs() < 1e-150 {
        return Err(err("The values are too close together to analyze; record them in smaller units."));
    }
    Ok(x)
}

pub fn johnson(input: &JohnsonInput) -> Result<Value, EngineError> {
    if !(input.criterion > 0.0 && input.criterion < 1.0) {
        return Err(err("The p-value a transformation must pass is between 0 and 1."));
    }
    let x = sorted_values(&input.values, 5, MOST_VALUES, err("The Johnson transformation needs at least five values."))?;
    // A² about the smallest value, so values a billion off keep the digits that differ.
    let past: Vec<f64> = x.iter().map(|v| v - x[0]).collect();
    let (m, s) = (mean(&x), sd(&past));
    let before = anderson_darling(&past, mean(&past), s);
    let before_p = anderson_darling_p(before, x.len());
    let sample = Sample::new(&x);
    let search = sample.search();
    let points: Vec<Value> = search
        .tried
        .iter()
        .map(|t| {
            let p = t.fitted.map(|(_, a2)| anderson_darling_p(a2, x.len()));
            json!({
                "z": t.z,
                "curve": t.fitted.map(|(j, _)| j.curve.id()),
                "ad": t.fitted.map(|(_, a2)| a2),
                "p": p.map(p_value),
            })
        })
        .collect();
    let mut out = json!({
        "n": x.len(),
        "missing": input.values.len() - x.len(),
        "criterion": input.criterion,
        "shares": shares(x.len()),
        "before": { "mean": m, "sd": s, "ad": before, "p": p_value(before_p), "plot": normal_plot(&x) },
        "points": points,
        "status": "none",
        "best": Value::Null,
    });
    if let Some(i) = search.best
        && let Some((j, a2)) = search.tried[i].fitted
        && let Some(q) = search.tried[i].quantiles
        && let Some(y) = sample.transformed(&j)
    {
        let p = anderson_darling_p(a2, x.len());
        let kept = p.0 > input.criterion;
        out["status"] = json!(if before_p.0 > input.criterion {
            "not-needed"
        } else if kept {
            "found"
        } else {
            "none"
        });
        let (low, high) = j.range();
        out["best"] = json!({
            "z": search.tried[i].z,
            "curve": j.curve.id(),
            "ratio": q.ratio,
            "quantiles": q.values.map(|v| sample.origin + v * sample.unit),
            "gamma": j.gamma_in_units(),
            "eta": j.eta,
            "epsilon": j.location(),
            "lambda": j.scale(),
            "low": low,
            "high": high,
            "mean": mean(&y),
            "sd": sd(&y),
            "ad": a2,
            "p": p_value(p),
            "plot": normal_plot(&y),
        });
        if out["status"] == json!("found") {
            out["values"] = json!(input.values.iter().map(|v| v.and_then(|v| j.transform(v).ok())).collect::<Vec<_>>());
        }
    } else if before_p.0 > input.criterion {
        out["status"] = json!("not-needed");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four quantiles of a known curve give it back.
    #[test]
    fn a_curve_comes_back_from_its_quantiles() {
        let sample = Sample { d: vec![0.0, 1.0], origin: 0.0, unit: 1.0 };
        for z in [0.3, 0.524, 1.1] {
            for (curve, gamma, eta, epsilon, lambda) in
                [(Curve::Bounded, -1.2, 0.8, 0.6, 1.5), (Curve::Unbounded, 0.7, 1.9, -3.0, 2.5), (Curve::Lognormal, -2.0, 1.3, 0.25, 0.0)]
            {
                let known = Johnson { curve, gamma, eta, epsilon, lambda, origin: 0.0, unit: 1.0 };
                let values = [-3.0 * z, -z, z, 3.0 * z].map(|y| known.inverse_offset(y));
                let (m, n, p) = (values[3] - values[2], values[1] - values[0], values[2] - values[1]);
                let got = sample.curve(z, &Quantiles { values, ratio: m * n / (p * p) }).unwrap();
                assert_eq!(got.curve, curve);
                for (a, b) in [(got.gamma, gamma), (got.eta, eta), (got.epsilon, epsilon), (got.lambda, lambda)] {
                    assert!((a - b).abs() <= 1e-10 * b.abs().max(1.0), "{curve:?} at {z}: {a} for {b}");
                }
            }
        }
    }
}
