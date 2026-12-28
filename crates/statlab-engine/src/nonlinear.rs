//! Stat › Regression › Nonlinear regression (P11): a curve y = f(x, θ), one of `statlab-core`'s
//! catalog or the user's own formula, fitted by least squares (`statlab_core::curve_fit`), with
//! what common quality software's help describes for it:
//!
//! - The estimates θ̂ that leave the least Σ(yᵢ − f(xᵢ, θ))², by Gauss and Newton's method or
//!   Levenberg and Marquardt's from the starting values, finished by Newton's method with exact
//!   derivatives in double-double, so that they are the least squares to the last digits and not
//!   where a rule stopped. A point that is not a minimum, or that runs off without settling, is
//!   refused.
//! - S = √(SSE/(n − p)), p the parameters that are not locked, and each standard error
//!   S·√[(JᵀJ)⁻¹]ₖₖ, J the derivatives of the fits at θ̂; the correlations of the estimates.
//! - Each parameter's profile likelihood interval (Bates and Watts, Nonlinear Regression Analysis
//!   and Its Applications, 1988, chapter 6): the values of θₖ that raise the least sum of
//!   squares by no more than t²·S², t = t(1 − α/2, n − p), the other parameters fitted anew at
//!   each; an end is missing where the sum of squares never rises that far. Beside it Wald's,
//!   θ̂ₖ ± t·SE.
//! - With repeated settings, the lack of fit against the pure error.
//! - The curve's confidence band ŷ ± t·S·√h and prediction band ŷ ± t·S·√(1 + h), with h =
//!   v₀ᵀ(JᵀJ)⁻¹v₀ and v₀ the derivatives there, at 101 points along one predictor and at the rows
//!   to predict; and each observation's residual, leverage and standardized residual, unusual
//!   beyond ±2 or past a leverage of 3p/n.
//!
//! Starting values the caller found from the data (`others`) are tried too: when a start was left
//! to StatLab (`best`), the least sum of squares of all is the fit; else the fit is the one the
//! user's own start leads to, and a lower sum of squares found elsewhere is reported beside it.
//! The Show-code Python (statlab-report's `scripts/nonlinear.rs`) runs the same searches in NumPy;
//! `crates/statlab-core/tests/curve_fit.rs` holds the least squares to all 27 of NIST's certified
//! sets and scripts/references/nonlinearRegression.py the rest to mpmath.

use serde::{Deserialize, Serialize};
use statlab_core::curve_fit::{Algorithm, CurveFit, CurveProblem, DAMPING, FitProblem, Route};
use statlab_core::double_double::Dd;
use statlab_core::elementary::as_written;
use statlab_core::expression::Formula;
use statlab_core::least_squares::least_squares;
use statlab_core::scipy::t_quantile;

use crate::EngineError;
use crate::anova::f_sf;

/// Points along the fitted curve and its bands.
pub const CURVE_POINTS: usize = 101;
/// The most rows to predict and other starting points one fit takes.
pub const MOST_PREDICTED: usize = 1000;
const MOST_STARTS: usize = 8;
/// How much lower another sum of squares must be to be another minimum and not the same one.
const LOWER: f64 = 1e-6;
/// A leverage this close to 1 is 1: its observation fixes the fit there.
const LEVERAGE_ONE: f64 = 1e-12;
/// Values past this size, or a response all below its inverse, have squares outside the doubles.
const LARGEST: f64 = 1e150;
const SMALLEST: f64 = 1e-140;

/// One parameter of the curve: its starting value and what is asked of it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ParameterInput {
    pub name: String,
    pub start: f64,
    /// The least and largest values it may take, if any.
    #[serde(default)]
    pub lower: Option<f64>,
    #[serde(default)]
    pub upper: Option<f64>,
    /// Kept at its starting value.
    #[serde(default)]
    pub locked: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NonlinearInput {
    /// The curve, in the predictors' and the parameters' names.
    pub formula: String,
    /// The names each predictor goes by in the formula.
    pub predictors: Vec<Vec<String>>,
    /// Each predictor's values, a column each.
    pub x: Vec<Vec<f64>>,
    pub y: Vec<f64>,
    /// Each observation's row in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
    pub parameters: Vec<ParameterInput>,
    /// Other points to start from, in the order of `parameters`.
    #[serde(default)]
    pub others: Vec<Vec<f64>>,
    /// Take the least sum of squares of all the starting points, not the first one's.
    #[serde(default)]
    pub best: bool,
    /// "gauss-newton" or "levenberg-marquardt".
    pub algorithm: String,
    pub confidence: f64,
    /// Rows of the predictors to predict the response at.
    #[serde(default)]
    pub predict: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParameterOutput {
    pub name: String,
    pub start: f64,
    pub estimate: f64,
    pub se: Option<f64>,
    /// The profile likelihood interval; an end the sum of squares never reaches is missing.
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub wald_lower: Option<f64>,
    pub wald_upper: Option<f64>,
    pub locked: bool,
    /// −1 at its least allowed value, 1 at its largest, else 0.
    pub at_limit: i8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorLine {
    pub df: f64,
    pub ss: f64,
    pub ms: f64,
    pub f: Option<f64>,
    pub p: Option<f64>,
}

/// The curve at a row of the predictors, with its confidence and prediction intervals.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveAt {
    pub x: Vec<f64>,
    pub fit: Option<f64>,
    pub se_fit: Option<f64>,
    pub ci_lower: Option<f64>,
    pub ci_upper: Option<f64>,
    pub pi_lower: Option<f64>,
    pub pi_upper: Option<f64>,
    /// Outside the range of a predictor in the data.
    pub extrapolated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnusualRow {
    pub row: usize,
    pub y: f64,
    pub fit: f64,
    pub residual: f64,
    pub standardized: Option<f64>,
    pub large_residual: bool,
    pub unusual_x: bool,
}

/// A lower sum of squares the search found from another starting point.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Elsewhere {
    pub sse: f64,
    pub parameters: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NonlinearOutput {
    pub n: usize,
    pub confidence: f64,
    pub t_value: f64,
    pub parameters: Vec<ParameterOutput>,
    /// The correlations of the estimates that are free, by their places in `parameters`.
    pub free: Vec<usize>,
    pub correlations: Vec<Vec<f64>>,
    /// The algorithm that reached the fit, and from where: "start" the starting values by the
    /// algorithm asked for, "other" by the other one, "linear" with the parameters that enter
    /// linearly fitted at each step, "own" StatLab's own starting values.
    pub algorithm: String,
    pub route: String,
    pub iterations: usize,
    pub sse: f64,
    pub df_error: f64,
    pub mse: f64,
    pub s: f64,
    /// The residual standard deviation of the straight line through the same data, for one
    /// predictor.
    pub line_s: Option<f64>,
    pub lack_of_fit: Option<ErrorLine>,
    pub pure_error: Option<ErrorLine>,
    pub curve: Vec<CurveAt>,
    pub predictions: Vec<CurveAt>,
    pub fits: Vec<f64>,
    pub residuals: Vec<f64>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<f64>,
    pub unusual: Vec<UnusualRow>,
    pub elsewhere: Option<Elsewhere>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn algorithm_of(name: &str) -> Option<Algorithm> {
    match name {
        "gauss-newton" => Some(Algorithm::GaussNewton),
        "levenberg-marquardt" => Some(Algorithm::LevenbergMarquardt),
        _ => None,
    }
}

/// Whether two sums of squares are of two minima, the first the lower.
fn lower(a: f64, b: f64) -> bool {
    a < b * (1.0 - LOWER)
}

pub fn nonlinear(input: &NonlinearInput) -> Result<NonlinearOutput, EngineError> {
    let n = input.y.len();
    let formula = Formula::parse(&input.formula).map_err(|_| EngineError::new("The curve's formula could not be read."))?;
    let expression = formula.bind(&input.predictors);
    let p = expression.parameters.len();
    if input.x.len() != input.predictors.len() || input.x.iter().any(|x| x.len() != n) || (!input.rows.is_empty() && input.rows.len() != n)
    {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    let same = input.parameters.len() == p && input.parameters.iter().zip(&expression.parameters).all(|(own, name)| own.name == *name);
    if p == 0 || !same || input.others.len() > MOST_STARTS || input.others.iter().any(|point| point.len() != p) {
        return Err(EngineError::new("Give a starting value for each parameter of the curve's formula."));
    }
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 100 percent."));
    }
    let algorithm =
        algorithm_of(&input.algorithm).ok_or_else(|| EngineError::new("The method must be Gauss-Newton or Levenberg-Marquardt."))?;
    if input.predict.len() > MOST_PREDICTED || input.predict.iter().any(|row| row.len() != input.x.len()) {
        return Err(EngineError::new(format!("A nonlinear regression predicts at most {MOST_PREDICTED} rows.")));
    }
    let numbers = input.x.iter().flatten().chain(&input.y).chain(input.predict.iter().flatten()).chain(input.others.iter().flatten());
    if numbers.into_iter().any(|v| !v.is_finite()) || input.parameters.iter().any(|own| !own.start.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    let largest = |values: &[f64]| values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if input.y.iter().all(|&v| v == input.y[0]) {
        return Err(EngineError::new("The response is the same in every row: there is no curve to fit."));
    }
    if input.x.iter().chain([&input.y]).any(|own| largest(own) > LARGEST) || largest(&input.y) < SMALLEST {
        return Err(EngineError::new("The values are too large or too small to fit a curve to: record them in other units."));
    }
    for own in &input.parameters {
        let (low, high) = (own.lower.unwrap_or(f64::NEG_INFINITY), own.upper.unwrap_or(f64::INFINITY));
        if low.is_nan() || high.is_nan() || low >= high || (own.locked && !(low..=high).contains(&own.start)) {
            return Err(EngineError::new(format!("The limits of {} leave it no value: its least must lie below its largest.", own.name)));
        }
    }
    let count = input.parameters.iter().filter(|own| !own.locked).count();
    if count == 0 {
        return Err(EngineError::new("Every parameter is locked: leave at least one free to be fitted."));
    }
    if n <= count {
        return Err(EngineError::new(format!("A curve with {count} parameters to fit needs at least {} rows.", count + 1)));
    }

    let rows: Vec<Vec<f64>> = (0..n).map(|i| input.x.iter().map(|x| x[i]).collect()).collect();
    let mut problem = CurveProblem::new(&expression, &rows, &input.y);
    for (k, own) in input.parameters.iter().enumerate() {
        problem.lower[k] = if own.locked { own.start } else { own.lower.unwrap_or(f64::NEG_INFINITY) };
        problem.upper[k] = if own.locked { own.start } else { own.upper.unwrap_or(f64::INFINITY) };
    }
    let start: Vec<f64> = input.parameters.iter().map(|own| own.start).collect();
    let (mut fit, iterations, mut route) = problem.fit(&start, algorithm, &input.others).map_err(|why| {
        EngineError::new(match why {
            FitProblem::Undefined => {
                "The curve has no value in at least one row at its starting values: check the formula, or give other starting values.".to_owned()
            }
            FitProblem::Aliased(own) => format!(
                "The data cannot tell these parameters apart: {}. Lock one of them, or use a simpler curve.",
                own.iter().map(|&k| expression.parameters[k].as_str()).collect::<Vec<_>>().join(", ")
            ),
            FitProblem::Unsettled => {
                "The search did not settle on a least sum of squares: the data may show too little of this curve. Give other starting values, lock or limit a parameter, or use a simpler curve.".to_owned()
            }
        })
    })?;

    // The other starting points: a lower sum of squares is taken, or told.
    let mut elsewhere: Option<CurveFit> = None;
    let linear = expression.linear_parameters();
    let some = linear.iter().any(|&own| own).then_some(&linear[..]);
    for point in &input.others {
        let least = elsewhere.as_ref().map_or(fit.sse, |own| own.sse);
        let Some(end) = problem.search_all(point, Algorithm::LevenbergMarquardt, some, DAMPING, 200) else { continue };
        if lower(end.sse, least)
            && let Ok(found) = problem.finish(&end.parameters)
            && lower(found.sse, least)
        {
            elsewhere = Some(found);
        }
    }
    if input.best
        && let Some(found) = elsewhere.take()
    {
        fit = found;
        route = Route::Own;
    }

    // The error, on the parameters that are not locked: one at a limit was chosen by the data too.
    let df = (n - count) as f64;
    let sse = fit.sse;
    let mse = sse / df;
    let s = mse.sqrt();
    let t = -t_quantile((1.0 - input.confidence) / 2.0, df);
    let inverse = fit.linear.inverse();
    let place = |k: usize| fit.free.iter().position(|&own| own == k);
    let rise = t * t * mse;
    let parameters = input
        .parameters
        .iter()
        .enumerate()
        .map(|(k, own)| {
            let estimate = fit.parameters[k];
            let se = place(k).and_then(|i| finite(s * inverse[i][i].sqrt()));
            let end = |side: f64| {
                if se == Some(0.0) { Some(estimate) } else { se.and_then(|_| problem.profile_limit(&fit, k, side, rise)).and_then(finite) }
            };
            ParameterOutput {
                name: own.name.clone(),
                start: own.start,
                estimate,
                se,
                lower: end(-1.0),
                upper: end(1.0),
                wald_lower: se.and_then(|se| finite(estimate - t * se)),
                wald_upper: se.and_then(|se| finite(estimate + t * se)),
                locked: own.locked,
                at_limit: if own.locked { 0 } else { fit.at_limit[k] },
            }
        })
        .collect();
    let correlations = (0..fit.free.len())
        .map(|i| {
            (0..fit.free.len())
                .map(|j| if i == j { 1.0 } else { (inverse[i][j] / (inverse[i][i].sqrt() * inverse[j][j].sqrt())).clamp(-1.0, 1.0) })
                .collect()
        })
        .collect();

    // The lack of fit against the repeated settings.
    let (lack_of_fit, pure_error) = replicates(&rows, &input.y, &fit, count, df);

    // The curve with its bands, and the predictions.
    let ranges: Vec<(f64, f64)> =
        input.x.iter().map(|x| x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)))).collect();
    let at = |row: Vec<f64>| -> CurveAt {
        let extrapolated = row.iter().zip(&ranges).any(|(v, (low, high))| v < low || v > high);
        let Some((value, h)) = problem.predict(&fit, &row) else {
            let none = None;
            return CurveAt {
                x: row,
                fit: none,
                se_fit: none,
                ci_lower: none,
                ci_upper: none,
                pi_lower: none,
                pi_upper: none,
                extrapolated,
            };
        };
        let (se_fit, wide) = (s * h.sqrt(), s * (1.0 + h).sqrt());
        CurveAt {
            x: row,
            fit: finite(value),
            se_fit: finite(se_fit),
            ci_lower: finite(value - t * se_fit),
            ci_upper: finite(value + t * se_fit),
            pi_lower: finite(value - t * wide),
            pi_upper: finite(value + t * wide),
            extrapolated,
        }
    };
    let (mut curve, mut line_s) = (Vec::new(), None);
    if let [(low, high)] = ranges[..]
        && low < high
    {
        let last = (CURVE_POINTS - 1) as f64;
        curve = (0..CURVE_POINTS).map(|k| at(vec![low * (1.0 - k as f64 / last) + high * (k as f64 / last)])).collect();
        if n > 2 {
            // From the first response, so that values a billion off keep the digits that differ.
            let y: Vec<f64> = input.y.iter().map(|&v| (as_written(v) - as_written(input.y[0])).to_f64()).collect();
            let columns = vec![vec![Dd::ONE; n], input.x[0].iter().map(|&v| as_written(v) - as_written(low)).collect()];
            line_s = finite((least_squares(&columns, &y, None).sse / (n - 2) as f64).sqrt());
        }
    }
    let predictions = input.predict.iter().map(|row| at(row.clone())).collect();

    // Each observation's residual, and the unusual ones.
    let leverage = fit.linear.leverage.clone();
    let high = (3.0 * fit.free.len() as f64 / n as f64).min(0.99);
    let standardized: Vec<Option<f64>> = fit
        .residuals
        .iter()
        .zip(&leverage)
        .map(|(e, h)| (s > 0.0 && 1.0 - h > LEVERAGE_ONE).then(|| e / (s * (1.0 - h).sqrt())).and_then(finite))
        .collect();
    let unusual = (0..n)
        .filter_map(|i| {
            let large_residual = standardized[i].is_some_and(|r| r.abs() > 2.0);
            let unusual_x = leverage[i] > high;
            (large_residual || unusual_x).then(|| UnusualRow {
                row: input.rows.get(i).copied().unwrap_or(i + 1),
                y: input.y[i],
                fit: fit.fitted[i],
                residual: fit.residuals[i],
                standardized: standardized[i],
                large_residual,
                unusual_x,
            })
        })
        .collect();

    let used = match (route, algorithm) {
        (Route::Own | Route::Linear, _) | (Route::Other, Algorithm::GaussNewton) | (Route::Start, Algorithm::LevenbergMarquardt) => {
            "levenberg-marquardt"
        }
        _ => "gauss-newton",
    };
    Ok(NonlinearOutput {
        n,
        confidence: input.confidence,
        t_value: t,
        parameters,
        free: fit.free.clone(),
        correlations,
        algorithm: used.to_owned(),
        route: match route {
            Route::Start => "start",
            Route::Other => "other",
            Route::Linear => "linear",
            Route::Own => "own",
        }
        .to_owned(),
        iterations,
        sse,
        df_error: df,
        mse,
        s,
        line_s,
        lack_of_fit,
        pure_error,
        curve,
        predictions,
        fits: fit.fitted.clone(),
        residuals: fit.residuals.clone(),
        standardized,
        leverage,
        unusual,
        elsewhere: elsewhere.map(|own| Elsewhere { sse: own.sse, parameters: own.parameters }),
    })
}

/// The error split at the repeated settings: what the repeats scatter about their own means, and
/// what is left, the curve's own misses. None without repeats, or with no more settings than
/// parameters.
fn replicates(rows: &[Vec<f64>], y: &[f64], fit: &CurveFit, count: usize, df: f64) -> (Option<ErrorLine>, Option<ErrorLine>) {
    let n = rows.len();
    let mut order: Vec<usize> = (0..n).collect();
    let compare = |a: &usize, b: &usize| {
        rows[*a].iter().zip(&rows[*b]).map(|(x, y)| (x + 0.0).total_cmp(&(y + 0.0))).find(|own| own.is_ne()).unwrap_or(a.cmp(b))
    };
    order.sort_by(compare);
    let mut settings = 0;
    // The curve's misses at each setting, Σm(ȳ − ŷ)², and the repeats' scatter, both from the
    // residuals, which keep the digits that differ.
    let (mut pure, mut misses) = (Dd::ZERO, Dd::ZERO);
    let mut from = 0;
    while from < n {
        let mut to = from + 1;
        while to < n && rows[order[to]] == rows[order[from]] {
            to += 1;
        }
        settings += 1;
        let own = &order[from..to];
        let m = own.len() as f64;
        let mean = own.iter().fold(Dd::ZERO, |sum, &i| sum + as_written(y[i]) - as_written(y[own[0]])) / Dd::new(m);
        for &i in own {
            pure = pure + (as_written(y[i]) - as_written(y[own[0]]) - mean).square();
        }
        let off = own.iter().fold(Dd::ZERO, |sum, &i| sum + Dd::new(fit.residuals[i])) / Dd::new(m);
        misses = misses + off.square().mul_f64(m);
        from = to;
    }
    let (df_pure, df_lack) = ((n - settings) as f64, df - (n - settings) as f64);
    if settings == n || settings <= count {
        return (None, None);
    }
    let (pure, misses) = (pure.to_f64(), misses.to_f64());
    let (ms_pure, ms_lack) = (pure / df_pure, misses / df_lack);
    let f = (ms_pure > 0.0).then(|| ms_lack / ms_pure).and_then(finite);
    (
        Some(ErrorLine { df: df_lack, ss: misses, ms: ms_lack, f, p: f.map(|f| f_sf(f, df_lack, df_pure)) }),
        Some(ErrorLine { df: df_pure, ss: pure, ms: ms_pure, f: None, p: None }),
    )
}
