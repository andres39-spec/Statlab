//! Winters' method (P9): a series smoothed into a level, a trend and a seasonal component, each
//! updated period by period with its own weight, its one-step fits and errors, and forecasts with
//! prediction limits from an origin (Winters, "Forecasting sales by exponentially weighted moving
//! averages", Management Science 6, 1960; the NIST/SEMATECH e-Handbook, section 6.4.3.5).
//!
//! For a seasonal length p and t = 1, …, n, with weights α (level), γ (trend) and δ (seasonal):
//!
//! - multiplicative: fit_t = (L_{t−1} + T_{t−1})·S_{t−p}, L_t = α·y_t/S_{t−p} + (1 − α)(L_{t−1} +
//!   T_{t−1}), T_t = γ(L_t − L_{t−1}) + (1 − γ)T_{t−1}, S_t = δ·y_t/L_t + (1 − δ)S_{t−p};
//! - additive: fit_t = L_{t−1} + T_{t−1} + S_{t−p}, L_t = α(y_t − S_{t−p}) + (1 − α)(L_{t−1} +
//!   T_{t−1}), the same T_t, S_t = δ(y_t − L_t) + (1 − δ)S_{t−p}.
//!
//! The starting values are those common quality software's help describes: L_0 and T_0 the
//! intercept and slope of the least-squares line of the first p values on 1, …, p (its help shifts
//! the values for the multiplicative model and takes the shift off the intercept again, which leaves
//! the line as it is), and S_{1−p}, …, S_0 the means, season by season, of every value detrended by
//! the least-squares line of the whole series on 1, …, n: y_t/line_t (multiplicative) or y_t −
//! line_t (additive), the coefficients of a regression on one indicator a season without a
//! constant. The accuracy measures take every one-step error: MAPE = 100·mean |e_t/y_t| over the
//! values that are not 0, MAD = mean |e_t|, MSD = mean e_t². The smoothed value is L_t·S_t (L_t +
//! S_t). From an origin o, the forecast m periods ahead is (L_o + m·T_o)·S (L_o + m·T_o + S), S the
//! latest seasonal component of that season, within ± z·d_m·ΔW, after Brown (Smoothing,
//! Forecasting and Prediction of Discrete Time Series, 1963) as that help gives it: θ the largest
//! weight, ν = 1 − θ, d_m = 1.25·√((1 + θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν)m + 2θ²m²)) / (1 +
//! θ/(1 + ν)³·(1 + 4ν + 5ν² + 2θ(1 + 3ν) + 2θ²))) and ΔW the mean over t = 1, …, o of |e_t|
//! (additive) or |y_t/S_{t−p} − (L_{t−1} + T_{t−1})| (multiplicative, in deseasonalized units).
//!
//! The work is done on (y − c)/2^k: c the first value for the additive model (which the model
//! carries through exactly) and 0 for the multiplicative one, and 2^k the power of two nearest the
//! largest departure, so values a billion off keep the digits that differ and values near 1e±150
//! neither overflow nor underflow; every result is scaled back at the end.
//!
//! Optimal weights, if asked, minimize the sum of squared one-step errors over [0, 1]³: a grid of
//! step 0.1, then Nelder and Mead's simplex, each trial point held inside the cube, from the three
//! best points of the grid. The Show-code Python repeats this search step for step.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most values the method takes.
pub const MOST_VALUES: usize = 100_000;
/// The most forecasts.
pub const MOST_FORECASTS: usize = 10_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WintersInput {
    pub values: Vec<Option<f64>>,
    pub length: usize,
    /// "multiplicative" or "additive".
    #[serde(default = "multiplicative")]
    pub model: String,
    #[serde(default = "fifth")]
    pub level: f64,
    #[serde(default = "fifth")]
    pub trend: f64,
    #[serde(default = "fifth")]
    pub seasonal: f64,
    /// Search for the weights with the least squared one-step errors instead.
    #[serde(default)]
    pub optimize: bool,
    #[serde(default)]
    pub forecasts: usize,
    /// The last row the forecasts use, from 1; the last row of the series if none.
    #[serde(default)]
    pub origin: Option<usize>,
    #[serde(default = "ninety_five")]
    pub confidence: f64,
}

fn multiplicative() -> String {
    "multiplicative".to_owned()
}

fn fifth() -> f64 {
    0.2
}

fn ninety_five() -> f64 {
    0.95
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The exponent e of x = f·2^e with f in [0.5, 1), as Python's `math.frexp` gives it.
fn exponent(x: f64) -> i32 {
    if x == 0.0 || !x.is_finite() {
        return 0;
    }
    let bits = x.abs().to_bits();
    let biased = ((bits >> 52) & 0x7ff) as i32;
    if biased == 0 {
        // A subnormal: scale it into the normal range first.
        return exponent(x * 2f64.powi(54)) - 54;
    }
    biased - 1022
}

/// The least-squares line of ys on 1, …, len: (intercept, slope).
fn line(ys: &[f64]) -> (f64, f64) {
    let n = ys.len() as f64;
    let xbar = (n + 1.0) / 2.0;
    let ybar = fsum(ys.iter().copied()) / n;
    let sxy = fsum(ys.iter().enumerate().map(|(i, y)| ((i + 1) as f64 - xbar) * (y - ybar)));
    let sxx = fsum((0..ys.len()).map(|i| ((i + 1) as f64 - xbar) * ((i + 1) as f64 - xbar)));
    let slope = sxy / sxx;
    (ybar - slope * xbar, slope)
}

/// The smoothing through the series, in the working units.
struct Smoothing {
    level: Vec<f64>,
    trend: Vec<f64>,
    /// S_{1−p}, …, S_0, then S_1, …, S_n.
    seasonal: Vec<f64>,
    fits: Vec<f64>,
    /// Each period's error in deseasonalized units (the additive model's own error).
    deseasonalized: Vec<f64>,
}

fn smooth(us: &[f64], multiplicative: bool, weights: [f64; 3], initial: (f64, f64, &[f64])) -> Smoothing {
    let [a, g, d] = weights;
    let (mut l, mut t) = (initial.0, initial.1);
    let mut seasonal = initial.2.to_vec();
    let n = us.len();
    let (mut level, mut trend, mut fits, mut deseasonalized) =
        (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    for (i, &y) in us.iter().enumerate() {
        let s = seasonal[i];
        let (fit, off, new_l, new_s);
        if multiplicative {
            fit = (l + t) * s;
            off = (y / s - (l + t)).abs();
            new_l = a * y / s + (1.0 - a) * (l + t);
            new_s = d * y / new_l + (1.0 - d) * s;
        } else {
            fit = l + t + s;
            off = (y - fit).abs();
            new_l = a * (y - s) + (1.0 - a) * (l + t);
            new_s = d * (y - new_l) + (1.0 - d) * s;
        }
        let new_t = g * (new_l - l) + (1.0 - g) * t;
        l = new_l;
        t = new_t;
        seasonal.push(new_s);
        level.push(l);
        trend.push(t);
        fits.push(fit);
        deseasonalized.push(off);
    }
    Smoothing { level, trend, seasonal, fits, deseasonalized }
}

/// The sum of squared one-step errors, in the working units; infinite where the smoothing runs
/// off the doubles.
fn sse(us: &[f64], multiplicative: bool, weights: [f64; 3], initial: (f64, f64, &[f64])) -> f64 {
    let [a, g, d] = weights;
    let (mut l, mut t) = (initial.0, initial.1);
    let mut seasonal = initial.2.to_vec();
    let mut total = 0.0;
    for (i, &y) in us.iter().enumerate() {
        let s = seasonal[i];
        let (fit, new_l, new_s);
        if multiplicative {
            fit = (l + t) * s;
            new_l = a * y / s + (1.0 - a) * (l + t);
            new_s = d * y / new_l + (1.0 - d) * s;
        } else {
            fit = l + t + s;
            new_l = a * (y - s) + (1.0 - a) * (l + t);
            new_s = d * (y - new_l) + (1.0 - d) * s;
        }
        t = g * (new_l - l) + (1.0 - g) * t;
        l = new_l;
        seasonal.push(new_s);
        let e = y - fit;
        total += e * e;
    }
    if total.is_finite() { total } else { f64::INFINITY }
}

fn clamp(x: f64) -> f64 {
    x.max(0.0).min(1.0)
}

/// Nelder and Mead's simplex from x0, each trial point held inside [0, 1]³.
fn nelder_mead(f: &dyn Fn([f64; 3]) -> f64, x0: [f64; 3]) -> ([f64; 3], f64) {
    let mut simplex = vec![x0];
    for i in 0..3 {
        let mut x = x0;
        x[i] = if x0[i] + 0.1 <= 1.0 { x0[i] + 0.1 } else { x0[i] - 0.1 };
        simplex.push(x);
    }
    let mut values: Vec<f64> = simplex.iter().map(|x| f(*x)).collect();
    for _ in 0..5000 {
        let mut order: Vec<usize> = (0..4).collect();
        order.sort_by(|&i, &j| values[i].partial_cmp(&values[j]).unwrap_or(std::cmp::Ordering::Equal));
        simplex = order.iter().map(|&i| simplex[i]).collect();
        values = order.iter().map(|&i| values[i]).collect();
        let (best, worst) = (values[0], values[3]);
        let mut size: f64 = 0.0;
        for x in &simplex[1..] {
            for j in 0..3 {
                size = size.max((x[j] - simplex[0][j]).abs());
            }
        }
        if size <= 1e-13 || (size <= 1e-10 && worst - best <= 1e-15 * best.abs()) {
            break;
        }
        let mut c = [0.0; 3];
        for (j, cj) in c.iter_mut().enumerate() {
            *cj = (simplex[0][j] + simplex[1][j] + simplex[2][j]) / 3.0;
        }
        let w = simplex[3];
        let toward = |k: f64, x: [f64; 3]| -> [f64; 3] {
            let mut out = [0.0; 3];
            for j in 0..3 {
                out[j] = clamp(c[j] + k * (x[j] - c[j]));
            }
            out
        };
        let reflected = toward(-1.0, w);
        let fr = f(reflected);
        if fr < best {
            let expanded = toward(-2.0, w);
            let fe = f(expanded);
            if fe < fr {
                (simplex[3], values[3]) = (expanded, fe);
            } else {
                (simplex[3], values[3]) = (reflected, fr);
            }
        } else if fr < values[2] {
            (simplex[3], values[3]) = (reflected, fr);
        } else {
            let (contracted, take) = if fr < worst {
                let x = toward(0.5, reflected);
                let fc = f(x);
                (x, (fc <= fr).then_some(fc))
            } else {
                let x = toward(0.5, w);
                let fc = f(x);
                (x, (fc < worst).then_some(fc))
            };
            if let Some(fc) = take {
                (simplex[3], values[3]) = (contracted, fc);
            } else {
                for i in 1..4 {
                    let mut x = [0.0; 3];
                    for j in 0..3 {
                        x[j] = simplex[0][j] + 0.5 * (simplex[i][j] - simplex[0][j]);
                    }
                    simplex[i] = x;
                    values[i] = f(x);
                }
            }
        }
    }
    let best = (0..4).fold(0, |b, i| if values[i] < values[b] { i } else { b });
    (simplex[best], values[best])
}

/// The weights with the least sum of squared one-step errors.
fn optimal_weights(f: &dyn Fn([f64; 3]) -> f64) -> [f64; 3] {
    let mut grid: Vec<([f64; 3], f64)> = Vec::with_capacity(1331);
    for a in 0..=10 {
        for g in 0..=10 {
            for d in 0..=10 {
                let w = [a as f64 / 10.0, g as f64 / 10.0, d as f64 / 10.0];
                grid.push((w, f(w)));
            }
        }
    }
    grid.sort_by(|x, y| x.1.partial_cmp(&y.1).unwrap_or(std::cmp::Ordering::Equal));
    let mut best: Option<([f64; 3], f64)> = None;
    for &(start, _) in grid.iter().take(3) {
        let found = nelder_mead(f, start);
        if best.is_none_or(|b| found.1 < b.1) {
            best = Some(found);
        }
    }
    best.map_or([0.2; 3], |b| b.0)
}

/// Brown's factor for the width of the m-th forecast's limits.
fn d_m(theta: f64, m: f64) -> f64 {
    let nu = 1.0 - theta;
    let k = theta / ((1.0 + nu) * (1.0 + nu) * (1.0 + nu));
    let base = 1.0 + 4.0 * nu + 5.0 * nu * nu;
    let top = 1.0 + k * (base + 2.0 * theta * (1.0 + 3.0 * nu) * m + 2.0 * theta * theta * m * m);
    let bottom = 1.0 + k * (base + 2.0 * theta * (1.0 + 3.0 * nu) + 2.0 * theta * theta);
    1.25 * (top / bottom).sqrt()
}

fn finite_or_null(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

pub fn winters(input: &WintersInput) -> Result<Value, EngineError> {
    let multiplicative = match input.model.as_str() {
        "multiplicative" => true,
        "additive" => false,
        _ => return Err(err("The model is multiplicative or additive.")),
    };
    let p = input.length;
    if p < 2 {
        return Err(err("The seasonal length must be a whole number of 2 or more."));
    }
    let weights = [input.level, input.trend, input.seasonal];
    if !input.optimize && !weights.iter().all(|w| (0.0..=1.0).contains(w)) {
        return Err(err("Each weight must lie between 0 and 1."));
    }
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(err("The confidence level must lie between 0 and 100%."));
    }
    if input.forecasts > MOST_FORECASTS {
        return Err(EngineError::new(format!("Give at most {MOST_FORECASTS} forecasts.")));
    }
    // The series runs to its last value; a gap before it is refused.
    let mut values: Vec<Option<f64>> = input.values.iter().map(|v| v.filter(|x| x.is_finite())).collect();
    while values.last().is_some_and(Option::is_none) {
        values.pop();
    }
    if let Some(at) = values.iter().position(Option::is_none) {
        return Err(EngineError::new(format!(
            "Winters' method needs a value in every row up to the last one; row {} is empty.",
            at + 1
        )));
    }
    let ys: Vec<f64> = values.into_iter().flatten().collect();
    let n = ys.len();
    if n > MOST_VALUES {
        return Err(EngineError::new(format!("Winters' method takes at most {MOST_VALUES} values.")));
    }
    if n < 2 * p {
        return Err(EngineError::new(format!(
            "Winters' method needs at least two full seasons: {} values for a seasonal length of {p}, and the column has {n}.",
            2 * p
        )));
    }
    if multiplicative && let Some(at) = ys.iter().position(|y| *y <= 0.0) {
        return Err(EngineError::new(format!(
            "The multiplicative model needs every value above 0, and row {} is not; use the additive model.",
            at + 1
        )));
    }
    let origin = input.origin.unwrap_or(n);
    if origin < 1 || origin > n {
        return Err(EngineError::new(format!("The origin must be a row from 1 to {n}.")));
    }

    // The working units.
    let shift = if multiplicative { 0.0 } else { ys[0] };
    let spread = ys.iter().fold(0.0_f64, |m, y| m.max((y - shift).abs()));
    let k = exponent(spread);
    let us: Vec<f64> = ys.iter().map(|y| ldexp(y - shift, -k)).collect();
    let up = |x: f64| ldexp(x, k);

    // The starting values.
    let (level0, trend0) = line(&us[..p]);
    let (a, b) = line(&us);
    let mut seasonal0 = Vec::with_capacity(p);
    for j in 0..p {
        let mut parts = Vec::new();
        for t in (j..n).step_by(p) {
            let fit = a + b * (t + 1) as f64;
            if multiplicative {
                if fit <= 0.0 {
                    return Err(err(
                        "The trend line through the data falls to 0 or below, so the multiplicative model has no seasonal ratios; use the additive model.",
                    ));
                }
                parts.push(us[t] / fit);
            } else {
                parts.push(us[t] - fit);
            }
        }
        seasonal0.push(fsum(parts.iter().copied()) / parts.len() as f64);
    }
    let initial = (level0, trend0, seasonal0.as_slice());

    let weights = if input.optimize {
        let f = |w: [f64; 3]| sse(&us, multiplicative, w, initial);
        optimal_weights(&f)
    } else {
        weights
    };
    let s = smooth(&us, multiplicative, weights, initial);
    let errors: Vec<f64> = us.iter().zip(&s.fits).map(|(y, f)| y - f).collect();
    let finite = s.level.iter().chain(&s.trend).chain(&s.seasonal).chain(&s.fits).all(|x| x.is_finite());
    if !finite {
        return Err(err("The smoothing ran past the numbers a computer can hold; check the data or use the additive model."));
    }

    // Back in the data's units.
    let seasonal_out = |x: f64| if multiplicative { x } else { up(x) };
    let level: Vec<f64> = s.level.iter().map(|l| up(*l) + shift).collect();
    let trend: Vec<f64> = s.trend.iter().map(|t| up(*t)).collect();
    let seasonal: Vec<f64> = s.seasonal[p..].iter().map(|x| seasonal_out(*x)).collect();
    let smoothed: Vec<f64> = (0..n)
        .map(|i| if multiplicative { up(s.level[i] * s.seasonal[p + i]) } else { up(s.level[i] + s.seasonal[p + i]) + shift })
        .collect();
    let fits: Vec<f64> = s.fits.iter().map(|f| up(*f) + shift).collect();
    let residuals: Vec<f64> = errors.iter().map(|e| up(*e)).collect();
    let ratios: Vec<f64> = residuals.iter().zip(&ys).filter(|(_, y)| **y != 0.0).map(|(e, y)| (e / y).abs()).collect();
    let mape = if ratios.is_empty() { None } else { Some(100.0 * fsum(ratios.iter().copied()) / ratios.len() as f64) };
    let mad = up(fsum(errors.iter().map(|e| e.abs())) / n as f64);
    let msd = ldexp(fsum(errors.iter().map(|e| e * e)) / n as f64, 2 * k);

    // The forecasts.
    let level_o = s.level[origin - 1];
    let trend_o = s.trend[origin - 1];
    let latest: Vec<f64> = (0..p).map(|j| s.seasonal[origin + j]).collect();
    let delta_w = fsum(s.deseasonalized[..origin].iter().copied()) / origin as f64;
    let theta = weights.iter().copied().fold(0.0, f64::max);
    let z = normal_inv_cdf(1.0 - (1.0 - input.confidence) / 2.0);
    let forecasts: Vec<Value> = (1..=input.forecasts)
        .map(|m| {
            let season = latest[(m - 1) % p];
            let ahead = level_o + m as f64 * trend_o;
            let f = if multiplicative { up(ahead * season) } else { up(ahead + season) + shift };
            let e = z * d_m(theta, m as f64) * up(delta_w);
            json!({ "period": origin + m, "forecast": finite_or_null(f), "lower": finite_or_null(f - e), "upper": finite_or_null(f + e) })
        })
        .collect();
    let mut final_seasonal = vec![0.0; p];
    for (j, x) in latest.iter().enumerate() {
        final_seasonal[(origin + j) % p] = seasonal_out(*x);
    }

    Ok(json!({
        "n": n,
        "length": p,
        "model": input.model,
        "optimized": input.optimize,
        "weights": { "level": weights[0], "trend": weights[1], "seasonal": weights[2] },
        "initial": {
            "level": up(level0) + shift,
            "trend": up(trend0),
            "seasonal": seasonal0.iter().map(|x| seasonal_out(*x)).collect::<Vec<f64>>(),
        },
        "level": level,
        "trend": trend,
        "seasonal": seasonal,
        "smooth": smoothed.into_iter().map(finite_or_null).collect::<Vec<Value>>(),
        "fits": fits,
        "residuals": residuals,
        "accuracy": { "mape": mape.map_or(Value::Null, finite_or_null), "mad": finite_or_null(mad), "msd": finite_or_null(msd) },
        "origin": origin,
        "deltaW": finite_or_null(up(delta_w)),
        "z": z,
        "confidence": input.confidence,
        "final": { "level": up(level_o) + shift, "trend": up(trend_o), "seasonal": final_seasonal },
        "forecasts": forecasts,
    }))
}
