//! Moving average, single exponential smoothing and double exponential smoothing (P9): the
//! forecasting tools of Stat › Time Series, each fitting the series one step ahead, measuring how
//! close those fits come (MAPE, MAD and MSD), and forecasting from an origin with 95% prediction
//! limits, as common quality software's help describes them.
//!
//! - **Moving average** of length k: Mₜ, the mean of the k values up to t (uncentered), or that
//!   mean placed at the middle of its k periods (centered; for an even k, the mean of two
//!   neighbouring averages). The fit at t is the uncentered average at t − 1, so the first k
//!   periods have none; the forecasts are the average at the origin, every period ahead, with
//!   limits ± 1.96·√MSD.
//! - **Single exponential smoothing** of weight α: Sₜ = Sₜ₋₁ + α(yₜ − Sₜ₋₁) from S₀, the mean of
//!   the first six values (all of them if fewer); the fit at t is Sₜ₋₁, and the forecasts are the
//!   smoothed value at the origin, with limits ± 1.96·1.25·MAD (1.25·MAD estimates the standard
//!   deviation of a normal error).
//! - **Double exponential smoothing** (Holt's method) of weights α (level) and γ (trend): the fit
//!   at t is Lₜ₋₁ + Tₜ₋₁, Lₜ = fit + α·eₜ and Tₜ = Tₜ₋₁ + αγ·eₜ (the same as
//!   Lₜ = αyₜ + (1 − α)(Lₜ₋₁ + Tₜ₋₁), Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁), from L₀ and T₀, the
//!   intercept and slope of the least-squares line of the values on the periods 1 to n (of the
//!   first six values, on the periods 1 to 6, for optimal weights; see below); the
//!   forecast m periods past the origin o is Lₒ + m·Tₒ, with limits ± 1.96·dₘ·MAD, where
//!   dₘ = 1.25·cₘ/c₁, cₘ² = 1 + β/(1 + δ)³·[(1 + 4δ + 5δ²) + 2β(1 + 3δ)m + 2β²m²], β = max(α, γ)
//!   and δ = 1 − β (Montgomery, Johnson and Gardiner, Forecasting and Time Series Analysis, 2nd ed.,
//!   1990, the variance of a double-smoothing forecast).
//! - **Optimal weights**: common quality software fits an ARIMA(0,1,1) or (0,2,2) model and starts
//!   the smoothing by backcasting. StatLab instead starts from the first values alone (the mean
//!   of the first six; the line through the first six, since a line through every value is already
//!   the best fit of the past and would leave the weights at 0) and chooses the weights between 0
//!   and 1 that minimize the sum of squared one-step errors
//!   Σ(yₜ − fitₜ)², the criterion of the e-Handbook (section 6.4.3): α by Brent's method on the sum's
//!   exact derivative, bracketed from a scan of 201 values; α and γ by Newton's method within the
//!   unit square on the sum's exact gradient and Hessian, from the four best points of a scan of
//!   21 × 21. Its weights are close to that software's but not the same.
//! - **Accuracy** over the periods with a fit: MAD = Σ|eₜ|/n, MSD = Σeₜ²/n and
//!   MAPE = 100·Σ|eₜ/yₜ|/n over the periods whose value is not 0.
//!
//! The work is done on the values less the first one, so values a billion off keep the digits that
//! differ, and the first value is added back to every level, fit and forecast.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::roots::brentq;
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most values a series takes.
pub const MOST_VALUES: usize = 100_000;
/// The most forecasts.
pub const MOST_FORECASTS: usize = 1000;
/// The values the single smoothing's start averages.
pub const START_VALUES: usize = 6;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmoothingInput {
    /// "moving-average", "single" or "double".
    pub method: String,
    pub values: Vec<Option<f64>>,
    /// The moving average's length.
    #[serde(default)]
    pub length: Option<usize>,
    /// Whether the moving averages are shown at the middle of their periods.
    #[serde(default)]
    pub centered: bool,
    /// Whether the weights are chosen to minimize the squared one-step errors.
    #[serde(default)]
    pub optimal: bool,
    /// The weights, when given: the level's α and the trend's γ.
    #[serde(default)]
    pub alpha: Option<f64>,
    #[serde(default)]
    pub gamma: Option<f64>,
    /// How many forecasts, from the origin (a period from 1 to n; the last if none).
    #[serde(default)]
    pub forecasts: usize,
    #[serde(default)]
    pub origin: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forecast {
    pub period: usize,
    pub forecast: f64,
    pub lower: f64,
    pub upper: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmoothingOutput {
    pub method: String,
    pub n: usize,
    pub length: Option<usize>,
    pub centered: bool,
    pub optimal: bool,
    pub alpha: Option<f64>,
    pub gamma: Option<f64>,
    /// The single smoothing's S₀, or the double smoothing's L₀ and T₀.
    pub initial: Option<f64>,
    pub initial_trend: Option<f64>,
    /// The moving averages as shown (centered or not).
    pub averages: Option<Vec<Option<f64>>>,
    /// The single smoothing's Sₜ, or the double smoothing's Lₜ and Tₜ.
    pub smoothed: Option<Vec<f64>>,
    pub trend: Option<Vec<f64>>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    /// How many periods have a fit, and the sum of their squared errors.
    pub fitted: usize,
    pub sse: f64,
    pub mape: Option<f64>,
    pub mad: f64,
    pub msd: f64,
    pub origin: usize,
    pub forecasts: Vec<Forecast>,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// Each period's moving average of the k values up to it (none before k), from prefix sums kept in
/// double-double, so each is the window's sum rounded once.
pub fn moving_averages(d: &[f64], k: usize) -> Vec<Option<f64>> {
    let mut prefix = vec![Dd::new(0.0)];
    for &v in d {
        let last = *prefix.last().unwrap_or(&Dd::new(0.0));
        prefix.push(last + Dd::new(v));
    }
    (0..d.len()).map(|t| if t + 1 >= k { Some((prefix[t + 1] - prefix[t + 1 - k]).to_f64() / k as f64) } else { None }).collect()
}

/// The moving averages placed at the middle of their periods: for an odd k, the average ending
/// (k − 1)/2 periods later; for an even k, the mean of the averages ending k/2 − 1 and k/2 later.
pub fn centered_averages(averages: &[Option<f64>], k: usize) -> Vec<Option<f64>> {
    let n = averages.len();
    (0..n)
        .map(|t| {
            if k % 2 == 1 {
                averages.get(t + (k - 1) / 2).copied().flatten()
            } else {
                let a = averages.get(t + k / 2 - 1).copied().flatten();
                let b = averages.get(t + k / 2).copied().flatten();
                a.zip(b).map(|(a, b)| (a + b) / 2.0)
            }
        })
        .collect()
}

/// Single exponential smoothing of weight α from S₀: each period's smoothed value and error.
pub fn smooth_single(d: &[f64], alpha: f64, s0: f64) -> (Vec<f64>, Vec<f64>) {
    let mut s = s0;
    let mut smoothed = Vec::with_capacity(d.len());
    let mut errors = Vec::with_capacity(d.len());
    for &y in d {
        let e = y - s;
        s += alpha * e;
        errors.push(e);
        smoothed.push(s);
    }
    (smoothed, errors)
}

/// The single smoothing's sum of squared errors and its first and second derivatives in α.
pub fn single_sse(d: &[f64], alpha: f64, s0: f64) -> (f64, f64, f64) {
    let (mut s, mut ds, mut d2s) = (s0, 0.0, 0.0);
    let (mut f, mut g, mut h) = (0.0, 0.0, 0.0);
    for &y in d {
        let e = y - s;
        let (de, d2e) = (-ds, -d2s);
        f += e * e;
        g += 2.0 * e * de;
        h += 2.0 * (de * de + e * d2e);
        // S = S + αe: dS' = dS + e + α·de, d²S' = d²S + 2·de + α·d²e.
        let next_d2s = d2s + 2.0 * de + alpha * d2e;
        ds = ds + e + alpha * de;
        d2s = next_d2s;
        s += alpha * e;
    }
    (f, g, h)
}

/// The weight between 0 and 1 that minimizes the single smoothing's squared errors: a scan of the
/// derivative at 201 weights, Brent's method on each rise through 0, and the ends where the sum
/// falls toward them; the lowest sum wins.
pub fn optimal_single(d: &[f64], s0: f64) -> f64 {
    const STEPS: usize = 200;
    let grid: Vec<f64> = (0..=STEPS).map(|i| i as f64 / STEPS as f64).collect();
    let slopes: Vec<f64> = grid.iter().map(|&a| single_sse(d, a, s0).1).collect();
    let mut candidates = Vec::new();
    if slopes[0] >= 0.0 {
        candidates.push(0.0);
    }
    for i in 0..STEPS {
        if slopes[i] < 0.0 && slopes[i + 1] > 0.0 {
            let root = brentq(|a| single_sse(d, a, s0).1, grid[i], grid[i + 1], 1e-15, 4.0 * f64::EPSILON, 200);
            candidates.push(root.map_or((grid[i] + grid[i + 1]) / 2.0, |r| r.root));
        } else if i > 0 && slopes[i] == 0.0 {
            candidates.push(grid[i]);
        }
    }
    if slopes[STEPS] <= 0.0 {
        candidates.push(1.0);
    }
    let mut best = (f64::INFINITY, 1.0);
    for a in candidates {
        let f = single_sse(d, a, s0).0;
        if f < best.0 {
            best = (f, a);
        }
    }
    best.1
}

/// A value with its first and second derivatives in two variables, α and γ.
#[derive(Debug, Clone, Copy)]
struct D2 {
    v: f64,
    a: f64,
    g: f64,
    aa: f64,
    ag: f64,
    gg: f64,
}

impl D2 {
    fn constant(v: f64) -> D2 {
        D2 { v, a: 0.0, g: 0.0, aa: 0.0, ag: 0.0, gg: 0.0 }
    }
    fn add(self, o: D2) -> D2 {
        D2 { v: self.v + o.v, a: self.a + o.a, g: self.g + o.g, aa: self.aa + o.aa, ag: self.ag + o.ag, gg: self.gg + o.gg }
    }
    fn sub(self, o: D2) -> D2 {
        D2 { v: self.v - o.v, a: self.a - o.a, g: self.g - o.g, aa: self.aa - o.aa, ag: self.ag - o.ag, gg: self.gg - o.gg }
    }
    fn mul(self, o: D2) -> D2 {
        D2 {
            v: self.v * o.v,
            a: self.a * o.v + self.v * o.a,
            g: self.g * o.v + self.v * o.g,
            aa: self.aa * o.v + 2.0 * self.a * o.a + self.v * o.aa,
            ag: self.ag * o.v + self.a * o.g + self.g * o.a + self.v * o.ag,
            gg: self.gg * o.v + 2.0 * self.g * o.g + self.v * o.gg,
        }
    }
}

/// Holt's method of weights α and γ from L₀ and T₀: each period's level, trend and error.
pub fn smooth_double(d: &[f64], alpha: f64, gamma: f64, l0: f64, t0: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let (mut l, mut t) = (l0, t0);
    let (mut levels, mut trends, mut errors) = (Vec::with_capacity(d.len()), Vec::with_capacity(d.len()), Vec::with_capacity(d.len()));
    let ag = alpha * gamma;
    for &y in d {
        let fit = l + t;
        let e = y - fit;
        l = fit + alpha * e;
        t += ag * e;
        levels.push(l);
        trends.push(t);
        errors.push(e);
    }
    (levels, trends, errors)
}

/// Holt's sum of squared errors with its gradient (in α, γ) and Hessian (αα, αγ, γγ).
pub fn double_sse(d: &[f64], alpha: f64, gamma: f64, l0: f64, t0: f64) -> (f64, [f64; 2], [f64; 3]) {
    let a = D2 { v: alpha, a: 1.0, g: 0.0, aa: 0.0, ag: 0.0, gg: 0.0 };
    let c = D2 { v: gamma, a: 0.0, g: 1.0, aa: 0.0, ag: 0.0, gg: 0.0 };
    let ac = a.mul(c);
    let (mut l, mut t) = (D2::constant(l0), D2::constant(t0));
    let mut sum = D2::constant(0.0);
    for &y in d {
        let fit = l.add(t);
        let e = D2::constant(y).sub(fit);
        sum = sum.add(e.mul(e));
        l = fit.add(a.mul(e));
        t = t.add(ac.mul(e));
    }
    (sum.v, [sum.a, sum.g], [sum.aa, sum.ag, sum.gg])
}

/// The weights in the unit square that minimize Holt's squared errors: Newton's method on the exact
/// gradient and Hessian, a weight at 0 or 1 held there while the sum falls outward, from each of the
/// four lowest points of a 21 × 21 scan; the lowest sum wins. With α at 0 the trend never changes,
/// so γ is set to 0.
pub fn optimal_double(d: &[f64], l0: f64, t0: f64) -> (f64, f64) {
    const STEPS: usize = 20;
    let mut scan: Vec<(f64, f64, f64)> = Vec::new();
    for i in 0..=STEPS {
        for j in 0..=STEPS {
            let (a, g) = (i as f64 / STEPS as f64, j as f64 / STEPS as f64);
            scan.push((double_sse(d, a, g, l0, t0).0, a, g));
        }
    }
    scan.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut best = (f64::INFINITY, 1.0, 1.0);
    for &(_, a, g) in scan.iter().take(4) {
        let (a, g) = newton_box(d, l0, t0, a, g);
        let f = double_sse(d, a, g, l0, t0).0;
        if f < best.0 {
            best = (f, a, g);
        }
    }
    if best.1 == 0.0 { (0.0, 0.0) } else { (best.1, best.2) }
}

/// The free coordinates' gradient length: a weight at 0 with the sum rising inward, or at 1 with
/// the sum falling outward, is held.
fn free_mask(x: [f64; 2], g: [f64; 2]) -> [bool; 2] {
    [0, 1].map(|i| !((x[i] <= 0.0 && g[i] > 0.0) || (x[i] >= 1.0 && g[i] < 0.0)))
}

fn free_norm(x: [f64; 2], g: [f64; 2]) -> f64 {
    let free = free_mask(x, g);
    (0..2).filter(|&i| free[i]).map(|i| g[i] * g[i]).sum::<f64>().sqrt()
}

/// Newton's method in the unit square from (α, γ).
fn newton_box(d: &[f64], l0: f64, t0: f64, alpha: f64, gamma: f64) -> (f64, f64) {
    let mut x = [alpha, gamma];
    let (mut f, mut g, mut h) = double_sse(d, x[0], x[1], l0, t0);
    for _ in 0..200 {
        let free = free_mask(x, g);
        let mut p = [0.0, 0.0];
        if free[0] && free[1] {
            let det = h[0] * h[2] - h[1] * h[1];
            if h[0] > 0.0 && det > 0.0 {
                p = [-(h[2] * g[0] - h[1] * g[1]) / det, -(h[0] * g[1] - h[1] * g[0]) / det];
            }
        } else {
            for i in 0..2 {
                let hii = if i == 0 { h[0] } else { h[2] };
                if free[i] && hii > 0.0 {
                    p[i] = -g[i] / hii;
                }
            }
        }
        // Where the Hessian is not positive, a step down the gradient, a quarter of the square long.
        if p == [0.0, 0.0] {
            let gf = [0, 1].map(|i| if free[i] { g[i] } else { 0.0 });
            let top = gf[0].abs().max(gf[1].abs());
            if top == 0.0 || !top.is_finite() {
                break;
            }
            p = [-0.25 * gf[0] / top, -0.25 * gf[1] / top];
        }
        let norm = free_norm(x, g);
        let mut step = 1.0;
        let mut moved = None;
        for _ in 0..60 {
            let xn = [(x[0] + step * p[0]).clamp(0.0, 1.0), (x[1] + step * p[1]).clamp(0.0, 1.0)];
            if xn == x {
                break;
            }
            let (fn_, gn, hn) = double_sse(d, xn[0], xn[1], l0, t0);
            // A step is taken when the sum falls, or when it holds within rounding and the gradient
            // shrinks, so the last steps of Newton's method still land on the minimum.
            if fn_ < f || (fn_ <= f + 8.0 * f64::EPSILON * f.abs() && free_norm(xn, gn) < norm) {
                moved = Some((xn, fn_, gn, hn));
                break;
            }
            step /= 2.0;
        }
        let Some((xn, fn_, gn, hn)) = moved else { break };
        let change = (xn[0] - x[0]).abs().max((xn[1] - x[1]).abs());
        (x, f, g, h) = (xn, fn_, gn, hn);
        if change <= 1e-15 {
            break;
        }
    }
    (x[0], x[1])
}

/// The double smoothing's factor dₘ for the limits m periods ahead.
pub fn double_factor(alpha: f64, gamma: f64, m: f64) -> f64 {
    let beta = alpha.max(gamma);
    let delta = 1.0 - beta;
    let c2 = |tau: f64| {
        1.0 + beta / (1.0 + delta).powi(3)
            * ((1.0 + 4.0 * delta + 5.0 * delta * delta) + 2.0 * beta * (1.0 + 3.0 * delta) * tau + 2.0 * beta * beta * tau * tau)
    };
    1.25 * (c2(m) / c2(1.0)).sqrt()
}

/// The intercept and slope of the least-squares line of the values on the periods 1 to n.
pub fn time_line(d: &[f64]) -> (f64, f64) {
    let n = d.len() as f64;
    let mean_t = (n + 1.0) / 2.0;
    let mean_d = fsum(d.iter().copied()) / n;
    let sxy = fsum(d.iter().enumerate().map(|(i, &v)| (i as f64 + 1.0 - mean_t) * (v - mean_d)));
    let sxx = fsum((0..d.len()).map(|i| (i as f64 + 1.0 - mean_t) * (i as f64 + 1.0 - mean_t)));
    let slope = sxy / sxx;
    (mean_d - slope * mean_t, slope)
}

pub fn smoothing(input: &SmoothingInput) -> Result<SmoothingOutput, EngineError> {
    let method = input.method.as_str();
    if !matches!(method, "moving-average" | "single" | "double") {
        return Err(err("The method is moving-average, single or double."));
    }
    let n = input.values.len();
    if n > MOST_VALUES {
        return Err(EngineError::new(format!("A series takes at most {MOST_VALUES} values.")));
    }
    if input.values.iter().any(|v| !v.is_some_and(f64::is_finite)) {
        return Err(err("A time series needs a value in every period: fill in or remove the missing values."));
    }
    let y: Vec<f64> = input.values.iter().map(|v| v.unwrap_or(0.0)).collect();
    let fewest = match method {
        "moving-average" => input.length.unwrap_or(0).max(1) + 1,
        "single" => 3,
        _ => 4,
    };
    if n < fewest {
        return Err(match fewest {
            3 if method == "single" => err("Single exponential smoothing needs at least 3 values."),
            4 if method == "double" => err("Double exponential smoothing needs at least 4 values."),
            _ => err("A moving average needs more values than its length."),
        });
    }
    if input.forecasts > MOST_FORECASTS {
        return Err(EngineError::new(format!("Ask for at most {MOST_FORECASTS} forecasts.")));
    }
    let first = y[0];
    let d: Vec<f64> = y.iter().map(|v| v - first).collect();
    let spread = d.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    if !spread.is_finite() || spread > 1e150 || (spread > 0.0 && spread < 1e-150) {
        return Err(err("The values are too far apart, or too close together, to work with: record them in other units."));
    }
    let back = |v: f64| v + first;

    let k = input.length.unwrap_or(0);
    let (mut alpha, mut gamma, mut initial, mut initial_trend) = (None, None, None, None);
    let (mut averages, mut smoothed, mut trend) = (None, None, None);
    let mut fits_d: Vec<Option<f64>> = vec![None; n];
    // The forecast at the origin and its slope, in the shifted units.
    let last: Box<dyn Fn(usize) -> (f64, f64)>;
    let origin_min;
    match method {
        "moving-average" => {
            if k < 1 {
                return Err(err("The length of the moving average must be a whole number of 1 or more."));
            }
            let plain = moving_averages(&d, k);
            for t in k..n {
                fits_d[t] = plain[t - 1];
            }
            let shown = if input.centered { centered_averages(&plain, k) } else { plain.clone() };
            averages = Some(shown.iter().map(|v| v.map(back)).collect::<Vec<_>>());
            origin_min = k;
            last = Box::new(move |o| (plain[o - 1].unwrap_or(f64::NAN), 0.0));
        }
        "single" => {
            let s0 = fsum(d.iter().take(START_VALUES).copied()) / d.len().min(START_VALUES) as f64;
            let a = if input.optimal {
                if d.iter().all(|&v| v == d[0]) {
                    return Err(err("Every value is the same, so every weight fits them exactly: give a weight."));
                }
                optimal_single(&d, s0)
            } else {
                match input.alpha {
                    Some(a) if a > 0.0 && a <= 1.0 => a,
                    _ => return Err(err("The weight must be above 0 and at most 1.")),
                }
            };
            let (s, _) = smooth_single(&d, a, s0);
            for t in 0..n {
                fits_d[t] = Some(if t == 0 { s0 } else { s[t - 1] });
            }
            alpha = Some(a);
            initial = Some(back(s0));
            smoothed = Some(s.iter().map(|&v| back(v)).collect::<Vec<_>>());
            origin_min = 1;
            last = Box::new(move |o| (s[o - 1], 0.0));
        }
        _ => {
            // Given weights start from the line through every value, as common quality software
            // does; optimal ones from the line through the first six, since a start fitted to every
            // value would make never updating it (α = 0) the best fit of the past.
            let (l0, t0) = time_line(if input.optimal { &d[..n.min(START_VALUES)] } else { &d });
            let (a, g) = if input.optimal {
                let flat = d.iter().enumerate().map(|(i, &v)| v - (l0 + t0 * (i as f64 + 1.0))).fold(0.0_f64, |m, r| m.max(r.abs()));
                if flat <= 64.0 * f64::EPSILON * spread {
                    return Err(err("The values lie on a straight line, so every pair of weights fits them exactly: give the weights."));
                }
                optimal_double(&d, l0, t0)
            } else {
                match (input.alpha, input.gamma) {
                    (Some(a), Some(g)) if a > 0.0 && a <= 1.0 && g > 0.0 && g <= 1.0 => (a, g),
                    _ => return Err(err("The weights must be above 0 and at most 1.")),
                }
            };
            let (levels, trends, _) = smooth_double(&d, a, g, l0, t0);
            for t in 0..n {
                fits_d[t] = Some(if t == 0 { l0 + t0 } else { levels[t - 1] + trends[t - 1] });
            }
            alpha = Some(a);
            gamma = Some(g);
            initial = Some(back(l0));
            initial_trend = Some(t0);
            smoothed = Some(levels.iter().map(|&v| back(v)).collect::<Vec<_>>());
            trend = Some(trends.clone());
            origin_min = 1;
            last = Box::new(move |o| (levels[o - 1], trends[o - 1]));
        }
    }

    // The errors and the accuracy over the periods with a fit.
    let residuals: Vec<Option<f64>> = (0..n).map(|t| fits_d[t].map(|f| d[t] - f)).collect();
    let errors: Vec<f64> = residuals.iter().flatten().copied().collect();
    let fitted = errors.len();
    let sse = fsum(errors.iter().map(|e| e * e));
    let mad = fsum(errors.iter().map(|e| e.abs())) / fitted as f64;
    let msd = sse / fitted as f64;
    let shares: Vec<f64> = (0..n).filter_map(|t| residuals[t].filter(|_| y[t] != 0.0).map(|e| (e / y[t]).abs())).collect();
    let mape = (!shares.is_empty()).then(|| 100.0 * fsum(shares.iter().copied()) / shares.len() as f64);

    // The forecasts.
    let origin = input.origin.unwrap_or(n);
    if origin < origin_min || origin > n {
        return Err(if averages.is_some() {
            err("The forecasts' origin must be a period from the moving average's length to the last.")
        } else {
            err("The forecasts' origin must be a period from 1 to the last.")
        });
    }
    let (level, slope) = last(origin);
    let forecasts = (1..=input.forecasts)
        .map(|m| {
            let forecast = back(level + m as f64 * slope);
            let half = match method {
                "moving-average" => 1.96 * msd.sqrt(),
                "single" => 1.96 * 1.25 * mad,
                _ => 1.96 * double_factor(alpha.unwrap_or(0.0), gamma.unwrap_or(0.0), m as f64) * mad,
            };
            Forecast { period: origin + m, forecast, lower: forecast - half, upper: forecast + half }
        })
        .collect();

    Ok(SmoothingOutput {
        method: method.to_owned(),
        n,
        length: (method == "moving-average").then_some(k),
        centered: method == "moving-average" && input.centered,
        optimal: method != "moving-average" && input.optimal,
        alpha,
        gamma,
        initial,
        initial_trend,
        averages,
        smoothed,
        trend,
        fits: fits_d.iter().map(|f| f.map(back)).collect(),
        residuals,
        fitted,
        sse,
        mape,
        mad,
        msd,
        origin,
        forecasts,
    })
}
