//! Graph › Probability plot: each column's values against the percentiles of a fitted normal,
//! lognormal, exponential or Weibull distribution, with confidence intervals for the fitted
//! percentiles and the Anderson-Darling statistic. A translation of the Python in
//! src/analyses/probabilityPlot.ts, line by line: the Weibull shape by SciPy's brentq, SciPy's
//! `norm.cdf` and `sf` (`ndtr`) and `norm.ppf` (Python's `NormalDist().inv_cdf`, within a few ulps).

use serde::{Deserialize, Serialize};
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::roots::brentq;
use statlab_core::scipy::ndtr;
use statlab_core::sum::{np_mean, np_sum, sort_floats};

use crate::EngineError;
use crate::descriptive::present;
use crate::normality::anderson_darling_p;
use crate::parts::{PyDict, dict_literal};

/// One column of `columns = {...}`: its name and values (None for a missing value, nan in the script).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlotColumn {
    pub name: String,
    pub values: Vec<Option<f64>>,
}

/// The variables the Python script starts with.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbabilityPlotInput {
    pub columns: Vec<PlotColumn>,
    /// "normal", "lognormal", "exponential" or "weibull".
    pub distribution: String,
    /// The confidence level of the intervals, from 0 to 1.
    pub level: f64,
}

/// The fitted line and its interval at the percents of `LINE`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    pub percent: Vec<f64>,
    pub fit: Vec<f64>,
    pub lower: Vec<f64>,
    pub upper: Vec<f64>,
}

/// One column's plot; NaN (null in JSON) where a number is undefined.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlotOutput {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    pub sorted: Vec<f64>,
    pub percent: Vec<f64>,
    /// "nonpositive" or "few" when there is no fit.
    pub problem: Option<&'static str>,
    pub params: Vec<f64>,
    pub ad: Option<f64>,
    pub p: Option<f64>,
    pub bound: Option<&'static str>,
    pub line: Option<Line>,
    /// [percent, fitted percentile, lower limit, upper limit] at each percent of `TABLE`.
    pub percentiles: Vec<[f64; 4]>,
}

/// Euler's γ, and the asymptotic n·Cov/b² of the maximum likelihood estimates (u, b) of the
/// smallest extreme value distribution, as the script works them out.
const GAMMA: f64 = 0.577_215_664_901_532_9;
const TABLE: [f64; 7] = [1.0, 5.0, 10.0, 50.0, 90.0, 95.0, 99.0];

#[derive(Clone, Copy, PartialEq)]
enum Distribution {
    Normal,
    Lognormal,
    Exponential,
    Weibull,
}

/// The parameters, the tails of the sorted data, and what gives the fitted percentiles.
struct Fit {
    params: Vec<f64>,
    lower: Vec<f64>,
    upper: Vec<f64>,
    kind: Percentiles,
}

enum Percentiles {
    /// Normal or lognormal: m, s, n and whether to take exp.
    Normal {
        m: f64,
        s: f64,
        n: f64,
        back: bool,
    },
    Weibull {
        u: f64,
        b: f64,
        n: f64,
    },
    Exponential {
        scale: f64,
        n: f64,
    },
}

impl Percentiles {
    /// The fitted percentiles at percents `p`, with their confidence limits.
    fn at(&self, p: &[f64], z_level: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
        let (mut fitted, mut low, mut high) = (Vec::with_capacity(p.len()), Vec::with_capacity(p.len()), Vec::with_capacity(p.len()));
        let pi2 = std::f64::consts::PI * std::f64::consts::PI;
        let one = 1.0 - GAMMA;
        let v_uu = 1.0 + 6.0 * (one * one) / pi2;
        let v_ub = -6.0 * one / pi2;
        let v_bb = 6.0 / pi2;
        for &q in p {
            match *self {
                Percentiles::Normal { m, s, n, back } => {
                    let zp = normal_inv_cdf(q / 100.0);
                    let yp = m + s * zp;
                    let se = s * (1.0 / n + zp * zp / (2.0 * n)).sqrt();
                    let (a, b, c) = (yp, yp - z_level * se, yp + z_level * se);
                    if back {
                        fitted.push(a.exp());
                        low.push(b.exp());
                        high.push(c.exp());
                    } else {
                        fitted.push(a);
                        low.push(b);
                        high.push(c);
                    }
                }
                Percentiles::Weibull { u, b, n } => {
                    let w = (-(-q / 100.0).ln_1p()).ln();
                    let yp = u + b * w;
                    let se = b * ((v_uu + 2.0 * v_ub * w + v_bb * (w * w)) / n).sqrt();
                    fitted.push(yp.exp());
                    low.push((yp - z_level * se).exp());
                    high.push((yp + z_level * se).exp());
                }
                Percentiles::Exponential { scale, n } => {
                    let xp = -scale * (-q / 100.0).ln_1p();
                    let spread = (z_level / n.sqrt()).exp();
                    fitted.push(xp);
                    low.push(xp / spread);
                    high.push(xp * spread);
                }
            }
        }
        (fitted, low, high)
    }
}

/// Maximum likelihood shape and scale: the shape k solves Σ xᵏ ln x / Σ xᵏ − 1/k − mean(ln x) = 0
/// (x divided by its largest value, for safety).
fn weibull_fit(x: &[f64]) -> Result<(f64, f64), EngineError> {
    let top = x[x.len() - 1];
    let y: Vec<f64> = x.iter().map(|v| v / top).collect();
    let ln: Vec<f64> = y.iter().map(|v| v.ln()).collect();
    let ln_mean = np_mean(&ln);
    let mut w = vec![0.0; y.len()];
    let mut wl = vec![0.0; y.len()];
    let mut score = |k: f64| {
        for i in 0..y.len() {
            w[i] = y[i].powf(k);
            wl[i] = w[i] * ln[i];
        }
        np_sum(&wl) / np_sum(&w) - 1.0 / k - ln_mean
    };
    let (mut lo, mut hi) = (0.01, 1.0);
    while score(hi) < 0.0 {
        (lo, hi) = (hi, hi * 2.0);
    }
    while score(lo) > 0.0 {
        lo /= 2.0;
    }
    let root = brentq(&mut score, lo, hi, 1e-14, 1e-15, 100)
        .map_err(|error| EngineError::new(format!("The Weibull fit found no shape ({error:?}).")))?;
    if !root.converged {
        return Err(EngineError::new("The Weibull fit did not converge."));
    }
    let k = root.root;
    let powers: Vec<f64> = y.iter().map(|v| v.powf(k)).collect();
    Ok((k, top * np_mean(&powers).powf(1.0 / k)))
}

/// `fit(x)` of the script, x sorted.
fn fit(x: &[f64], distribution: Distribution) -> Result<Fit, EngineError> {
    let n = x.len() as f64;
    match distribution {
        Distribution::Normal | Distribution::Lognormal => {
            let back = distribution == Distribution::Lognormal;
            let y: Vec<f64> = if back { x.iter().map(|v| v.ln()).collect() } else { x.to_vec() };
            let mut m = np_mean(&y);
            let centered: Vec<f64> = y.iter().map(|v| v - m).collect();
            m += np_mean(&centered);
            let squares: Vec<f64> = y.iter().map(|v| (v - m) * (v - m)).collect();
            let s = (np_sum(&squares) / (n - 1.0)).sqrt();
            let mut lower = Vec::with_capacity(y.len());
            let mut upper = Vec::with_capacity(y.len());
            for v in &y {
                let z = (v - m) / s;
                lower.push(ndtr(z));
                upper.push(ndtr(-z));
            }
            Ok(Fit { params: vec![m, s], lower, upper, kind: Percentiles::Normal { m, s, n, back } })
        }
        Distribution::Weibull => {
            let (k, scale) = weibull_fit(x)?;
            let (u, b) = (scale.ln(), 1.0 / k);
            let mut lower = Vec::with_capacity(x.len());
            let mut upper = Vec::with_capacity(x.len());
            for v in x {
                let h = (v / scale).powf(k);
                lower.push(-(-h).exp_m1());
                upper.push((-h).exp());
            }
            Ok(Fit { params: vec![k, scale], lower, upper, kind: Percentiles::Weibull { u, b, n } })
        }
        Distribution::Exponential => {
            let scale = np_mean(x);
            let mut lower = Vec::with_capacity(x.len());
            let mut upper = Vec::with_capacity(x.len());
            for v in x {
                let h = v / scale;
                lower.push(-(-h).exp_m1());
                upper.push((-h).exp());
            }
            Ok(Fit { params: vec![scale], lower, upper, kind: Percentiles::Exponential { scale, n } })
        }
    }
}

/// `np.linspace(start, stop, num)`: i·step + start, with the last point exactly `stop`.
fn linspace(start: f64, stop: f64, num: usize) -> Vec<f64> {
    let step = (stop - start) / (num - 1) as f64;
    let mut out: Vec<f64> = (0..num).map(|i| i as f64 * step + start).collect();
    out[num - 1] = stop;
    out
}

/// `plot(values)` of the script.
fn plot(values: &[Option<f64>], distribution: Distribution, z_level: f64, line: &[f64]) -> Result<PlotOutput, EngineError> {
    let mut data = present(values);
    data.retain(|v| !v.is_nan());
    sort_floats(&mut data);
    let n = data.len();
    let percent: Vec<f64> = (1..=n).map(|i| 100.0 * (i as f64 - 0.3) / (n as f64 + 0.4)).collect();
    let mut out = PlotOutput {
        n,
        missing: values.len() - n,
        sorted: data,
        percent,
        problem: None,
        params: Vec::new(),
        ad: None,
        p: None,
        bound: None,
        line: None,
        percentiles: Vec::new(),
    };
    let data = &out.sorted;
    if distribution != Distribution::Normal && n > 0 && data[0] <= 0.0 {
        out.problem = Some("nonpositive");
        return Ok(out);
    }
    if n < 2 || data[0] == data[n - 1] {
        out.problem = Some("few");
        return Ok(out);
    }
    let Fit { params, lower, upper, kind } = fit(data, distribution)?;
    let terms: Vec<f64> = (0..n).map(|k| (2 * (k + 1) - 1) as f64 * (lower[k].ln() + upper[n - 1 - k].ln())).collect();
    let ad = -(n as f64) - np_sum(&terms) / n as f64;
    if matches!(distribution, Distribution::Normal | Distribution::Lognormal) && n >= 3 {
        let (p, bound) = anderson_darling_p(ad, n);
        (out.p, out.bound) = (Some(p), bound);
    }
    let (fitted, low, high) = kind.at(line, z_level);
    let (t_fit, t_low, t_high) = kind.at(&TABLE, z_level);
    out.params = params;
    out.ad = Some(ad);
    out.line = Some(Line { percent: line.to_vec(), fit: fitted, lower: low, upper: high });
    out.percentiles = (0..TABLE.len()).map(|i| [TABLE[i], t_fit[i], t_low[i], t_high[i]]).collect();
    Ok(out)
}

/// The script's `result`: each column's plot, by name.
pub fn probability_plot(input: &ProbabilityPlotInput) -> Result<PyDict<PlotOutput>, EngineError> {
    let distribution = match input.distribution.as_str() {
        "normal" => Distribution::Normal,
        "lognormal" => Distribution::Lognormal,
        "exponential" => Distribution::Exponential,
        "weibull" => Distribution::Weibull,
        other => return Err(EngineError::new(format!("There is no {other} probability plot."))),
    };
    let z_level = normal_inv_cdf(0.5 + input.level / 2.0);
    // Every 0.05 of the standard normal score from −4.5 to 4.5, as percents.
    let line: Vec<f64> = linspace(-4.5, 4.5, 181).iter().map(|&z| 100.0 * ndtr(z)).collect();
    let mut result = PyDict::new();
    for column in dict_literal(&input.columns, |column| &column.name) {
        result.insert(&column.name, plot(&column.values, distribution, z_level, &line)?);
    }
    Ok(result)
}
