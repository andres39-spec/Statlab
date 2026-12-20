//! Stat › Regression › Fit regression model (P6): a response on continuous and categorical
//! predictors, their squares and two-way interactions, by least squares in double-double
//! arithmetic (`statlab_core::least_squares`), with what Minitab 22.6's help describes:
//!
//! - The design matrix: a constant, then each term's columns in order. A continuous predictor is
//!   its values; its square, or a product of two predictors, the products of their values; a
//!   categorical predictor of k levels is k − 1 columns of (1, 0) indicators, its first level the
//!   reference; a term with categorical predictors has a column for each combination of their
//!   levels past the first (the first factor's level varying slowest), times its continuous values.
//! - Optional weights wᵢ ≥ 0 (rows of weight 0 are left out): b = (XᵀWX)⁻¹XᵀWy. A column that is
//!   (nearly) a combination of the ones before it is aliased and left out, as least_squares decides.
//! - Each coefficient's SE = √(MSE·[(XᵀWX)⁻¹]ⱼⱼ), t and two-sided p on n − p degrees of freedom (p
//!   the coefficients kept), and VIF = [(XᵀWX)⁻¹]ⱼⱼ·Σwᵢ(xᵢⱼ − x̄ⱼ)², 1/(1 − Rⱼ²).
//! - S, R², R²(adj), PRESS = Σwᵢ(eᵢ/(1 − hᵢ))² and R²(pred); −2 ln L = n ln(SSE/n) + n + n ln 2π −
//!   Σ ln wᵢ, AICc = −2 ln L + 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2) and BIC = −2 ln L + (p + 1) ln n.
//! - The analysis of variance: the regression (the sum of the columns' sequential sums of squares
//!   after the constant) on p − 1; each term's adjusted sum of squares, what the error would grow
//!   by without the term's columns, bᵀ[V_TT]⁻¹b over its columns T (V = (XᵀWX)⁻¹), solved in
//!   double-double; the error; and, when rows share every predictor's value (m distinct settings,
//!   n − m > 0 and m − p > 0), the pure error Σwᵢ(yᵢ − ȳ_setting)² on n − m and the lack of fit on
//!   m − p.
//! - An error (and a pure error) within (8ε)² of the total is the doubles' rounding of an exact
//!   fit, and 0.
//! - The regression equation for each combination of the categorical predictors' levels (up to
//!   `MOST_EQUATIONS`): each product of continuous predictors with its coefficients summed over the
//!   columns that apply there.
//! - Each row's fit, residual, leverage hᵢ and standardized residual √wᵢ·eᵢ/(S√(1 − hᵢ)); unusual
//!   for its residual beyond ±2, or for its predictors when hᵢ > min(3p/n, 0.99).
//!
//! The response and each continuous predictor past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in units
//! of a power of two, exactly. The Show-code Python (statlab-report's `scripts/fit_regression.rs`)
//! solves the same least squares exactly in Python's fractions, and
//! scripts/references/fitRegression.py holds the engine to mpmath, the help's wrinkle resistance
//! study and NIST's certified Longley fit.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::anova::{f_sf, t_two_sided, unit_shift};
use crate::regression::AnovaLine;

/// The most combinations of the categorical predictors' levels that get an equation each.
pub const MOST_EQUATIONS: usize = 64;

/// The most columns of the design matrix.
pub const MOST_COLUMNS: usize = 300;

/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

/// A leverage this close to 1 is 1.
const LEVERAGE_ONE: f64 = 1e-12;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Categorical {
    /// The levels, the first the reference.
    pub levels: Vec<String>,
    /// Each row's level.
    pub codes: Vec<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FitRegressionInput {
    pub y: Vec<f64>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    /// Each term's predictors: the continuous ones by their place, then the categorical ones after
    /// them; a continuous predictor twice is its square.
    pub terms: Vec<Vec<usize>>,
    #[serde(default)]
    pub weights: Option<Vec<f64>>,
    /// Each row's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
}

/// A coefficient: the constant (no term) or a column of a term, with the levels of its
/// categorical predictors.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Coefficient {
    pub term: Option<usize>,
    pub levels: Vec<usize>,
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub vif: Option<f64>,
    pub aliased: bool,
}

/// A product of continuous predictors (none: the constant) and its coefficient.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquationTerm {
    pub monomial: Vec<usize>,
    pub coef: Option<f64>,
}

/// The equation at one level of each categorical predictor.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Equation {
    pub levels: Vec<usize>,
    pub terms: Vec<EquationTerm>,
}

/// A row unusual for its residual or its predictors.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unusual {
    pub row: usize,
    pub y: f64,
    pub fit: Option<f64>,
    pub residual: Option<f64>,
    pub standardized: Option<f64>,
    pub large_residual: bool,
    pub unusual_x: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FitRegressionOutput {
    pub n: usize,
    pub rank: usize,
    pub coefficients: Vec<Coefficient>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub press: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
    pub regression: AnovaLine,
    /// Each term's adjusted test, in the order of the terms.
    pub terms: Vec<AnovaLine>,
    pub error: AnovaLine,
    pub lack_of_fit: Option<AnovaLine>,
    pub pure_error: Option<AnovaLine>,
    pub total: AnovaLine,
    pub equations: Vec<Equation>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<f64>,
    pub unusual: Vec<Unusual>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// A column of the design matrix: its term (none for the constant), the levels of the term's
/// categorical predictors, and its continuous predictors.
struct Column {
    term: Option<usize>,
    levels: Vec<usize>,
    continuous: Vec<usize>,
    categorical: Vec<usize>,
}

/// x·A⁻¹·x for a small symmetric A, by Gaussian elimination with partial pivoting in
/// double-double.
fn quadratic_form(a: &[Vec<f64>], x: &[f64]) -> f64 {
    let k = x.len();
    let mut m: Vec<Vec<Dd>> = (0..k).map(|i| a[i].iter().map(|&v| Dd::new(v)).chain([Dd::new(x[i])]).collect()).collect();
    for col in 0..k {
        let pivot = (col..k).max_by(|&i, &j| m[i][col].hi.abs().total_cmp(&m[j][col].hi.abs())).unwrap_or(col);
        m.swap(col, pivot);
        if m[col][col].hi == 0.0 {
            return f64::NAN;
        }
        let (above, below) = m.split_at_mut(col + 1);
        let pivot_row = &above[col];
        for row in below {
            let factor = row[col] / pivot_row[col];
            for (value, &top) in row.iter_mut().zip(pivot_row).skip(col) {
                *value = *value - factor * top;
            }
        }
    }
    let mut solution = vec![Dd::ZERO; k];
    for i in (0..k).rev() {
        let s = sum((i + 1..k).map(|j| m[i][j] * solution[j]));
        solution[i] = (m[i][k] - s) / m[i][i];
    }
    sum(x.iter().zip(&solution).map(|(&b, &c)| Dd::new(b) * c)).to_f64()
}

/// The weighted spread Σw(v − v̄_w)² of a column, in double-double.
fn spread(values: &[Dd], weights: &[Dd], total: Dd) -> Dd {
    let mean = sum(values.iter().zip(weights).map(|(v, w)| *v * *w)) / total;
    sum(values.iter().zip(weights).map(|(v, w)| *w * (*v - mean).square()))
}

pub fn fit_regression(input: &FitRegressionInput) -> Result<FitRegressionOutput, EngineError> {
    let all = input.y.len();
    let c = input.continuous.len();
    let k = input.categorical.len();
    if input.continuous.iter().any(|col| col.len() != all)
        || input.categorical.iter().any(|cat| cat.codes.len() != all)
        || (!input.rows.is_empty() && input.rows.len() != all)
        || input.weights.as_ref().is_some_and(|w| w.len() != all)
    {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    if input.y.iter().chain(input.continuous.iter().flatten()).any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    if input.weights.as_ref().is_some_and(|w| w.iter().any(|v| !(v.is_finite() && *v >= 0.0))) {
        return Err(EngineError::new("The weights must be numbers of at least 0."));
    }
    for cat in &input.categorical {
        if cat.levels.len() < 2 {
            return Err(EngineError::new("A categorical predictor needs at least two levels."));
        }
        if cat.codes.iter().any(|&code| code >= cat.levels.len()) {
            return Err(EngineError::new("A categorical predictor's value is not one of its levels."));
        }
    }
    if input.terms.is_empty() {
        return Err(EngineError::new("The model needs at least one term."));
    }
    let mut seen = Vec::new();
    for term in &input.terms {
        let mut sorted = term.clone();
        sorted.sort_unstable();
        let square = sorted.len() == 2 && sorted[0] == sorted[1];
        if sorted.is_empty() || sorted.len() > 2 || sorted.iter().any(|&f| f >= c + k) || (square && sorted[0] >= c) {
            return Err(EngineError::new("Each term is a predictor, a continuous predictor's square or a product of two predictors."));
        }
        if seen.contains(&sorted) {
            return Err(EngineError::new("A term is in the model twice."));
        }
        seen.push(sorted);
    }

    // The rows of weight above 0.
    let used: Vec<usize> = (0..all).filter(|&i| input.weights.as_ref().is_none_or(|w| w[i] > 0.0)).collect();
    let n = used.len();
    let rows: Vec<usize> = used.iter().map(|&i| input.rows.get(i).copied().unwrap_or(i + 1)).collect();
    let y: Vec<f64> = used.iter().map(|&i| input.y[i]).collect();
    let weights: Option<Vec<f64>> = input.weights.as_ref().map(|w| used.iter().map(|&i| w[i]).collect());
    let codes: Vec<Vec<usize>> = input.categorical.iter().map(|cat| used.iter().map(|&i| cat.codes[i]).collect()).collect();

    // Values past 2^±128 in units of a power of two, exactly.
    let sy = unit_shift(&y);
    let shifts: Vec<i32> = input.continuous.iter().map(|col| unit_shift(used.iter().map(|&i| &col[i]))).collect();
    let x: Vec<Vec<f64>> = input.continuous.iter().zip(&shifts).map(|(col, &s)| used.iter().map(|&i| ldexp(col[i], s)).collect()).collect();
    let w_shifted: Vec<f64> = y.iter().map(|v| ldexp(*v, sy)).collect();

    // The design matrix.
    let mut columns = vec![Column { term: None, levels: Vec::new(), continuous: Vec::new(), categorical: Vec::new() }];
    for (t, term) in input.terms.iter().enumerate() {
        let continuous: Vec<usize> = term.iter().copied().filter(|&f| f < c).collect();
        let categorical: Vec<usize> = term.iter().filter(|&&f| f >= c).map(|&f| f - c).collect();
        let mut combos: Vec<Vec<usize>> = vec![Vec::new()];
        for &cat in &categorical {
            combos = combos
                .into_iter()
                .flat_map(|prefix| (1..input.categorical[cat].levels.len()).map(move |l| [prefix.clone(), vec![l]].concat()))
                .collect();
            if combos.len() > MOST_COLUMNS {
                break;
            }
        }
        for levels in combos {
            columns.push(Column { term: Some(t), levels, continuous: continuous.clone(), categorical: categorical.clone() });
        }
        if columns.len() > MOST_COLUMNS {
            return Err(EngineError::new(format!("The model has more than {MOST_COLUMNS} coefficients.")));
        }
    }
    let values: Vec<Vec<Dd>> = columns
        .iter()
        .map(|column| {
            (0..n)
                .map(|i| {
                    if column.categorical.iter().zip(&column.levels).any(|(&cat, &level)| codes[cat][i] != level) {
                        return Dd::ZERO;
                    }
                    column.continuous.iter().fold(Dd::ONE, |acc, &f| acc * Dd::new(x[f][i]))
                })
                .collect()
        })
        .collect();
    let mut fit = least_squares(&values, &w_shifted, weights.as_deref());
    // A flat response is its own constant exactly: every other coefficient is 0, not rounding.
    if fit.sst == 0.0 {
        let weighed = |i: &usize| weights.as_ref().is_none_or(|w| w[*i] > 0.0);
        if let Some(level) = (0..w_shifted.len()).find(weighed).map(|i| w_shifted[i]) {
            for (j, b) in fit.coefficients.iter_mut().enumerate() {
                *b = if j == 0 { level } else { 0.0 };
            }
            fit.sequential.iter_mut().for_each(|ss| *ss = 0.0);
            fit.fitted.iter_mut().for_each(|f| *f = level);
            fit.residuals.iter_mut().for_each(|r| *r = 0.0);
        }
    }
    let p = fit.rank;
    if p <= 1 {
        return Err(EngineError::new("None of the terms can be estimated from these data."));
    }
    if n <= p {
        return Err(EngineError::new(format!("A model with {p} coefficients needs at least {} rows.", p + 1)));
    }

    // A flat response leaves no error at all.
    let on_curve = |sse: f64| if sse <= ROUNDING * fit.sst || fit.sst == 0.0 { 0.0 } else { sse };
    let sse = on_curve(fit.sse);
    let df_error = (n - p) as f64;
    let mse = sse / df_error;
    let s = mse.sqrt();
    let squares = |v: f64| finite(ldexp(v, -2 * sy));
    let inverse = fit.inverse();
    let row_weights: Vec<Dd> = match &weights {
        Some(w) => w.iter().map(|&v| Dd::new(v)).collect(),
        None => vec![Dd::ONE; n],
    };
    let total_weight = sum(row_weights.iter().copied());

    // The coefficients.
    let coefficients = columns
        .iter()
        .enumerate()
        .map(|(j, column)| {
            if fit.aliased[j] {
                return Coefficient {
                    term: column.term,
                    levels: column.levels.clone(),
                    coef: None,
                    se: None,
                    t: None,
                    p: None,
                    vif: None,
                    aliased: true,
                };
            }
            let b = fit.coefficients[j];
            let se = s * inverse[j][j].sqrt();
            let shift = column.continuous.iter().map(|&f| shifts[f]).sum::<i32>() - sy;
            let t = (se > 0.0).then(|| b / se).and_then(finite);
            let vif = (j > 0).then(|| inverse[j][j] * spread(&values[j], &row_weights, total_weight).to_f64()).and_then(finite);
            Coefficient {
                term: column.term,
                levels: column.levels.clone(),
                coef: finite(ldexp(b, shift)),
                se: finite(ldexp(se, shift)),
                t,
                p: t.map(|t| t_two_sided(t, df_error)),
                vif,
                aliased: false,
            }
        })
        .collect();

    // The analysis of variance.
    let test = |df: usize, ss: f64| -> AnovaLine {
        if df == 0 {
            return AnovaLine { df: 0.0, ss: None, ms: None, f: None, p: None };
        }
        let ms = ss / df as f64;
        let f = (mse > 0.0).then(|| ms / mse).and_then(finite);
        AnovaLine { df: df as f64, ss: squares(ss), ms: squares(ms), f, p: f.map(|f| f_sf(f, df as f64, df_error)) }
    };
    let ss_regression: f64 = fit.sequential[1..].iter().sum();
    let regression = test(p - 1, ss_regression);
    let terms = (0..input.terms.len())
        .map(|t| {
            let own: Vec<usize> = (0..columns.len()).filter(|&j| columns[j].term == Some(t) && !fit.aliased[j]).collect();
            if own.is_empty() {
                return test(0, 0.0);
            }
            let block: Vec<Vec<f64>> = own.iter().map(|&a| own.iter().map(|&b| inverse[a][b]).collect()).collect();
            let b: Vec<f64> = own.iter().map(|&j| fit.coefficients[j]).collect();
            test(own.len(), quadratic_form(&block, &b).max(0.0))
        })
        .collect();
    let error = AnovaLine { df: df_error, ss: squares(sse), ms: squares(mse), f: None, p: None };
    let total = AnovaLine { df: (n - 1) as f64, ss: squares(fit.sst), ms: None, f: None, p: None };

    // Lack of fit, from the rows that share every predictor's value.
    let mut in_model: Vec<usize> = input.terms.iter().flatten().copied().collect();
    in_model.sort_unstable();
    in_model.dedup();
    let mut settings: HashMap<Vec<u64>, Vec<usize>> = HashMap::new();
    for i in 0..n {
        let key = in_model.iter().map(|&f| if f < c { (x[f][i] + 0.0).to_bits() } else { codes[f - c][i] as u64 }).collect();
        settings.entry(key).or_default().push(i);
    }
    let m = settings.len();
    let (lack_of_fit, pure_error) = if n > m && m > p {
        let mut groups: Vec<&Vec<usize>> = settings.values().filter(|g| g.len() > 1).collect();
        groups.sort();
        let sspe = sum(groups.iter().map(|group| {
            let ys: Vec<Dd> = group.iter().map(|&i| Dd::new(w_shifted[i])).collect();
            let ws: Vec<Dd> = group.iter().map(|&i| row_weights[i]).collect();
            spread(&ys, &ws, sum(ws.iter().copied()))
        }))
        .to_f64();
        let sspe = on_curve(sspe);
        let sslof = (sse - sspe).max(0.0);
        let (df_lof, df_pe) = ((m - p) as f64, (n - m) as f64);
        let mspe = sspe / df_pe;
        let f = (mspe > 0.0).then(|| (sslof / df_lof) / mspe).and_then(finite);
        (
            Some(AnovaLine { df: df_lof, ss: squares(sslof), ms: squares(sslof / df_lof), f, p: f.map(|f| f_sf(f, df_lof, df_pe)) }),
            Some(AnovaLine { df: df_pe, ss: squares(sspe), ms: squares(mspe), f: None, p: None }),
        )
    } else {
        (None, None)
    };

    // R², PRESS and the information criteria.
    let (r_squared, r_squared_adj) =
        if fit.sst > 0.0 { (Some(1.0 - sse / fit.sst), Some(1.0 - mse / (fit.sst / (n - 1) as f64))) } else { (None, None) };
    let w_of = |i: usize| weights.as_ref().map_or(1.0, |w| w[i]);
    let fixed = fit.leverage.iter().any(|h| 1.0 - h <= LEVERAGE_ONE);
    let press_scaled = (!fixed).then(|| {
        if sse == 0.0 { 0.0 } else { (0..n).map(|i| w_of(i) * (fit.residuals[i] / (1.0 - fit.leverage[i])).powi(2)).sum::<f64>() }
    });
    let r_squared_pred = press_scaled.filter(|_| fit.sst > 0.0).map(|press| 1.0 - press / fit.sst);
    let press = press_scaled.and_then(squares);
    let (aicc, bic) = if sse > 0.0 {
        let nf = n as f64;
        let log_weights: f64 = weights.as_ref().map_or(0.0, |w| w.iter().map(|v| v.ln()).sum());
        let log_sse = sse.ln() - 2.0 * sy as f64 * std::f64::consts::LN_2;
        let minus_two_log_l = nf * (log_sse - nf.ln()) + nf + nf * (2.0 * std::f64::consts::PI).ln() - log_weights;
        let q = (p + 1) as f64;
        let aicc = (n > p + 2).then(|| minus_two_log_l + 2.0 * q + 2.0 * q * (q + 1.0) / (nf - p as f64 - 2.0));
        (aicc.and_then(finite), finite(minus_two_log_l + q * nf.ln()))
    } else {
        (None, None)
    };

    // The equations, one for each combination of the categorical predictors' levels.
    let combos: usize = input.categorical.iter().map(|cat| cat.levels.len()).product();
    let mut equations = Vec::new();
    if combos <= MOST_EQUATIONS {
        let mut monomials: Vec<Vec<usize>> = Vec::new();
        let monomial_of: Vec<usize> = columns
            .iter()
            .map(|column| {
                let mut mono = column.continuous.clone();
                mono.sort_unstable();
                monomials.iter().position(|m| *m == mono).unwrap_or_else(|| {
                    monomials.push(mono);
                    monomials.len() - 1
                })
            })
            .collect();
        let raw: Vec<Option<f64>> = columns
            .iter()
            .enumerate()
            .map(|(j, column)| {
                (!fit.aliased[j]).then(|| ldexp(fit.coefficients[j], column.continuous.iter().map(|&f| shifts[f]).sum::<i32>() - sy))
            })
            .collect();
        for combo in 0..combos {
            let mut levels = vec![0; k];
            let mut rest = combo;
            for (cat, level) in levels.iter_mut().enumerate().rev() {
                let count = input.categorical[cat].levels.len();
                *level = rest % count;
                rest /= count;
            }
            let mut parts: Vec<Vec<Dd>> = vec![Vec::new(); monomials.len()];
            for (j, column) in columns.iter().enumerate() {
                let applies = column.categorical.iter().zip(&column.levels).all(|(&cat, &level)| levels[cat] == level);
                if let (true, Some(b)) = (applies, raw[j]) {
                    parts[monomial_of[j]].push(Dd::new(b));
                }
            }
            let terms = monomials
                .iter()
                .zip(parts)
                .map(|(mono, part)| EquationTerm { monomial: mono.clone(), coef: finite(sum(part).to_f64()) })
                .collect();
            equations.push(Equation { levels, terms });
        }
    }

    // Each row's standardized residual, and the unusual rows.
    let standardized: Vec<Option<f64>> = (0..n)
        .map(|i| {
            let h = fit.leverage[i];
            (s > 0.0 && 1.0 - h > LEVERAGE_ONE).then(|| w_of(i).sqrt() * fit.residuals[i] / (s * (1.0 - h).sqrt())).and_then(finite)
        })
        .collect();
    let high_leverage = (3.0 * p as f64 / n as f64).min(0.99);
    let back = |v: f64| finite(ldexp(v, -sy));
    let mut unusual = Vec::new();
    for i in 0..n {
        let large_residual = standardized[i].is_some_and(|r| r.abs() > 2.0);
        let unusual_x = fit.leverage[i] > high_leverage;
        if large_residual || unusual_x {
            unusual.push(Unusual {
                row: rows[i],
                y: y[i],
                fit: back(fit.fitted[i]),
                residual: back(fit.residuals[i]),
                standardized: standardized[i],
                large_residual,
                unusual_x,
            });
        }
    }

    Ok(FitRegressionOutput {
        n,
        rank: p,
        coefficients,
        s: finite(ldexp(s, -sy)),
        r_squared,
        r_squared_adj,
        r_squared_pred,
        press,
        aicc,
        bic,
        regression,
        terms,
        error,
        lack_of_fit,
        pure_error,
        total,
        equations,
        fits: fit.fitted.iter().map(|v| back(*v)).collect(),
        residuals: fit.residuals.iter().map(|v| back(*v)).collect(),
        standardized,
        leverage: fit.leverage.clone(),
        unusual,
    })
}
