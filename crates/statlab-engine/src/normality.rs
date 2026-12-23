//! Stat › Basic Statistics › Normality test: one column against a normal distribution with its own
//! mean and standard deviation, by Anderson-Darling, Ryan-Joiner or Kolmogorov-Smirnov, with the
//! points of a normal probability plot. A translation of the Python in src/analyses/normality.ts
//! and the shared `ANDERSON_DARLING_CODE` of src/analyses/pythonParts.ts, line by line.

use serde::{Deserialize, Serialize};
use statlab_core::moments::mean_sd;
use statlab_core::pymath::{erfc, normal_inv_cdf};
use statlab_core::sum::{fsum, np_sum, sort_floats};

use crate::descriptive::present;

/// The test: "ad" Anderson-Darling, "rj" Ryan-Joiner, "ks" Kolmogorov-Smirnov.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NormalityTest {
    Ad,
    Rj,
    Ks,
}

/// The variables the Python script starts with: the column's values (None for a missing value,
/// nan in the script) and the test.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NormalityInput {
    pub values: Vec<Option<f64>>,
    pub test: NormalityTest,
}

/// The script's `result`; NaN (null in JSON) where a number is undefined.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NormalityOutput {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    /// A², R or D.
    pub statistic: f64,
    pub p: f64,
    /// "<" or ">" when the p-value is only a bound.
    pub bound: Option<&'static str>,
    pub sorted: Vec<f64>,
    pub percent: Vec<f64>,
}

/// A p-value, and "<" or ">" when it is only a bound.
pub type PValue = (f64, Option<&'static str>);

/// P(Z <= z) and P(Z > z) for a standard normal Z, each accurate far out in its own tail.
fn tails(z: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let root2 = std::f64::consts::SQRT_2;
    let lower = z.iter().map(|v| 0.5 * erfc(-v / root2)).collect();
    let upper = z.iter().map(|v| 0.5 * erfc(v / root2)).collect();
    (lower, upper)
}

fn standardized(x: &[f64], mean: f64, sd: f64) -> Vec<f64> {
    x.iter().map(|v| (v - mean) / sd).collect()
}

/// A² against a normal with the sample mean and standard deviation (x in order).
pub fn anderson_darling(x: &[f64], mean: f64, sd: f64) -> f64 {
    let n = x.len();
    let (lower, upper) = tails(&standardized(x, mean, sd));
    let terms: Vec<f64> = (0..n).map(|k| (2 * (k + 1) - 1) as f64 * (lower[k].ln() + upper[n - 1 - k].ln())).collect();
    -(n as f64) - np_sum(&terms) / n as f64
}

/// The p-value of A², from A*² = A²(1 + 0.75/n + 2.25/n²) (D'Agostino and Stephens, 1986, table 4.9);
/// a bound, below 0.005, from A*² = 10 on.
pub fn anderson_darling_p(a2: f64, n: usize) -> PValue {
    let n = n as f64;
    let a = a2 * (1.0 + 0.75 / n + 2.25 / (n * n));
    // The fitted curve for a ≥ 0.6 is far below 0.005 by a = 10 but turns up again past a ≈ 153.
    if a >= 10.0 {
        return (0.005, Some("<"));
    }
    let p = if a >= 0.6 {
        (1.2937 - 5.709 * a + 0.0186 * (a * a)).exp()
    } else if a > 0.34 {
        (0.9177 - 4.279 * a - 1.38 * (a * a)).exp()
    } else if a > 0.2 {
        1.0 - (-8.318 + 42.796 * a - 59.938 * (a * a)).exp()
    } else {
        1.0 - (-13.436 + 101.14 * a - 223.73 * (a * a)).exp()
    };
    // Below 0.005 the approximation is too rough to give more than a bound.
    if p < 0.005 { (0.005, Some("<")) } else { (if 1.0 < p { 1.0 } else { p }, None) }
}

/// R, the correlation between the data in order and their normal scores Φ⁻¹((i − 3/8)/(n + 1/4)),
/// where tied values share the average of their ranks i.
pub fn ryan_joiner(x: &[f64]) -> f64 {
    let n = x.len();
    let mut rank: Vec<f64> = (1..=n).map(|i| i as f64).collect();
    let mut start = 0;
    for end in 1..=n {
        if end == n || x[end] != x[start] {
            let shared = (start + 1 + end) as f64 / 2.0;
            rank[start..end].iter_mut().for_each(|r| *r = shared);
            start = end;
        }
    }
    let scores: Vec<f64> = rank.iter().map(|r| normal_inv_cdf((r - 0.375) / (n as f64 + 0.25))).collect();
    correlation(x, &scores)
}

/// Pearson's correlation of the centered values, every sum by `fsum`. R near 1 sits a few
/// hundredths from the critical values, so the interpolated p-value magnifies its rounding several
/// hundred times: NumPy's `corrcoef`, a BLAS dot product whose order depends on the processor, and a
/// plain loop both lost 10 to 40 units in the last place of R (p 2e-13 off at n = 280), where these
/// sums give R correctly rounded, the same on every machine. No spread gives NaN, as `corrcoef` did.
fn correlation(x: &[f64], y: &[f64]) -> f64 {
    let centred = |values: &[f64]| {
        let mean = fsum(values.iter().copied()) / values.len() as f64;
        values.iter().map(|v| v - mean).collect::<Vec<f64>>()
    };
    let (dx, dy) = (centred(x), centred(y));
    let spread = |d: &[f64]| fsum(d.iter().map(|v| v * v)).sqrt();
    let denominator = spread(&dx) * spread(&dy);
    if denominator == 0.0 {
        return f64::NAN;
    }
    (fsum(dx.iter().zip(&dy).map(|(a, b)| a * b)) / denominator).clamp(-1.0, 1.0)
}

/// The p-value of R, interpolated between its critical values for 10%, 5% and 1%.
pub fn ryan_joiner_p(r: f64, n: usize) -> PValue {
    let root = (n as f64).sqrt();
    let nf = n as f64;
    let (c10, c05, c01) = if n < 50 {
        // Ryan and Joiner (1976).
        let n2 = (n * n) as f64;
        (
            1.0071 - 0.1371 / root - 0.3682 / nf + 0.7780 / n2,
            1.0063 - 0.1288 / root - 0.6118 / nf + 1.3505 / n2,
            0.9963 - 0.0211 / root - 1.4106 / nf + 3.1791 / n2,
        )
    } else if n <= 500 {
        // For larger samples, where the first formulas drift (they pass 1 near n = 1000).
        let n15 = nf.powf(1.5);
        (
            0.999878 - 0.0009991 / root - 1.26149 / nf + 2.22173 / n15,
            0.999494 + 0.0177805 / root - 1.77265 / nf + 3.55823 / n15,
            0.999040 + 0.0362180 / root - 2.52631 / nf + 4.36612 / n15,
        )
    } else {
        // Past 500 values those formulas drift too: at 5000 the 5% test rejects 0.1% of normal
        // samples, and at 20,000 none. R² is Shapiro and Francia's W' (the same scores), with
        // ln(1 − W') normal (Royston, 1993), which holds each level within a few tenths of a percent
        // in simulations from 50 to 20,000 values; at 500 the two agree within 1e-5.
        let (u, v) = (nf.ln(), nf.ln().ln());
        let mu = -1.2725 + 1.0521 * (v - u);
        let sigma = 1.0308 - 0.26758 * (v + 2.0 / u);
        let critical = |z: f64| (-(mu + sigma * z).exp_m1()).sqrt();
        (critical(1.2815515655446004), critical(1.6448536269514722), critical(2.3263478740408408))
    };
    if r > c10 {
        return (0.10, Some(">"));
    }
    if r < c01 {
        return (0.01, Some("<"));
    }
    if r >= c05 {
        return (0.05 + 0.05 * (r - c05) / (c10 - c05), None);
    }
    (0.01 + 0.04 * (r - c01) / (c05 - c01), None)
}

/// D, the largest gap between the data's step function and the fitted normal (Lilliefors, 1967).
pub fn kolmogorov_smirnov(x: &[f64], mean: f64, sd: f64) -> f64 {
    let n = x.len();
    let (f, _) = tails(&standardized(x, mean, sd));
    let nf = n as f64;
    let above = np_max((0..n).map(|k| (k + 1) as f64 / nf - f[k]));
    let below = np_max((0..n).map(|k| f[k] - k as f64 / nf));
    // Python's max(a, b): a unless b > a.
    if below > above { below } else { above }
}

/// NumPy's maximum of an array, which is NaN as soon as any value is.
fn np_max(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(f64::NEG_INFINITY, |m, v| {
        if m.is_nan() || v.is_nan() {
            f64::NAN
        } else if v > m {
            v
        } else {
            m
        }
    })
}

/// Critical values of Stephens' modified D* = D (√n − 0.01 + 0.85/√n) for a normal with estimated
/// mean and standard deviation (D'Agostino and Stephens, 1986, table 4.7).
const KS_TABLE: [(f64, f64); 5] = [(0.15, 0.775), (0.10, 0.819), (0.05, 0.895), (0.025, 0.955), (0.01, 1.035)];

/// The p-value of D, interpolated in Stephens' table.
pub fn kolmogorov_smirnov_p(d: f64, n: usize) -> PValue {
    let root = (n as f64).sqrt();
    let star = d * (root - 0.01 + 0.85 / root);
    if star < KS_TABLE[0].1 {
        return (KS_TABLE[0].0, Some(">"));
    }
    if star > KS_TABLE[4].1 {
        return (KS_TABLE[4].0, Some("<"));
    }
    for pair in KS_TABLE.windows(2) {
        let ((p1, c1), (p2, c2)) = (pair[0], pair[1]);
        if c1 <= star && star <= c2 {
            return (p1 + (p2 - p1) * (star - c1) / (c2 - c1), None);
        }
    }
    // Only a D that is not a number gets here (the script would stop with an error).
    (f64::NAN, None)
}

pub fn normality_test(input: &NormalityInput) -> NormalityOutput {
    let mut data = present(&input.values);
    sort_floats(&mut data);
    let n = data.len();
    let (mean, sd) = mean_sd(&data);
    let (mut statistic, mut p, mut bound) = (f64::NAN, f64::NAN, None);
    if n >= 3 && sd > 0.0 {
        let found = match input.test {
            NormalityTest::Ad => {
                let a2 = anderson_darling(&data, mean, sd);
                (a2, anderson_darling_p(a2, n))
            }
            NormalityTest::Rj => {
                let r = ryan_joiner(&data);
                (r, ryan_joiner_p(r, n))
            }
            NormalityTest::Ks => {
                let d = kolmogorov_smirnov(&data, mean, sd);
                (d, kolmogorov_smirnov_p(d, n))
            }
        };
        (statistic, (p, bound)) = found;
    }
    // The probability plot: each value at its median rank (i − 0.3)/(n + 0.4), on a normal scale.
    let percent = (1..=n).map(|i| 100.0 * (i as f64 - 0.3) / (n as f64 + 0.4)).collect();
    NormalityOutput { n, missing: input.values.len() - n, mean, stdev: sd, statistic, p, bound, sorted: data, percent }
}
