//! Trend analysis (P9, Stat › Time Series › Trend analysis): one smooth curve of time fitted to a
//! series in time order, t = 1, 2, …, n, and extended to forecast the periods after it.
//!
//! - Linear, ŷₜ = b₀ + b₁·t, and quadratic, ŷₜ = b₀ + b₁·t + b₂·t², by least squares on
//!   `statlab-core`'s double-double QR, fitted to the departures from the first value.
//! - Exponential growth, ŷₜ = b₀·b₁ᵗ, and the S-curve, Pearl and Reed's logistic
//!   ŷₜ = 10ᵃ/(b₀ + b₁·b₂ᵗ) (PNAS 6, 1920, 275–288), by nonlinear least squares on the data's own
//!   scale: the coefficients that minimize Σ(yₜ − ŷₜ)², found by Gauss-Newton steps (each step a
//!   least-squares solve on the double-double QR, halved while the sum of squares does not fall).
//!   The exponential starts from the straight line through ln yₜ; the S-curve from that line
//!   through ln(K/yₜ − 1) for eleven ceilings K a little to far above the data, keeping the fit with
//!   the least sum of squares. 10ᵃ is the smallest power of ten at or above the largest value, a
//!   scale that changes no fit; the intercept is 10ᵃ/(b₀ + b₁), the asymptote 10ᵃ/b₀ and the
//!   asymptotic rate b₂.
//! - The values are scaled by a power of two (exactly) and time is centred at its mean while the
//!   curves are fitted, so values near 1e±150 neither overflow nor underflow and the steps stay
//!   well conditioned.
//! - A missing value is left out of the fit and keeps its place in time; only the values up to the
//!   forecast origin (the last row used, all of them by default) are fitted.
//! - The accuracy measures as common quality software defines them: MAPE = 100·Σ|eₜ/yₜ|/n over
//!   the values that are not 0, MAD = Σ|eₜ|/n and MSD = Σeₜ²/n, eₜ = yₜ − ŷₜ.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;

use crate::EngineError;

/// The longest series the analysis takes.
pub const MOST_VALUES: usize = 100_000;
/// The most forecasts.
pub const MOST_FORECASTS: usize = 1000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrendInput {
    pub values: Vec<Option<f64>>,
    /// "linear", "quadratic", "exponential" or "scurve".
    pub model: String,
    #[serde(default)]
    pub forecasts: f64,
    /// The last row fitted, counted from 1; all the rows when missing.
    #[serde(default)]
    pub origin: Option<f64>,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The fewest values each model needs.
pub fn fewest(model: &str) -> usize {
    match model {
        "quadratic" | "scurve" => 4,
        _ => 3,
    }
}

/// The power of two near |x|'s size: 2^k ≤ |x| < 2^(k+1).
fn exponent(x: f64) -> i32 {
    if x == 0.0 || !x.is_finite() {
        return 0;
    }
    let (_, e) = frexp(x.abs());
    e - 1
}

/// x = m·2^e with 0.5 ≤ m < 1.
fn frexp(x: f64) -> (f64, i32) {
    let bits = x.to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    if raw == 0 {
        let (m, e) = frexp(x * 2f64.powi(64));
        return (m, e - 64);
    }
    let m = f64::from_bits((bits & !(0x7ffu64 << 52)) | (1022u64 << 52));
    (m, raw - 1022)
}

/// The accuracy measures of the residuals eₜ = yₜ − ŷₜ: MAPE (over the values that are not 0;
/// none when every value is 0), MAD and MSD, each over the values given.
pub fn accuracy(values: &[Option<f64>], residuals: &[Option<f64>]) -> (Option<f64>, f64, f64) {
    let mut absolute = Vec::new();
    let mut squares = Vec::new();
    let mut percents = Vec::new();
    for (value, residual) in values.iter().zip(residuals) {
        let (Some(y), Some(e)) = (value, residual) else { continue };
        let e = *e;
        absolute.push(e.abs());
        squares.push(e * e);
        if *y != 0.0 {
            percents.push((e / y).abs());
        }
    }
    let n = absolute.len() as f64;
    let mape = (!percents.is_empty()).then(|| 100.0 * fsum(percents.iter().copied()) / percents.len() as f64);
    (mape, fsum(absolute) / n, fsum(squares) / n)
}

/// A curve's fits at each point, each fit's derivative by each parameter (a column a parameter),
/// and each point's second derivatives, row-major.
type Curve = (Vec<f64>, Vec<Vec<f64>>, Vec<Vec<f64>>);

/// Solves a small system by Gaussian elimination with partial pivoting; none when singular.
fn solve_small(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c] == 0.0 || !a[p][c].is_finite() {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            let (top, bottom) = a.split_at_mut(r);
            for (target, &source) in bottom[0][c..].iter_mut().zip(&top[c][c..]) {
                *target -= f * source;
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        let s = fsum((c + 1..n).map(|k| -a[c][k] * x[k]).chain([b[c]]));
        x[c] = s / a[c][c];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// Nonlinear least squares on a curve of `theta`: Gauss-Newton steps, each J·δ = r solved by
/// least squares on the double-double QR and halved while the sum of squares does not fall, until
/// a step is a millionth of the parameters' size; then Newton's method on the gradient's equations
/// (with the curve's second derivatives), whose steps keep shrinking where the sum of squares no
/// longer shows a change, until a step is rounding or stops shrinking. `scales` gives the size
/// below which a change in each parameter counts as none. Gives the parameters and whether they
/// settled, or none where the data do not identify them.
fn fit_curve(y: &[f64], mut theta: Vec<f64>, scales: &[f64], curve: &dyn Fn(&[f64]) -> Option<Curve>) -> Option<(Vec<f64>, bool)> {
    let p = theta.len();
    let sse = |fits: &[f64]| fsum(y.iter().zip(fits).map(|(y, f)| (y - f) * (y - f)));
    let size =
        |step: &[f64], theta: &[f64]| step.iter().zip(theta).zip(scales).map(|((d, t), s)| d.abs() / t.abs().max(*s)).fold(0.0, f64::max);
    let (mut fits, mut jacobian, _) = curve(&theta)?;
    let mut current = sse(&fits);
    let mut close = false;
    for _ in 0..500 {
        let residuals: Vec<f64> = y.iter().zip(&fits).map(|(y, f)| y - f).collect();
        let columns: Vec<Vec<Dd>> = jacobian.iter().map(|c| c.iter().map(|&v| Dd::new(v)).collect()).collect();
        let solve = least_squares(&columns, &residuals, None);
        if solve.aliased.iter().any(|&a| a) || solve.coefficients.iter().any(|d| !d.is_finite()) {
            return None;
        }
        let step = solve.coefficients;
        if size(&step, &theta) <= 1e-6 {
            close = true;
            break;
        }
        let mut factor = 1.0;
        let mut taken = false;
        for _ in 0..60 {
            let trial: Vec<f64> = theta.iter().zip(&step).map(|(t, d)| t + factor * d).collect();
            if let Some((f, j, _)) = curve(&trial) {
                let s = sse(&f);
                if s.is_finite() && s < current {
                    theta = trial;
                    fits = f;
                    jacobian = j;
                    current = s;
                    taken = true;
                    break;
                }
            }
            factor /= 2.0;
        }
        if !taken {
            // No step lowers the sum of squares: Newton's method takes it from here.
            close = true;
            break;
        }
    }
    if !close {
        return Some((theta, false));
    }
    let mut last = f64::INFINITY;
    for _ in 0..100 {
        let (fits, jacobian, hessians) = curve(&theta)?;
        let residuals: Vec<f64> = y.iter().zip(&fits).map(|(y, f)| y - f).collect();
        let gradient: Vec<f64> = (0..p).map(|i| fsum(residuals.iter().zip(&jacobian[i]).map(|(r, j)| r * j))).collect();
        let matrix: Vec<Vec<f64>> = (0..p)
            .map(|i| {
                (0..p)
                    .map(|k| fsum((0..y.len()).map(|n| jacobian[i][n] * jacobian[k][n] - residuals[n] * hessians[n][i * p + k])))
                    .collect()
            })
            .collect();
        let step = solve_small(matrix, gradient)?;
        let now = size(&step, &theta);
        let next: Vec<f64> = theta.iter().zip(&step).map(|(t, d)| t + d).collect();
        curve(&next)?;
        theta = next;
        if now <= 1e-15 || (now < 1e-9 && now > last / 2.0) {
            return Some((theta, true));
        }
        if now > 1e-3 {
            // Newton's method has left the neighbourhood of a minimum.
            return Some((theta, false));
        }
        last = now;
    }
    Some((theta, false))
}

/// A fitted trend: its coefficients, 10ᵃ's a for the S-curve, and the fit at any t.
struct Trend {
    coefficients: Vec<f64>,
    power: Option<i32>,
    /// The fit at t, in double-double where the trend is a polynomial (so a residual keeps its
    /// digits for values far from 0).
    at: Box<dyn Fn(f64) -> Dd>,
    extra: Value,
}

fn polynomial(ts: &[f64], ys: &[f64], degree: usize) -> Result<Trend, EngineError> {
    // Fitted to the departures from the first value (exact for values of one size), so a series
    // a billion off keeps the digits in which its values differ.
    let base = ys[0];
    let departures: Vec<f64> = ys.iter().map(|y| y - base).collect();
    if departures.iter().any(|d| !d.is_finite()) {
        return Err(err("The values are too far apart to work with."));
    }
    let columns: Vec<Vec<Dd>> = (0..=degree).map(|k| ts.iter().map(|&t| Dd::new(t).powi(k as u32)).collect()).collect();
    let fit = least_squares(&columns, &departures, None);
    if fit.aliased.iter().any(|&a| a) {
        return Err(err("The values fitted fall at too few distinct times for this model."));
    }
    let c = fit.coefficients;
    let mut b = c.clone();
    b[0] = (Dd::new(base) + Dd::new(c[0])).to_f64();
    Ok(Trend {
        coefficients: b,
        power: None,
        at: Box::new(move |t| {
            // Horner's rule in double-double, on the first value.
            let mut s = Dd::new(0.0);
            for k in (0..c.len()).rev() {
                s = s * Dd::new(t) + Dd::new(c[k]);
            }
            s + Dd::new(base)
        }),
        extra: json!({}),
    })
}

fn exponential(ts: &[f64], ys: &[f64]) -> Result<Trend, EngineError> {
    let shift = exponent(ys.iter().fold(0.0f64, |m, y| m.max(y.abs())));
    let u: Vec<f64> = ys.iter().map(|&y| ldexp(y, -shift)).collect();
    let mean = fsum(ts.iter().copied()) / ts.len() as f64;
    let tc: Vec<f64> = ts.iter().map(|t| t - mean).collect();
    // The start: the straight line through ln u.
    let logs: Vec<f64> = u.iter().map(|v| v.ln()).collect();
    let line = least_squares(&[vec![Dd::ONE; tc.len()], tc.iter().map(|&t| Dd::new(t)).collect()], &logs, None);
    let start = vec![line.coefficients[0].exp(), line.coefficients[1]];
    let range = ts.last().unwrap() - ts.first().unwrap();
    let model = |theta: &[f64]| -> Option<Curve> {
        let (a, c) = (theta[0], theta[1]);
        let grow: Vec<f64> = tc.iter().map(|t| (c * t).exp()).collect();
        let fits: Vec<f64> = grow.iter().map(|g| a * g).collect();
        if fits.iter().any(|f| !f.is_finite()) {
            return None;
        }
        let dc: Vec<f64> = tc.iter().zip(&fits).map(|(t, f)| t * f).collect();
        let hessians: Vec<Vec<f64>> = tc.iter().zip(&grow).map(|(t, g)| vec![0.0, t * g, t * g, a * t * t * g]).collect();
        Some((fits, vec![grow, dc], hessians))
    };
    let Some((theta, settled)) = fit_curve(&u, start, &[1e-300, 1.0 / range.max(1.0)], &model) else {
        return Err(err("The exponential growth has no best fit to these data."));
    };
    if !settled {
        return Err(err("The exponential growth has no best fit to these data."));
    }
    let (a, c) = (theta[0], theta[1]);
    let b1 = c.exp();
    let b0 = ldexp(a * (-c * mean).exp(), shift);
    if !(b0.is_finite() && b1.is_finite()) {
        return Err(err("The exponential growth has no best fit to these data."));
    }
    Ok(Trend {
        coefficients: vec![b0, b1],
        power: None,
        at: Box::new(move |t| Dd::new(ldexp(a * (c * (t - mean)).exp(), shift))),
        extra: json!({ "growth": c.exp_m1() }),
    })
}

/// 10ᵃ/2^e in double-double, rounded once, without overflow for any a and e the data allow.
fn ten_over_two(a: i32, e: i32) -> f64 {
    let mut d = Dd::ONE;
    let mut shift = -e;
    let ten = Dd::new(10.0);
    for _ in 0..a.unsigned_abs() {
        d = if a > 0 { d * ten } else { d / ten };
        if d.hi > 2f64.powi(500) {
            d = d.scale(-500);
            shift += 500;
        } else if d.hi < 2f64.powi(-500) {
            d = d.scale(500);
            shift -= 500;
        }
    }
    d.scale(shift).to_f64()
}

/// The smallest whole a with 10ᵃ at or above x (x above 0).
pub fn power_of_ten(x: f64) -> i32 {
    let mut a = x.log10().ceil() as i32;
    // log10 may round across a power of ten; settle it by the exact comparison 10ᵃ against x.
    let at_least = |a: i32| {
        let e = exponent(x);
        ten_over_two(a, e) >= ldexp(x, -e)
    };
    while at_least(a - 1) {
        a -= 1;
    }
    while !at_least(a) {
        a += 1;
    }
    a
}

const CEILINGS: [f64; 11] = [1.0001, 1.001, 1.01, 1.05, 1.1, 1.3, 1.6, 2.0, 3.0, 5.0, 10.0];

fn s_curve(ts: &[f64], ys: &[f64]) -> Result<Trend, EngineError> {
    let top = ys.iter().fold(0.0f64, |m, y| m.max(*y));
    let shift = exponent(top);
    let u: Vec<f64> = ys.iter().map(|&y| ldexp(y, -shift)).collect();
    let peak = ldexp(top, -shift);
    let mean = fsum(ts.iter().copied()) / ts.len() as f64;
    let tc: Vec<f64> = ts.iter().map(|t| t - mean).collect();
    let range = ts.last().unwrap() - ts.first().unwrap();
    let model = |theta: &[f64]| -> Option<Curve> {
        let (p, q, c) = (theta[0], theta[1], theta[2]);
        let mut fits = Vec::with_capacity(tc.len());
        let (mut dp, mut dq, mut dc) = (Vec::new(), Vec::new(), Vec::new());
        let mut hessians = Vec::with_capacity(tc.len());
        for t in &tc {
            let g = (c * t).exp();
            let d = p + q * g;
            let f = 1.0 / d;
            if !(d > 0.0 && f.is_finite()) {
                return None;
            }
            let f2 = f * f;
            fits.push(f);
            // f = 1/D: ∂f = −f²·∂D and ∂²f = 2f³·∂D∂Dᵀ − f²·∂²D, with ∂D = (1, g, q·t·g) and
            // ∂²D zero but for ∂q∂c = t·g and ∂c² = q·t²·g.
            let grad = [1.0, g, q * t * g];
            let second = [[0.0, 0.0, 0.0], [0.0, 0.0, t * g], [0.0, t * g, q * t * t * g]];
            let mut h = vec![0.0; 9];
            for i in 0..3 {
                for k in 0..3 {
                    h[i * 3 + k] = 2.0 * f2 * f * grad[i] * grad[k] - f2 * second[i][k];
                }
            }
            hessians.push(h);
            dp.push(-f2);
            dq.push(-f2 * g);
            dc.push(-f2 * q * t * g);
        }
        Some((fits, vec![dp, dq, dc], hessians))
    };
    let sse = |theta: &[f64]| model(theta).map(|(f, _, _)| fsum(u.iter().zip(&f).map(|(y, f)| (y - f) * (y - f))));
    let mut best: Option<(Vec<f64>, f64)> = None;
    let axis: Vec<Dd> = tc.iter().map(|&t| Dd::new(t)).collect();
    for k in CEILINGS {
        let ceiling = k * peak;
        let z: Vec<f64> = u.iter().map(|v| (ceiling / v - 1.0).ln()).collect();
        if z.iter().any(|z| !z.is_finite()) {
            continue;
        }
        let line = least_squares(&[vec![Dd::ONE; tc.len()], axis.clone()], &z, None);
        if line.aliased.iter().any(|&a| a) {
            continue;
        }
        let start = vec![1.0 / ceiling, line.coefficients[0].exp() / ceiling, line.coefficients[1]];
        let Some((theta, settled)) = fit_curve(&u, start, &[1e-300, 1e-300, 1.0 / range.max(1.0)], &model) else { continue };
        if !settled {
            continue;
        }
        if let Some(s) = sse(&theta)
            && best.as_ref().is_none_or(|(_, b)| s < *b)
        {
            best = Some((theta, s));
        }
    }
    let Some((theta, _)) = best else {
        return Err(err(
            "The S-curve has no best fit to these data: they do not rise or fall toward a level. Try the exponential growth or the quadratic model.",
        ));
    };
    let (p, q, c) = (theta[0], theta[1], theta[2]);
    let a = power_of_ten(top);
    let scale = ten_over_two(a, shift);
    let b0 = scale * p;
    let b1 = scale * q * (-c * mean).exp();
    let b2 = c.exp();
    if ![b0, b1, b2].iter().all(|v| v.is_finite()) || b1 == 0.0 {
        return Err(err("The S-curve has no best fit to these data: they do not rise or fall toward a level."));
    }
    let at = move |t: f64| {
        let d = p + q * (c * (t - mean)).exp();
        if d > 0.0 { ldexp(1.0 / d, shift) } else { f64::NAN }
    };
    let intercept = at(0.0);
    let asymptote = if p > 0.0 { ldexp(1.0 / p, shift) } else { f64::NAN };
    Ok(Trend {
        coefficients: vec![b0, b1, b2],
        power: Some(a),
        at: Box::new(move |t| Dd::new(at(t))),
        extra: json!({
            "intercept": finite(intercept),
            "asymptote": finite(asymptote),
            "rate": b2,
            "ceiling": p > 0.0,
        }),
    })
}

fn finite(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

pub fn trend_analysis(input: &TrendInput) -> Result<Value, EngineError> {
    let model = input.model.as_str();
    if !matches!(model, "linear" | "quadratic" | "exponential" | "scurve") {
        return Err(err("The model is linear, quadratic, exponential growth or an S-curve."));
    }
    if !(input.forecasts.is_finite() && input.forecasts >= 0.0 && input.forecasts.fract() == 0.0) {
        return Err(err("The number of forecasts is a whole number, 0 or more."));
    }
    let forecasts = input.forecasts as usize;
    if forecasts > MOST_FORECASTS {
        return Err(EngineError::new(format!("Ask for at most {MOST_FORECASTS} forecasts.")));
    }
    let mut values: Vec<Option<f64>> = input.values.iter().map(|v| v.filter(|x| x.is_finite())).collect();
    while values.last().is_some_and(Option::is_none) {
        values.pop();
    }
    if values.len() > MOST_VALUES {
        return Err(EngineError::new(format!("Trend analysis takes at most {MOST_VALUES} values.")));
    }
    let end = match input.origin {
        None => values.len(),
        Some(o) => {
            if !(o.is_finite() && o >= 1.0 && o.fract() == 0.0) || o as usize > values.len() {
                return Err(EngineError::new(format!("The forecast origin is a row from 1 to {}, the last value.", values.len())));
            }
            o as usize
        }
    };
    let used = &values[..end];
    let (ts, ys): (Vec<f64>, Vec<f64>) = used.iter().enumerate().filter_map(|(i, v)| v.map(|y| ((i + 1) as f64, y))).unzip();
    let need = fewest(model);
    if ys.len() < need {
        return Err(EngineError::new(format!("This model needs at least {need} values before the forecast origin.")));
    }
    if matches!(model, "exponential" | "scurve") && ys.iter().any(|&y| y <= 0.0) {
        return Err(err("Exponential growth and the S-curve need every value above 0."));
    }
    let trend = match model {
        "linear" => polynomial(&ts, &ys, 1)?,
        "quadratic" => polynomial(&ts, &ys, 2)?,
        "exponential" => exponential(&ts, &ys)?,
        _ => s_curve(&ts, &ys)?,
    };
    let trend_at: Vec<Dd> = (1..=end).map(|t| (trend.at)(t as f64)).collect();
    let fits: Vec<f64> = trend_at.iter().map(|d| d.to_f64()).collect();
    if fits.iter().any(|f| !f.is_finite()) {
        return Err(err("The fitted trend is too large to work with."));
    }
    let errors: Vec<Option<f64>> = used.iter().zip(&trend_at).map(|(v, f)| v.map(|y| (Dd::new(y) - *f).to_f64())).collect();
    let residuals: Vec<Value> = errors.iter().map(|e| e.map_or(Value::Null, |e| json!(e))).collect();
    let (mape, mad, msd) = accuracy(used, &errors);
    let periods: Vec<usize> = (end + 1..=end + forecasts).collect();
    let ahead: Vec<Value> = periods.iter().map(|&t| finite((trend.at)(t as f64).to_f64())).collect();
    let actual: Vec<Value> = periods.iter().map(|&t| values.get(t - 1).copied().flatten().map_or(Value::Null, |v| json!(v))).collect();
    let mut out = json!({
        "model": model,
        "coefficients": trend.coefficients,
        "power": trend.power,
        "length": end,
        "n": ys.len(),
        "missing": end - ys.len(),
        "values": used,
        "fits": fits,
        "residuals": residuals,
        "mape": mape,
        "mad": mad,
        "msd": msd,
        "forecastPeriods": periods,
        "forecasts": ahead,
        "actual": actual,
    });
    if let (Value::Object(map), Value::Object(extra)) = (&mut out, trend.extra) {
        map.extend(extra);
    }
    Ok(out)
}
