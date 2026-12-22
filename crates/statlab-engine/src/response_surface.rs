//! Stat › DOE › Response surface design › Analyze response surface design: a response on the
//! factors of a response surface design in coded units, by least squares in double-double
//! (`statlab-core`'s `least_squares.rs`), as Montgomery's Design and Analysis of Experiments
//! (8th ed., chapter 11) and the NIST/SEMATECH e-Handbook (section 5.3.3.6) fit it.
//!
//! - The coding: each factor's value x is coded (x − m)/h, m the midpoint of its low and high
//!   levels and h half their distance, so the cube of a central composite design (or the low and
//!   high levels of a Box-Behnken design) sits at ±1.
//! - The model: the constant, the blocks (coded 1 at a block, −1 at the last, 0 elsewhere), and
//!   the terms asked for: linear (one factor), square (a factor twice) and two-factor
//!   interactions. A term whose column is a combination of the ones before it is aliased and left
//!   out, as the QR decomposition finds it.
//! - The analysis of variance: the model, the blocks, the linear, square and interaction terms
//!   each as a group and each term, by its adjusted sum of squares b'(V)⁻¹b over its columns' block
//!   V of (X'X)⁻¹, the error with its lack of fit and pure error (rows of the same settings and
//!   block), and the total.
//! - The regression equation in uncoded units: the coded model with (x − m)/h put for each
//!   factor, the blocks averaged out.
//! - The stationary point of a quadratic ŷ = b₀ + x'b + x'Bx (B with the squares' coefficients on
//!   its diagonal and half the interactions' off it): x_s = −B⁻¹b/2, where ŷ_s = b₀ + x_s'b/2; the
//!   eigenvalues of B say whether it is a maximum (all below 0), a minimum (all above) or a saddle.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::anova::{f_sf, t_two_sided, unit_shift};
use crate::fit_regression::quadratic_form;
use crate::regression::AnovaLine;

/// The most factors a response surface design can have.
pub const MOST_FACTORS: usize = 10;

/// A leverage this close to 1 is 1.
const LEVERAGE_ONE: f64 = 1e-12;

/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SurfaceInput {
    pub y: Vec<f64>,
    /// Each factor's value in each row, in its own units.
    pub factors: Vec<Vec<f64>>,
    /// Each factor's low and high levels, coded −1 and +1.
    pub ranges: Vec<[f64; 2]>,
    /// Each row's block, from 0.
    #[serde(default)]
    pub blocks: Option<Vec<usize>>,
    /// Each term's factors: one for a linear term, the same twice for a square, two for an
    /// interaction.
    pub terms: Vec<Vec<usize>>,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    /// Each row's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
}

/// A curvature (an eigenvalue of B) within this share of the response's spread is taken as none.
const FLAT_CURVATURE: f64 = 1e-9;

/// A coded value within this of 0 is the middle of its factor's range.
const CENTER_ROUNDING: f64 = 1e-9;

fn default_alpha() -> f64 {
    0.05
}

/// The levels a factor is coded by: with exactly five different values set evenly about the
/// middle one with the outer pair beyond the inner (a central composite design's −α, −1, 0, +1,
/// +α, circumscribed or inscribed), the second and fourth; otherwise the smallest and the largest.
/// None for fewer than two different values.
pub fn coding_levels(values: &[f64]) -> Option<[f64; 2]> {
    let mut levels: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup();
    let n = levels.len();
    if n < 2 {
        return None;
    }
    if n == 5 {
        let middle = levels[2];
        let tolerance = 1e-9 * (levels[4] - levels[0]);
        let even = |a: f64, b: f64| ((middle - a) - (b - middle)).abs() <= tolerance;
        if even(levels[0], levels[4]) && even(levels[1], levels[3]) {
            return Some([levels[1], levels[3]]);
        }
    }
    Some([levels[0], levels[n - 1]])
}

/// The kind of a term.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermKind {
    Linear,
    Square,
    Interaction,
}

/// A term's kind, or none when it is not one of a quadratic model's.
pub fn term_kind(term: &[usize]) -> Option<TermKind> {
    match term {
        [_] => Some(TermKind::Linear),
        [a, b] if a == b => Some(TermKind::Square),
        [a, b] if a < b => Some(TermKind::Interaction),
        _ => None,
    }
}

/// What a coefficient belongs to.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Source {
    Constant,
    /// A block's column (the block from 0; the last has none).
    Block {
        block: usize,
    },
    /// A term, by its place among the terms given.
    Term {
        term: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceCoefficient {
    #[serde(flatten)]
    pub source: Source,
    pub coefficient: f64,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub vif: Option<f64>,
}

/// A line of the analysis of variance.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum SourceLine {
    Model,
    Blocks,
    Linear,
    Square,
    Interaction,
    Term { term: usize },
    Error,
    LackOfFit,
    PureError,
    Total,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnovaRow {
    #[serde(flatten)]
    pub source: SourceLine,
    #[serde(flatten)]
    pub line: AnovaLine,
}

/// A term of the equation in uncoded units: the factors it multiplies (none for the constant, a
/// factor twice for its square) and its coefficient.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UncodedTerm {
    pub factors: Vec<usize>,
    pub coefficient: f64,
}

/// What the stationary point of the fitted surface is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StationaryKind {
    Maximum,
    Minimum,
    Saddle,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stationary {
    /// The point in coded units and in each factor's own units.
    pub coded: Vec<f64>,
    pub uncoded: Vec<f64>,
    /// The fitted response there.
    pub fit: f64,
    /// The eigenvalues of B, largest first.
    pub eigenvalues: Vec<f64>,
    pub kind: StationaryKind,
    /// Whether every factor of the point lies within the values the design ran.
    pub inside: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceUnusual {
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
pub struct SurfaceOutput {
    pub n: usize,
    pub rank: usize,
    pub blocks: usize,
    /// The runs with every factor at its midpoint.
    pub center_points: usize,
    /// The terms fitted, and those left out, by their place among the terms given.
    pub model: Vec<usize>,
    pub aliased: Vec<usize>,
    pub coefficients: Vec<SurfaceCoefficient>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub press: Option<f64>,
    pub anova: Vec<AnovaRow>,
    pub equation: Vec<UncodedTerm>,
    pub stationary: Option<Stationary>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<f64>,
    pub unusual: Vec<SurfaceUnusual>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The eigenvalues of a symmetric matrix by Jacobi's rotations, largest first.
pub fn symmetric_eigenvalues(matrix: &[Vec<f64>]) -> Vec<f64> {
    let k = matrix.len();
    // Worked in units of a power of two near the largest entry, which is exact, so the sums of
    // squares below neither overflow nor underflow for coefficients near 1e±200.
    let largest = matrix.iter().flatten().fold(0.0f64, |most, x| most.max(x.abs()));
    let unit = if largest > 0.0 && largest.is_finite() { 2f64.powi(largest.log2().floor() as i32) } else { 1.0 };
    let mut a: Vec<Vec<f64>> = matrix.iter().map(|row| row.iter().map(|x| x / unit).collect()).collect();
    for _ in 0..100 {
        let off: f64 = (0..k).flat_map(|i| (0..k).filter(move |&j| j != i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        let diagonal: f64 = (0..k).map(|i| a[i][i] * a[i][i]).sum();
        if off <= f64::EPSILON * f64::EPSILON * diagonal || off == 0.0 {
            break;
        }
        for p in 0..k {
            for q in p + 1..k {
                if a[p][q] == 0.0 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for row in a.iter_mut() {
                    let (arp, arq) = (row[p], row[q]);
                    row[p] = c * arp - s * arq;
                    row[q] = s * arp + c * arq;
                }
                let (row_p, row_q) = (a[p].clone(), a[q].clone());
                for (r, (&apr, &aqr)) in row_p.iter().zip(&row_q).enumerate() {
                    a[p][r] = c * apr - s * aqr;
                    a[q][r] = s * apr + c * aqr;
                }
            }
        }
    }
    let mut values: Vec<f64> = (0..k).map(|i| a[i][i] * unit).collect();
    values.sort_by(|x, y| y.total_cmp(x));
    values
}

/// The solution of a·x = b by Gaussian elimination with partial pivoting, in double-double; none
/// when a is singular.
fn solve(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let k = a.len();
    let mut m: Vec<Vec<Dd>> = a.iter().zip(b).map(|(row, &v)| row.iter().map(|&x| Dd::new(x)).chain([Dd::new(v)]).collect()).collect();
    for col in 0..k {
        let pivot = (col..k).max_by(|&i, &j| m[i][col].abs().to_f64().total_cmp(&m[j][col].abs().to_f64()))?;
        if m[pivot][col].to_f64() == 0.0 {
            return None;
        }
        m.swap(col, pivot);
        let pivot_row = m[col].clone();
        for (r, row) in m.iter_mut().enumerate() {
            if r != col {
                let factor = row[col] / pivot_row[col];
                for (cell, &v) in row[col..].iter_mut().zip(&pivot_row[col..]) {
                    *cell = *cell - factor * v;
                }
            }
        }
    }
    (0..k).map(|i| finite((m[i][k] / m[i][i]).to_f64())).collect()
}

pub fn analyze_response_surface(input: &SurfaceInput) -> Result<SurfaceOutput, EngineError> {
    let n = input.y.len();
    let k = input.factors.len();
    if k == 0 || k > MOST_FACTORS {
        return Err(EngineError::new(format!("Give from 1 to {MOST_FACTORS} factors.")));
    }
    if input.factors.iter().any(|f| f.len() != n) {
        return Err(EngineError::new("Every factor needs a value in every row."));
    }
    if n < 2 {
        return Err(EngineError::new("The design needs at least two runs with a response."));
    }
    if input.ranges.len() != k {
        return Err(EngineError::new("Give each factor's low and high levels."));
    }
    if input.y.iter().any(|v| !v.is_finite()) || input.factors.iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("Every response and factor setting must be a finite number."));
    }
    if !(input.alpha > 0.0 && input.alpha < 1.0) {
        return Err(EngineError::new("The significance level must be between 0 and 1."));
    }
    for (j, [low, high]) in input.ranges.iter().enumerate() {
        if !(low.is_finite() && high.is_finite() && low < high && (high - low).is_finite()) {
            return Err(EngineError::new(format!("Factor {} needs a low level below its high level.", j + 1)));
        }
    }
    if input.terms.is_empty() {
        return Err(EngineError::new("Give at least one term."));
    }
    for (t, term) in input.terms.iter().enumerate() {
        if term_kind(term).is_none() || term.iter().any(|&f| f >= k) {
            return Err(EngineError::new("Each term must be a factor, a factor's square or two factors' interaction."));
        }
        if input.terms[..t].contains(term) {
            return Err(EngineError::new("A term is given twice."));
        }
    }
    let block_count = match &input.blocks {
        Some(blocks) => {
            if blocks.len() != n {
                return Err(EngineError::new("Every row needs a block."));
            }
            let count = blocks.iter().max().map_or(0, |b| b + 1);
            if (0..count).any(|b| !blocks.contains(&b)) {
                return Err(EngineError::new("Every block from the first to the last must have a run."));
            }
            count
        }
        None => 1,
    };
    let rows: Vec<usize> = (0..n).map(|i| input.rows.get(i).copied().unwrap_or(i + 1)).collect();
    // Each factor's midpoint and half range, and each row's coded value.
    let coding: Vec<(f64, f64)> = input.ranges.iter().map(|&[low, high]| (low + (high - low) / 2.0, (high - low) / 2.0)).collect();
    let coded: Vec<Vec<f64>> =
        input.factors.iter().zip(&coding).map(|(factor, &(middle, half))| factor.iter().map(|&x| (x - middle) / half).collect()).collect();
    // A center point within rounding of the middle: a design's levels written as decimals can put
    // the middle a unit in the last place from the center runs.
    let center_points = (0..n).filter(|&i| coded.iter().all(|f| f[i].abs() <= CENTER_ROUNDING)).count();

    // The design matrix: the constant, the blocks, the terms.
    let mut sources: Vec<Source> = vec![Source::Constant];
    let mut values: Vec<Vec<f64>> = vec![vec![1.0; n]];
    if let Some(blocks) = &input.blocks {
        for b in 0..block_count.saturating_sub(1) {
            sources.push(Source::Block { block: b });
            values.push(
                blocks
                    .iter()
                    .map(|&code| {
                        if code == b {
                            1.0
                        } else if code == block_count - 1 {
                            -1.0
                        } else {
                            0.0
                        }
                    })
                    .collect(),
            );
        }
    }
    for (t, term) in input.terms.iter().enumerate() {
        sources.push(Source::Term { term: t });
        values.push((0..n).map(|i| term.iter().map(|&f| coded[f][i]).product()).collect());
    }
    let sy = unit_shift(&input.y);
    let ys: Vec<f64> = input.y.iter().map(|&v| ldexp(v, sy)).collect();
    // Each column in double-double, its products of coded values exact.
    let columns: Vec<Vec<Dd>> = sources
        .iter()
        .zip(&values)
        .map(|(source, column)| match source {
            Source::Term { term } => {
                let term = &input.terms[*term];
                (0..n).map(|i| term.iter().fold(Dd::new(1.0), |acc, &f| acc.mul_f64(coded[f][i]))).collect()
            }
            _ => column.iter().map(|&v| Dd::new(v)).collect(),
        })
        .collect();
    let mut fit = least_squares(&columns, &ys, None);
    // A flat response is its own constant exactly.
    if let Some(&level) = ys.first()
        && ys.iter().all(|&v| v == level)
    {
        fit.sst = 0.0;
        fit.sse = 0.0;
        for (j, b) in fit.coefficients.iter_mut().enumerate() {
            if !fit.aliased[j] {
                *b = if j == 0 { level } else { 0.0 };
            }
        }
        fit.fitted.iter_mut().for_each(|f| *f = level);
        fit.residuals.iter_mut().for_each(|r| *r = 0.0);
    }
    let p = fit.rank;
    let sse = if fit.sse <= ROUNDING * fit.sst || fit.sst == 0.0 { 0.0 } else { fit.sse };
    let df_error = n - p;
    let mse = if df_error > 0 { sse / df_error as f64 } else { f64::NAN };
    let s = (df_error > 0).then(|| mse.sqrt());
    let inverse = fit.inverse();
    let back = |v: f64| finite(ldexp(v, -sy));
    let squares = |v: f64| finite(ldexp(v, -2 * sy));

    // The coefficients.
    let column_mean = |j: usize| values[j].iter().sum::<f64>() / n as f64;
    let coefficients: Vec<SurfaceCoefficient> = sources
        .iter()
        .enumerate()
        .filter(|(j, _)| !fit.aliased[*j])
        .map(|(j, source)| {
            let coefficient = ldexp(fit.coefficients[j], -sy);
            let se = s.filter(|_| inverse[j][j] >= 0.0).map(|s| ldexp(s * inverse[j][j].sqrt(), -sy)).and_then(finite);
            let t = se.filter(|&se| se > 0.0).map(|se| coefficient / se).and_then(finite);
            let pv = t.map(|t| t_two_sided(t, df_error as f64));
            let vif = (j > 0).then(|| {
                let mean = column_mean(j);
                inverse[j][j] * values[j].iter().map(|v| (v - mean).powi(2)).sum::<f64>()
            });
            SurfaceCoefficient { source: source.clone(), coefficient, se, t, p: pv, vif: vif.and_then(finite) }
        })
        .collect();
    let term_column = |t: usize| 1 + block_count.saturating_sub(1) * usize::from(input.blocks.is_some()) + t;
    let model: Vec<usize> = (0..input.terms.len()).filter(|&t| !fit.aliased[term_column(t)]).collect();
    let aliased: Vec<usize> = (0..input.terms.len()).filter(|&t| fit.aliased[term_column(t)]).collect();

    // The analysis of variance.
    let line = |df: usize, ss: f64| -> AnovaLine {
        if df == 0 {
            return AnovaLine { df: 0.0, ss: None, ms: None, f: None, p: None };
        }
        let ms = ss / df as f64;
        let f = (df_error > 0 && mse > 0.0).then(|| ms / mse).and_then(finite);
        AnovaLine { df: df as f64, ss: squares(ss), ms: squares(ms), f, p: f.map(|f| f_sf(f, df as f64, df_error as f64)) }
    };
    let group = |own: &[usize]| -> AnovaLine {
        let own: Vec<usize> = own.iter().copied().filter(|&j| !fit.aliased[j]).collect();
        if own.is_empty() {
            return line(0, 0.0);
        }
        let block: Vec<Vec<f64>> = own.iter().map(|&a| own.iter().map(|&b| inverse[a][b]).collect()).collect();
        let b: Vec<f64> = own.iter().map(|&j| fit.coefficients[j]).collect();
        line(own.len(), quadratic_form(&block, &b).max(0.0))
    };
    let mut anova = vec![AnovaRow { source: SourceLine::Model, line: line(p - 1, (fit.sst - sse).max(0.0)) }];
    if block_count > 1 {
        let own: Vec<usize> = (0..sources.len()).filter(|&j| matches!(sources[j], Source::Block { .. })).collect();
        anova.push(AnovaRow { source: SourceLine::Blocks, line: group(&own) });
    }
    for (kind, heading) in
        [(TermKind::Linear, SourceLine::Linear), (TermKind::Square, SourceLine::Square), (TermKind::Interaction, SourceLine::Interaction)]
    {
        let own: Vec<usize> = (0..input.terms.len()).filter(|&t| term_kind(&input.terms[t]) == Some(kind)).map(term_column).collect();
        if own.iter().all(|&j| fit.aliased[j]) {
            continue;
        }
        anova.push(AnovaRow { source: heading, line: group(&own) });
        for &j in &own {
            if let Source::Term { term } = sources[j]
                && !fit.aliased[j]
            {
                anova.push(AnovaRow { source: SourceLine::Term { term }, line: group(&[j]) });
            }
        }
    }
    // The error has no test of its own.
    anova.push(AnovaRow { source: SourceLine::Error, line: AnovaLine { f: None, p: None, ..line(df_error, sse) } });
    // Pure error: rows of the same settings and block.
    let mut groups: Vec<(Vec<u64>, Vec<f64>)> = Vec::new();
    for (i, &y) in ys.iter().enumerate() {
        let mut key: Vec<u64> = input.factors.iter().map(|f| (f[i] + 0.0).to_bits()).collect();
        key.push(input.blocks.as_ref().map_or(0, |b| b[i] as u64));
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, ys)) => ys.push(y),
            None => groups.push((key, vec![y])),
        }
    }
    let df_pure = n - groups.len();
    if df_pure > 0 && df_error > df_pure {
        let pure: f64 = groups
            .iter()
            .fold(Dd::ZERO, |total, (_, ys)| {
                let mean = ys.iter().fold(Dd::ZERO, |sum, &y| sum + Dd::new(y)) / Dd::new(ys.len() as f64);
                ys.iter().fold(total, |total, &y| total + (Dd::new(y) - mean).square())
            })
            .to_f64();
        let pure = pure.min(sse);
        let df_lack = df_error - df_pure;
        let ms_pure = pure / df_pure as f64;
        let lack = sse - pure;
        let ms_lack = lack / df_lack as f64;
        let f = (ms_pure > 0.0).then(|| ms_lack / ms_pure).and_then(finite);
        anova.push(AnovaRow {
            source: SourceLine::LackOfFit,
            line: AnovaLine {
                df: df_lack as f64,
                ss: squares(lack),
                ms: squares(ms_lack),
                f,
                p: f.map(|f| f_sf(f, df_lack as f64, df_pure as f64)),
            },
        });
        anova.push(AnovaRow {
            source: SourceLine::PureError,
            line: AnovaLine { df: df_pure as f64, ss: squares(pure), ms: squares(ms_pure), f: None, p: None },
        });
    }
    anova.push(AnovaRow {
        source: SourceLine::Total,
        line: AnovaLine { df: (n - 1) as f64, ss: squares(fit.sst), ms: None, f: None, p: None },
    });

    // R² and its kin.
    let sst = fit.sst;
    let (r_squared, r_squared_adj) = if sst > 0.0 && df_error > 0 {
        (Some(1.0 - sse / sst), Some(1.0 - mse / (sst / (n - 1) as f64)))
    } else if sst > 0.0 {
        (Some(1.0 - sse / sst), None)
    } else {
        (None, None)
    };
    let fixed = fit.leverage.iter().any(|h| 1.0 - h <= LEVERAGE_ONE);
    let press_scaled =
        (!fixed).then(|| if sse == 0.0 { 0.0 } else { (0..n).map(|i| (fit.residuals[i] / (1.0 - fit.leverage[i])).powi(2)).sum::<f64>() });
    let r_squared_pred = press_scaled.filter(|_| sst > 0.0).map(|press| 1.0 - press / sst);
    let press = press_scaled.and_then(squares);

    // The coded coefficients of the terms fitted (0 for a term left out or not in the model).
    let coefficient_of = |term: &[usize]| -> Option<f64> {
        let t = input.terms.iter().position(|other| other == term)?;
        let j = term_column(t);
        (!fit.aliased[j]).then(|| ldexp(fit.coefficients[j], -sy))
    };
    let constant = ldexp(fit.coefficients[0], -sy);

    // The equation in uncoded units, each coded value (x − m)/h, in double-double.
    let mut equation: Vec<(Vec<usize>, Dd)> = vec![(Vec::new(), Dd::new(constant))];
    let mut add = |factors: Vec<usize>, value: Dd| match equation.iter_mut().find(|(f, _)| *f == factors) {
        Some((_, total)) => *total = *total + value,
        None => equation.push((factors, value)),
    };
    for (t, term) in input.terms.iter().enumerate() {
        let j = term_column(t);
        if fit.aliased[j] {
            continue;
        }
        let b = Dd::new(ldexp(fit.coefficients[j], -sy));
        match term[..] {
            [a] => {
                let (m, h) = (Dd::new(coding[a].0), Dd::new(coding[a].1));
                add(vec![a], b / h);
                add(Vec::new(), -(b * m / h));
            }
            [a, c] => {
                let (ma, ha) = (Dd::new(coding[a].0), Dd::new(coding[a].1));
                let (mc, hc) = (Dd::new(coding[c].0), Dd::new(coding[c].1));
                let scale = b / (ha * hc);
                add(vec![a, c], scale);
                if a == c {
                    add(vec![a], -(scale * ma * Dd::new(2.0)));
                } else {
                    add(vec![a], -(scale * mc));
                    add(vec![c], -(scale * ma));
                }
                add(Vec::new(), scale * ma * mc);
            }
            _ => {}
        }
    }
    // The constant first, then the linear terms, the squares and the interactions, each by factor.
    let rank_of = |f: &Vec<usize>| -> (usize, Vec<usize>) {
        match f[..] {
            [] => (0, Vec::new()),
            [_] => (1, f.clone()),
            [a, b] if a == b => (2, f.clone()),
            _ => (3, f.clone()),
        }
    };
    equation.sort_by_key(|(factors, _)| rank_of(factors));
    let equation: Vec<UncodedTerm> = equation
        .into_iter()
        .map(|(factors, value)| UncodedTerm { factors, coefficient: value.to_f64() })
        .filter(|t| t.coefficient.is_finite())
        .collect();

    // The stationary point, when every factor has its linear and square terms in the model and
    // no interaction asked for is left out.
    let stationary = (|| -> Option<Stationary> {
        let linear: Vec<f64> = (0..k).map(|a| coefficient_of(&[a])).collect::<Option<_>>()?;
        // The squares' coefficients on the diagonal, half each interaction's off it.
        let entry = |a: usize, c: usize| -> Option<f64> {
            let (a, c) = (a.min(c), a.max(c));
            if a == c {
                coefficient_of(&[a, a])
            } else if input.terms.iter().any(|t| t[..] == [a, c]) {
                Some(coefficient_of(&[a, c])? / 2.0)
            } else {
                Some(0.0)
            }
        };
        let b_matrix: Vec<Vec<f64>> = (0..k).map(|a| (0..k).map(|c| entry(a, c)).collect::<Option<_>>()).collect::<Option<_>>()?;
        let eigenvalues = symmetric_eigenvalues(&b_matrix);
        // A curvature no larger than rounding against the response's own spread is none: on a
        // ridge or a plane the squares come out as dust, and solving with them would put the
        // point at 1e15 or 1e30.
        let spread = ldexp((fit.sst / n as f64).sqrt(), -sy);
        if spread.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || eigenvalues.iter().any(|l| l.abs() <= FLAT_CURVATURE * spread) {
            return None;
        }
        let half: Vec<f64> = linear.iter().map(|b| -b / 2.0).collect();
        let point = solve(&b_matrix, &half)?;
        let fit = finite(constant + point.iter().zip(&linear).map(|(x, b)| x * b).sum::<f64>() / 2.0)?;
        let kind = if eigenvalues.iter().all(|&l| l < 0.0) {
            StationaryKind::Maximum
        } else if eigenvalues.iter().all(|&l| l > 0.0) {
            StationaryKind::Minimum
        } else {
            StationaryKind::Saddle
        };
        let uncoded: Vec<f64> = point.iter().zip(&coding).map(|(&x, &(m, h))| m + x * h).collect::<Vec<_>>();
        if uncoded.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let inside = (0..k).all(|a| {
            let low = input.factors[a].iter().copied().fold(f64::INFINITY, f64::min);
            let high = input.factors[a].iter().copied().fold(f64::NEG_INFINITY, f64::max);
            uncoded[a] >= low && uncoded[a] <= high
        });
        Some(Stationary { coded: point, uncoded, fit, eigenvalues, kind, inside })
    })();

    // Each row's fit, residual and standardized residual, and the unusual rows.
    let fits: Vec<Option<f64>> = fit.fitted.iter().map(|&v| back(v)).collect();
    let residuals: Vec<Option<f64>> = fit.residuals.iter().map(|&v| back(if sse == 0.0 { 0.0 } else { v })).collect();
    let standardized: Vec<Option<f64>> = (0..n)
        .map(|i| {
            let h = fit.leverage[i];
            (df_error > 0 && mse > 0.0 && 1.0 - h > LEVERAGE_ONE).then(|| fit.residuals[i] / (mse * (1.0 - h)).sqrt()).and_then(finite)
        })
        .collect();
    let high_leverage = (3.0 * p as f64 / n as f64).min(0.99);
    let unusual: Vec<SurfaceUnusual> = (0..n)
        .filter_map(|i| {
            let large = standardized[i].is_some_and(|r| r.abs() > 2.0);
            let unusual_x = fit.leverage[i] > high_leverage;
            (large || unusual_x).then(|| SurfaceUnusual {
                row: rows[i],
                y: input.y[i],
                fit: fits[i],
                residual: residuals[i],
                standardized: standardized[i],
                large_residual: large,
                unusual_x,
            })
        })
        .collect();

    Ok(SurfaceOutput {
        n,
        rank: p,
        blocks: block_count,
        center_points,
        model,
        aliased,
        coefficients,
        s: s.and_then(back),
        r_squared,
        r_squared_adj,
        r_squared_pred,
        press,
        anova,
        equation,
        stationary,
        fits,
        residuals,
        standardized,
        leverage: fit.leverage.clone(),
        unusual,
    })
}
