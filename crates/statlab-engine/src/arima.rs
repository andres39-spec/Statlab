//! ARIMA and Forecast with best ARIMA (P11, Stat › Time Series): a series modeled by its own past
//! values and past shocks, after differences that take out its drift and its seasons.
//!
//! The model, in Box and Jenkins's notation and signs (Box, Jenkins, Reinsel and Ljung, Time Series
//! Analysis, 5th ed., chapters 4 and 9), is
//!
//! ```text
//! φ(B)·Φ(Bˢ)·(wₜ − μ) = θ(B)·Θ(Bˢ)·aₜ,   wₜ = (1 − B)ᵈ(1 − Bˢ)ᴰyₜ,
//! ```
//!
//! with φ(B) = 1 − φ₁B − …, θ(B) = 1 − θ₁B − … and the seasonal polynomials alike: moving average
//! terms are subtracted, as common quality software prints them, so R's and statsmodels' have the
//! other sign. The constant is μ·φ(1)·Φ(1).
//!
//! - **Maximum likelihood** (the default): the exact Gaussian likelihood of the differenced series,
//!   made as large as it can be by `statlab-core`'s `arma.rs`: Newton's method on exact first and
//!   second derivatives, in the partial autocorrelations of each polynomial, so every point is a
//!   stationary and invertible model, from several starts, and finished in double-double arithmetic.
//!   Common quality software's ARIMA command minimizes the sum of squares alone instead, and its
//!   forecast with the best model takes the likelihood.
//! - **Least squares**: S = Σeₜ²/Vₜ alone, the unconditional sum of squares, whose limit common
//!   quality software's back-forecasts approach; S itself is exact here, so nothing hangs on how many
//!   periods are forecast back. S always falls as a moving average nears the unit circle, so the
//!   estimate is the lowest point inside; without one the fit is refused.
//! - The residuals are the one-step prediction errors divided by √Vₜ, their standard deviation
//!   beyond σ while the model still learns from the first values (Vₜ comes to 1), so S is their sum
//!   of squares; the fits are the predictions themselves.
//! - Standard errors come from the observed information, the second derivatives at the peak. A
//!   moving average root on the unit circle (θ or Θ exactly at its edge) is an estimate with no
//!   standard error; it is flagged, since it mostly means one difference too many.
//! - MS = S/(n − k) with k the coefficients, the constant among them; the log-likelihood takes σ² at
//!   its own best, S/n. AIC, AICc and BIC count σ² too and take the n values left after differences.
//! - Ljung and Box's Q (Biometrika 65, 1978) on the residuals at lags 12, 24, 36 and 48 has K − (p +
//!   q + P + Q) degrees of freedom, as Ljung and Box derive it; common quality software takes one off
//!   for the constant too.
//! - Forecasts are the best predictions given the values up to the origin, by the same filter,
//!   summed back through the differences; the limits are ±z·√MS·√(the prediction error's variance
//!   over σ²), exact for the series' length, with the model taken as known.
//! - Empty cells at the ends of the column are left out; a gap inside is refused, since a difference
//!   across it is not of evenly spaced readings.
//!
//! Forecast with best ARIMA fits every model within the limits given by maximum likelihood, each
//! started from the fits of the models one term smaller and from points of its own, so a larger
//! model never fits worse than one inside it (unless its best lies at the edge where its parts cancel,
//! which its row says), and keeps the one with the least AICc, AIC or BIC.

use std::cell::RefCell;
use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::arma::{Criterion, Effort, Fit, Found, Orders, Series, inverse_roots, path, polish, search, step_down};
use statlab_core::double_double::Dd;
use statlab_core::incomplete::gamma_inc;
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::scipy::t_upper_tail;

use crate::EngineError;
use crate::correlogram::{CorrelogramInput, autocorrelation, default_lags, partial_autocorrelation};

/// The most values a series may hold.
pub const MOST_VALUES: usize = 10_000;
/// The most autoregressive or moving average terms, and the most seasonal ones of each.
pub const MOST_TERMS: usize = 5;
pub const MOST_SEASONAL: usize = 3;
/// The most differences, plain and seasonal.
pub const MOST_DIFFERENCES: usize = 3;
pub const MOST_SEASONAL_DIFFERENCES: usize = 2;
/// The longest season.
pub const LONGEST_PERIOD: usize = 366;
/// The most periods forecast.
pub const MOST_FORECASTS: usize = 1000;
/// The most work one evaluation of the likelihood may take: values × (state + 8) × numbers carried
/// (the value, its slopes and its curvatures).
pub const MOST_WORK: usize = 20_000_000;
/// The most work of one evaluation in the search for the best model, and of one of every model.
pub const MOST_BEST_WORK: usize = 4_000_000;
pub const MOST_BEST_TOTAL: u64 = 120_000_000;
/// The work of all of Newton's steps past which one model's search tries no further start, and past
/// which the search for the best model shares fewer among its models: a few seconds. Only series of
/// thousands of values, or models of eight terms or more, reach it.
const SEARCH_WORK: u64 = 1_000_000_000;
const BEST_SEARCH_WORK: u64 = 10_000_000_000;

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn yes() -> bool {
    true
}

fn one() -> usize {
    1
}

fn ninety_five() -> f64 {
    0.95
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArimaInput {
    pub values: Vec<Option<f64>>,
    /// p, d and q.
    #[serde(default)]
    pub ar: usize,
    #[serde(default)]
    pub difference: usize,
    #[serde(default)]
    pub ma: usize,
    /// P, D and Q, with the length of the season.
    #[serde(default)]
    pub seasonal_ar: usize,
    #[serde(default)]
    pub seasonal_difference: usize,
    #[serde(default)]
    pub seasonal_ma: usize,
    #[serde(default = "one")]
    pub period: usize,
    #[serde(default = "yes")]
    pub constant: bool,
    /// "likelihood" (the default) or "leastSquares".
    #[serde(default)]
    pub method: Option<String>,
    /// Starting values for φ, Φ, θ, Θ in that order, if any.
    #[serde(default)]
    pub start: Option<Vec<f64>>,
    #[serde(default)]
    pub forecasts: usize,
    /// The last row the forecasts know, from 1; the last value if none.
    #[serde(default)]
    pub origin: Option<usize>,
    /// As a fraction (0.95).
    #[serde(default = "ninety_five")]
    pub confidence: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BestInput {
    pub values: Vec<Option<f64>>,
    pub difference: usize,
    #[serde(default)]
    pub seasonal_difference: usize,
    #[serde(default = "one")]
    pub period: usize,
    /// The most terms of each kind, and of all together.
    pub most_ar: usize,
    pub most_ma: usize,
    #[serde(default)]
    pub most_seasonal_ar: usize,
    #[serde(default)]
    pub most_seasonal_ma: usize,
    pub most_terms: usize,
    /// "with" (a constant in every model), "without" or "both".
    #[serde(default)]
    pub constant: Option<String>,
    /// "aicc" (the default), "aic" or "bic".
    #[serde(default)]
    pub criterion: Option<String>,
    #[serde(default)]
    pub forecasts: usize,
    #[serde(default)]
    pub origin: Option<usize>,
    #[serde(default = "ninety_five")]
    pub confidence: f64,
}

/// The series made ready: its values in units of 2^unit, and the differences.
struct Ready {
    /// The rows left out before the first value.
    first: usize,
    /// The values in the column's units, and over 2^unit.
    y: Vec<f64>,
    scaled: Vec<Dd>,
    /// w less its origin, over 2^(unit + inner).
    values: Vec<Dd>,
    origin: Dd,
    /// The power of two the working units of w are in.
    unit: i32,
    inner: i32,
    /// The differences' operator, 1 − Σ δₗBˡ.
    delta: Vec<(usize, f64)>,
    /// d + D·s, the values the differences take.
    lost: usize,
}

/// (1 − B)ᵈ(1 − Bˢ)ᴰ as 1 − Σ δₗBˡ.
fn operator(d: usize, seasonal: usize, period: usize) -> Vec<(usize, f64)> {
    let mut p = vec![1.0];
    for lag in std::iter::repeat_n(1, d).chain(std::iter::repeat_n(period, seasonal)) {
        let mut next = vec![0.0; p.len() + lag];
        for (i, c) in p.iter().enumerate() {
            next[i] += c;
            next[i + lag] -= c;
        }
        p = next;
    }
    p.iter().enumerate().skip(1).filter(|(_, c)| **c != 0.0).map(|(lag, c)| (lag, -c)).collect()
}

fn exponent(most: f64) -> i32 {
    if most > 0.0 && most.is_finite() { most.log2().floor() as i32 } else { 0 }
}

fn ready(values: &[Option<f64>], d: usize, seasonal: usize, period: usize, constant: bool) -> Result<Ready, EngineError> {
    if d > MOST_DIFFERENCES || seasonal > MOST_SEASONAL_DIFFERENCES {
        return Err(err(format!("Take at most {MOST_DIFFERENCES} differences and {MOST_SEASONAL_DIFFERENCES} seasonal ones.")));
    }
    let first = values.iter().position(Option::is_some);
    let last = values.iter().rposition(Option::is_some);
    let (Some(first), Some(last)) = (first, last) else { return Err(err("The series has no values.")) };
    let mut y = Vec::with_capacity(last + 1 - first);
    for (i, v) in values[first..=last].iter().enumerate() {
        match v {
            Some(v) if v.is_finite() => y.push(*v),
            _ => {
                return Err(err(format!(
                    "ARIMA needs a value in every row between the first and the last; row {} is empty. Fill the gap or shorten the series.",
                    first + i + 1
                )));
            }
        }
    }
    if y.len() > MOST_VALUES {
        return Err(err(format!("ARIMA takes at most {MOST_VALUES} values.")));
    }
    if y.len() == 1 {
        return Err(err("The series has a single value; a model needs more."));
    }
    let lost = d + seasonal * period;
    if y.len() < lost + 2 {
        return Err(err(format!("These differences use up {lost} values and the series has {}; take fewer differences.", y.len())));
    }
    // The largest value near 1, exactly; then the differences without rounding.
    let unit = exponent(y.iter().fold(0.0f64, |a, v| a.max(v.abs())));
    let scaled: Vec<Dd> = y.iter().map(|v| Dd::new(ldexp(*v, -unit))).collect();
    let delta = operator(d, seasonal, period);
    let w: Vec<Dd> = (lost..y.len()).map(|t| delta.iter().fold(scaled[t], |sum, (lag, c)| sum - scaled[t - lag].mul_f64(*c))).collect();
    // Without differences, and with a mean to take out, the values are taken from the first one.
    let origin = if lost == 0 && constant { w[0] } else { Dd::ZERO };
    let w: Vec<Dd> = w.iter().map(|v| *v - origin).collect();
    // Values that differ by no more than their own rounding are all the same.
    let middle = w[0];
    let spread = w.iter().fold(0.0f64, |a, v| a.max((*v - middle).to_f64().abs()));
    let terms: f64 = 1.0 + delta.iter().map(|(_, c)| c.abs()).sum::<f64>();
    if spread <= 2.0 * terms * f64::EPSILON {
        return Err(err(if lost == 0 {
            "Every value is the same, so there is no pattern to model."
        } else {
            "After the differences every value is the same, so nothing is left to model; take fewer differences."
        }));
    }
    let inner = exponent(w.iter().fold(0.0f64, |a, v| a.max(v.to_f64().abs())));
    let values = w.iter().map(|v| v.scale(-inner)).collect();
    Ok(Ready { first, y, scaled, values, origin: origin.scale(-inner), unit: unit + inner, inner, delta, lost })
}

/// What the numbers carried by one evaluation of the likelihood come to.
fn work(orders: &Orders, n: usize) -> usize {
    let k = orders.count();
    n * (orders.state() + 8) * (1 + k + k * (k + 1) / 2)
}

/// x in the column's units, None past what a double holds.
fn real(x: f64) -> Option<f64> {
    x.is_finite().then_some(x)
}

const KINDS: [&str; 4] = ["ar", "sar", "ma", "sma"];

/// The orders as asked, checked against the length of the series.
fn checked(orders: Orders, constant: bool, n: usize) -> Result<(), EngineError> {
    if orders.p > MOST_TERMS || orders.q > MOST_TERMS || orders.sp > MOST_SEASONAL || orders.sq > MOST_SEASONAL {
        return Err(err(format!("Ask for at most {MOST_TERMS} terms of each kind and {MOST_SEASONAL} seasonal ones.")));
    }
    let k = orders.count() + usize::from(constant);
    if n < k + 2 {
        return Err(err(format!("The model estimates {k} numbers and the differences leave {n} values; it needs at least {}.", k + 2)));
    }
    if orders.state() >= n {
        return Err(err(format!(
            "The model looks back {} periods and the differences leave {n} values; it needs more values than that.",
            orders.state()
        )));
    }
    Ok(())
}

fn whole_period(period: usize, seasonal: bool) -> Result<usize, EngineError> {
    if !seasonal {
        return Ok(1);
    }
    if !(2..=LONGEST_PERIOD).contains(&period) {
        return Err(err(format!("The length of the season must be a whole number from 2 to {LONGEST_PERIOD}.")));
    }
    Ok(period)
}

/// The values that may be filtered within a budget of work.
fn values(orders: &Orders, n: usize, budget: u64) -> u64 {
    budget * n as u64 / work(orders, n).max(1) as u64
}

/// How hard to look for the peak: as many starts as the work allows, between 4 and 40.
fn effort(orders: &Orders, n: usize, budget: usize) -> Effort {
    let starts = (budget / work(orders, n).max(1)).clamp(4, 40);
    Effort { points: 10 * starts, starts, work: values(orders, n, SEARCH_WORK) }
}

/// The fit in the shape of the result.
#[allow(clippy::too_many_arguments)]
fn report(
    ready: &Ready,
    series: &Series,
    fit: &Fit,
    found: &Found,
    d: (usize, usize),
    forecasts: usize,
    origin: Option<usize>,
    confidence: f64,
) -> Result<Value, EngineError> {
    let orders = fit.orders;
    let (n, k) = (series.len(), orders.count() + usize::from(series.constant));
    let df = (n - k) as f64;
    let unit = |x: f64| ldexp(x, ready.unit);
    let likelihood = fit.criterion == Criterion::Likelihood;

    // The estimates, in the order φ, Φ, θ, Θ, constant, mean.
    let mut rows: Vec<Vec<f64>> = fit.rows().to_vec();
    let mean_row = if series.constant { rows.pop() } else { None };
    let size = |row: &[f64]| row.iter().map(|x| x * x).sum::<f64>().sqrt();
    let two_sided = |t: f64| (2.0 * t_upper_tail(t.abs(), df)).min(1.0);
    let mut estimates = Vec::new();
    for (kind, block) in KINDS.iter().zip(orders.blocks()) {
        for i in 0..block.len {
            let (value, row) = (fit.coefficients[block.start + i], &rows[block.start + i]);
            // A polynomial with every partial at the edge is fixed there; so is a coefficient whose
            // derivatives in the free ones all vanish.
            let se = size(row);
            let known = se > 0.0;
            let t = value / se;
            estimates.push(json!({
                "kind": kind,
                "lag": block.step * (i + 1),
                "estimate": value,
                "se": known.then_some(se),
                "t": known.then_some(t),
                "p": known.then(|| two_sided(t)),
            }));
        }
    }
    if let Some(mean_row) = &mean_row {
        let (constant, row) = fit.constant(ready.origin.to_f64());
        let se = size(&row);
        let t = constant / se;
        estimates.push(json!({
            "kind": "constant", "lag": 0, "estimate": real(unit(constant)), "se": real(unit(se)), "t": t, "p": two_sided(t),
        }));
        rows.push(row);
        let mean = (ready.origin + Dd::new(fit.mean)).to_f64();
        estimates.push(json!({ "kind": "mean", "lag": 0, "estimate": real(unit(mean)), "se": real(unit(size(mean_row))) }));
    }
    let correlations: Vec<Vec<Option<f64>>> = rows
        .iter()
        .enumerate()
        .map(|(i, a)| {
            rows[..i]
                .iter()
                .map(|b| {
                    let (x, y) = (size(a), size(b));
                    (x > 0.0 && y > 0.0).then(|| (a.iter().zip(b).map(|(a, b)| a / x * (b / y)).sum::<f64>()).clamp(-1.0, 1.0))
                })
                .collect()
        })
        .collect();

    // The likelihood, in the column's units, and what weighs it against the number of terms.
    let count = n as f64;
    let minus_two = fit.minus_two_log_likelihood(n) + 2.0 * count * f64::from(ready.unit) * std::f64::consts::LN_2;
    let numbers = (k + 1) as f64;
    let aic = minus_two + 2.0 * numbers;
    let aicc = (count - numbers - 1.0 > 0.0).then(|| aic + 2.0 * numbers * (numbers + 1.0) / (count - numbers - 1.0));
    let bic = minus_two + numbers * count.ln();
    let ss = ldexp(fit.ss, 2 * ready.unit);
    let ms = ldexp(fit.ss / df, 2 * ready.unit);

    // The way through the series: predictions, and residuals of one spread.
    let way = path(&orders, series, &fit.partials, fit.mean).ok_or_else(broken)?;
    let mut fits: Vec<Option<f64>> = vec![None; ready.lost];
    let mut residuals: Vec<Option<f64>> = vec![None; ready.lost];
    for (i, (e, v)) in way.errors.iter().zip(&way.variances).enumerate() {
        let y = ready.scaled[ready.lost + i];
        fits.push(real(ldexp((y - e.scale(ready.inner)).to_f64(), ready.unit - ready.inner)));
        residuals.push(real(unit(e.to_f64() / v.sqrt())));
    }
    let bare: Vec<Option<f64>> = way.errors.iter().zip(&way.variances).map(|(e, v)| Some(e.to_f64() / v.sqrt())).collect();
    let lags = default_lags(n);
    let look = |lags: usize| CorrelogramInput { values: bare.clone(), lags: Some(lags as f64), difference: 0.0 };
    let acf = autocorrelation(&look(lags)).map_or(Value::Null, |v| v["rows"].clone());
    let pacf = partial_autocorrelation(&look(lags)).map_or(Value::Null, |v| json!({ "limit": v["limit"], "rows": v["rows"] }));
    let checks = ljung_box(&bare, orders.count());

    // The roots: how near each polynomial's largest inverse root is to the unit circle, and how
    // near an autoregressive one is to a moving average one, where the two would cancel.
    let roots: Vec<Vec<(f64, f64)>> = orders.blocks().iter().map(|b| inverse_roots(&fit.coefficients[b.start..b.start + b.len])).collect();
    let largest = |b: usize| roots[b].first().map(|r| r.0.hypot(r.1));
    let apart = |a: usize, b: usize| {
        roots[a]
            .iter()
            .flat_map(|x| roots[b].iter().map(move |y| (x.0 - y.0).hypot(x.1 - y.1)))
            .fold(None, |least: Option<f64>, d| Some(least.map_or(d, |l| l.min(d))))
    };
    let held: Vec<&str> =
        KINDS.iter().zip(orders.blocks()).filter(|(_, b)| fit.free[b.start..b.start + b.len].contains(&false)).map(|(k, _)| *k).collect();

    // Peaks elsewhere: beside the unit circle the likelihood is flat, so two places a hair apart there
    // are one.
    let others: Vec<f64> =
        found.points.iter().filter(|p| p.partials.iter().zip(&fit.partials).any(|(a, b)| (a - b).abs() > 1e-3)).map(|p| p.f).collect();

    // The forecasts.
    let from = origin.unwrap_or(ready.first + ready.y.len());
    let (least, most) = (ready.first + ready.lost + 1, ready.first + ready.y.len());
    if !(least..=most).contains(&from) {
        return Err(err(format!("The forecasts can start from row {least} to row {most}.")));
    }
    let z = normal_inv_cdf(1.0 - (1.0 - confidence) / 2.0);
    let mut out = Vec::new();
    if forecasts > 0 {
        let known = from - ready.first;
        let part;
        let way = if known == ready.y.len() {
            &way
        } else {
            let own = Series::new(series.values[..known - ready.lost].to_vec(), series.constant);
            part = path(&orders, &own, &fit.partials, fit.mean).ok_or_else(broken)?;
            &part
        };
        let mean = ready.origin + Dd::new(fit.mean);
        let variances = way.error_variances(forecasts, &ready.delta);
        let mut past: Vec<Dd> = ready.scaled[known - ready.lost..known].to_vec();
        let root = (fit.ss / df).sqrt();
        for (h, (w, v)) in way.predictions(forecasts).iter().zip(&variances).enumerate() {
            let w = (*w + mean).scale(ready.inner);
            let y = ready.delta.iter().fold(w, |sum, (lag, c)| sum + past[past.len() - lag].mul_f64(*c));
            past.push(y);
            let (y, se) = (ldexp(y.to_f64(), ready.unit - ready.inner), unit(root * v.sqrt()));
            out.push(json!({
                "period": from + h + 1, "forecast": real(y), "se": real(se), "lower": real(y - z * se), "upper": real(y + z * se),
            }));
        }
    }

    Ok(json!({
        "n": ready.y.len(),
        "first": ready.first,
        "used": n,
        "ar": orders.p, "difference": d.0, "ma": orders.q,
        "seasonalAr": orders.sp, "seasonalDifference": d.1, "seasonalMa": orders.sq,
        "period": orders.period,
        "constant": series.constant,
        "method": if likelihood { "likelihood" } else { "leastSquares" },
        "estimates": estimates,
        "correlations": correlations,
        "ss": real(ss), "df": n - k, "ms": real(ms), "sigma": real(unit((fit.ss / df).sqrt())),
        "variance": likelihood.then(|| real(ldexp(fit.ss / count, 2 * ready.unit))).flatten(),
        "logLikelihood": likelihood.then_some(-0.5 * minus_two),
        "aic": likelihood.then_some(aic), "aicc": if likelihood { aicc } else { None }, "bic": likelihood.then_some(bic),
        "ljungBox": checks,
        "acf": acf, "pacf": pacf,
        "fits": fits, "residuals": residuals,
        "roots": { "ar": largest(0), "sar": largest(1), "ma": largest(2), "sma": largest(3) },
        "apart": { "plain": apart(0, 2), "seasonal": apart(1, 3) },
        "held": held,
        "peaks": 1 + others.len(),
        // How much lower another peak stands, in units of the log-likelihood.
        "rival": others.first().filter(|_| likelihood).map(|f| (f - fit.f) / 2.0),
        // Whether the criterion is better still toward the edge, where parts of the model cancel.
        "edge": found.ran.is_some_and(|f| f < fit.f - 1e-6),
        "origin": from, "confidence": confidence, "z": z,
        "forecasts": out,
    }))
}

fn broken() -> EngineError {
    err("The model's own arithmetic ran past what a computer can hold; check the data.")
}

/// Ljung and Box's Q at 12, 24, 36 and 48 lags, where the series is longer.
fn ljung_box(residuals: &[Option<f64>], terms: usize) -> Vec<Value> {
    let n = residuals.len();
    let x: Vec<f64> = residuals.iter().map(|x| x.unwrap_or(0.0)).collect();
    let mean = statlab_core::fsum(x.iter().copied()) / n as f64;
    let d: Vec<f64> = x.iter().map(|x| x - mean).collect();
    let total = statlab_core::fsum(d.iter().map(|x| x * x));
    let mut sum = 0.0;
    let mut out = Vec::new();
    for lag in 1..=48.min(n - 1) {
        let r = statlab_core::fsum(d[lag..].iter().zip(&d).map(|(a, b)| a * b)) / total;
        sum += r * r / (n - lag) as f64;
        if lag % 12 == 0 && lag > terms {
            let q = n as f64 * (n as f64 + 2.0) * sum;
            let df = lag - terms;
            out.push(json!({ "lag": lag, "q": q, "df": df, "p": gamma_inc(df as f64 / 2.0, q / 2.0, true) }));
        }
    }
    out
}

fn level(confidence: f64) -> Result<(), EngineError> {
    if confidence > 0.0 && confidence < 1.0 { Ok(()) } else { Err(err("The confidence level must lie between 0 and 100%.")) }
}

fn few_forecasts(forecasts: usize) -> Result<(), EngineError> {
    if forecasts > MOST_FORECASTS { Err(err(format!("Ask for at most {MOST_FORECASTS} forecasts."))) } else { Ok(()) }
}

/// The best place the search found that Newton's last steps confirm, moved to the front.
fn settle(orders: &Orders, series: &Series, criterion: Criterion, found: &mut Found) -> Option<Fit> {
    while let Some(point) = found.points.first() {
        if let Some(fit) = polish(orders, series, criterion, point) {
            return Some(fit);
        }
        found.points.remove(0);
    }
    None
}

pub fn arima(input: &ArimaInput) -> Result<Value, EngineError> {
    level(input.confidence)?;
    few_forecasts(input.forecasts)?;
    let seasonal = input.seasonal_ar + input.seasonal_difference + input.seasonal_ma > 0;
    let period = whole_period(input.period, seasonal)?;
    let orders = Orders { p: input.ar, sp: input.seasonal_ar, q: input.ma, sq: input.seasonal_ma, period };
    let criterion = match input.method.as_deref() {
        None | Some("likelihood") => Criterion::Likelihood,
        Some("leastSquares") => Criterion::LeastSquares,
        Some(_) => return Err(err("The method is maximum likelihood or least squares.")),
    };
    let ready = ready(&input.values, input.difference, input.seasonal_difference, period, input.constant)?;
    let n = ready.values.len();
    checked(orders, input.constant, n)?;
    if work(&orders, n) > MOST_WORK {
        return Err(err("This model is too large for a series this long; ask for fewer terms, a shorter season or fewer values."));
    }
    let mut given = Vec::new();
    if let Some(start) = &input.start {
        if start.len() != orders.count() {
            return Err(err(format!("Give {} starting values, one for each term, or none.", orders.count())));
        }
        let partials: Option<Vec<Vec<f64>>> = orders.blocks().iter().map(|b| step_down(&start[b.start..b.start + b.len])).collect();
        let Some(partials) = partials else {
            return Err(err(
                "These starting values describe a series that would grow without end (a root on or inside the unit circle); give smaller ones or none.",
            ));
        };
        given.push(partials.concat());
    }
    let series = Series::new(ready.values.clone(), input.constant);
    // Smaller models' fits give starts of their own; each is fitted once.
    let known: RefCell<HashMap<Terms, Vec<Vec<f64>>>> = RefCell::new(HashMap::new());
    let bases = |o: &Orders| -> Vec<Vec<f64>> {
        let key = (o.p, o.sp, o.q, o.sq);
        if let Some(points) = known.borrow().get(&key) {
            return points.clone();
        }
        let found =
            search(o, &series, criterion, &[], &|_| Vec::new(), Effort { points: 60, starts: 4, work: values(o, n, SEARCH_WORK / 8) });
        let points: Vec<Vec<f64>> = found.points.into_iter().take(1).map(|p| p.partials).collect();
        known.borrow_mut().insert(key, points.clone());
        points
    };
    let mut found = search(&orders, &series, criterion, &given, &bases, effort(&orders, n, 20_000_000));
    let Some(fit) = settle(&orders, &series, criterion, &mut found) else {
        return Err(err(if criterion == Criterion::Likelihood {
            "No model of these orders fits best: the fit goes on improving as an autoregressive and a moving average part grow alike and cancel. Ask for fewer terms or fewer differences."
        } else {
            "The sum of squares has no lowest point for these orders: it goes on falling to the edge where the model breaks down, often after one difference too many. Use maximum likelihood, or ask for fewer terms or differences."
        }));
    };
    report(&ready, &series, &fit, &found, (input.difference, input.seasonal_difference), input.forecasts, input.origin, input.confidence)
}

/// p, P, q and Q.
type Terms = (usize, usize, usize, usize);

/// One model of the search: its orders with or without the constant, and what came of it.
struct Tried {
    orders: Orders,
    constant: bool,
    fitted: Option<(Fit, Found)>,
}

pub fn best_arima(input: &BestInput) -> Result<Value, EngineError> {
    level(input.confidence)?;
    few_forecasts(input.forecasts)?;
    let seasonal = input.most_seasonal_ar + input.seasonal_difference + input.most_seasonal_ma > 0;
    let period = whole_period(input.period, seasonal)?;
    if input.most_ar > MOST_TERMS
        || input.most_ma > MOST_TERMS
        || input.most_seasonal_ar > MOST_SEASONAL
        || input.most_seasonal_ma > MOST_SEASONAL
    {
        return Err(err(format!("Ask for at most {MOST_TERMS} terms of each kind and {MOST_SEASONAL} seasonal ones.")));
    }
    let criterion = input.criterion.as_deref().unwrap_or("aicc");
    if !["aicc", "aic", "bic"].contains(&criterion) {
        return Err(err("The criterion is AICc, AIC or BIC."));
    }
    // A constant in a series differenced twice is a curve that bends forever: never offered.
    let twice = input.difference + input.seasonal_difference >= 2;
    let constants: &[bool] = match input.constant.as_deref() {
        _ if twice => &[false],
        None | Some("with") => &[true],
        Some("without") => &[false],
        Some("both") => &[false, true],
        Some(_) => return Err(err("The models have a constant, none, or both are tried.")),
    };
    let make = |constant: bool| ready(&input.values, input.difference, input.seasonal_difference, period, constant);
    let bare = make(false)?;
    let n = bare.values.len();
    let mut models: Vec<Orders> = Vec::new();
    for p in 0..=input.most_ar {
        for q in 0..=input.most_ma {
            for sp in 0..=input.most_seasonal_ar {
                for sq in 0..=input.most_seasonal_ma {
                    if p + q + sp + sq <= input.most_terms {
                        models.push(Orders { p, sp, q, sq, period });
                    }
                }
            }
        }
    }
    // Smaller models first, so each larger one starts from their fits.
    models.sort_by_key(|o| (o.count(), o.sp + o.sq, o.p + o.sp));
    let total = models.iter().map(|o| work(o, n) as u64).sum::<u64>() * constants.len() as u64;
    if total > MOST_BEST_TOTAL || models.iter().any(|o| work(o, n) > MOST_BEST_WORK) {
        return Err(err("The search covers too many large models for a series this long; lower the limits, or fit one model with ARIMA."));
    }
    // Each model may filter as many values as share the budget evenly, 50 times the series or more.
    let share = (BEST_SEARCH_WORK * n as u64 / total.max(1)).max(50 * n as u64);
    let mut tried: Vec<Tried> = Vec::new();
    for &constant in constants {
        let series = Series::new(make(constant)?.values, constant);
        let mut known: HashMap<Terms, Vec<f64>> = HashMap::new();
        for orders in &models {
            if checked(*orders, constant, n).is_err() {
                continue;
            }
            let bases = |o: &Orders| known.get(&(o.p, o.sp, o.q, o.sq)).cloned().into_iter().collect();
            let effort = Effort { points: 80, starts: 10, work: share };
            let mut found = search(orders, &series, Criterion::Likelihood, &[], &bases, effort);
            let fitted = settle(orders, &series, Criterion::Likelihood, &mut found);
            if let Some(fit) = &fitted {
                known.insert((orders.p, orders.sp, orders.q, orders.sq), fit.partials.clone());
            }
            tried.push(Tried { orders: *orders, constant, fitted: fitted.map(|fit| (fit, found)) });
        }
    }
    let count = n as f64;
    let with = make(true)?;
    let weigh = |t: &Tried| -> Option<(f64, f64, f64, Option<f64>, f64)> {
        let (fit, _) = t.fitted.as_ref()?;
        let unit = if t.constant { with.unit } else { bare.unit };
        let minus_two = fit.minus_two_log_likelihood(n) + 2.0 * count * f64::from(unit) * std::f64::consts::LN_2;
        let numbers = (t.orders.count() + usize::from(t.constant) + 1) as f64;
        let aic = minus_two + 2.0 * numbers;
        let aicc = (count - numbers - 1.0 > 0.0).then(|| aic + 2.0 * numbers * (numbers + 1.0) / (count - numbers - 1.0));
        Some((minus_two, numbers, aic, aicc, minus_two + numbers * count.ln()))
    };
    let mut best: Option<(f64, f64, usize)> = None;
    let mut rows = Vec::new();
    for (i, t) in tried.iter().enumerate() {
        let weighed = weigh(t);
        rows.push(json!({
            "ar": t.orders.p, "ma": t.orders.q, "seasonalAr": t.orders.sp, "seasonalMa": t.orders.sq, "constant": t.constant,
            "logLikelihood": weighed.map(|w| -0.5 * w.0),
            "aicc": weighed.and_then(|w| w.3), "aic": weighed.map(|w| w.2), "bic": weighed.map(|w| w.4),
            "held": t.fitted.as_ref().is_some_and(|(fit, _)| fit.free.contains(&false)),
            "edge": t.fitted.as_ref().is_some_and(|(fit, found)| found.ran.is_some_and(|f| f < fit.f - 1e-6)),
        }));
        let Some((_, numbers, aic, aicc, bic)) = weighed else { continue };
        let Some(value) = (match criterion {
            "aic" => Some(aic),
            "bic" => Some(bic),
            _ => aicc,
        }) else {
            continue;
        };
        // The least; between two as good to the last digits, the smaller.
        let better = best.is_none_or(|(least, k, _)| value < least - 1e-9 || (value < least + 1e-9 && numbers < k));
        if better {
            best = Some((value, numbers, i));
        }
    }
    let Some((_, _, at)) = best else {
        return Err(err(format!(
            "None of the models could be fitted to the {n} values the differences leave; use a longer series or fewer differences."
        )));
    };
    let chosen = &tried[at];
    let Some((fit, found)) = &chosen.fitted else { return Err(broken()) };
    let ready = if chosen.constant { with } else { bare };
    let series = Series::new(ready.values.clone(), chosen.constant);
    let mut result = report(
        &ready,
        &series,
        fit,
        found,
        (input.difference, input.seasonal_difference),
        input.forecasts,
        input.origin,
        input.confidence,
    )?;
    result["criterion"] = json!(criterion);
    result["models"] = json!(rows);
    result["best"] = json!(at);
    Ok(result)
}
