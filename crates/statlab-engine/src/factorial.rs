//! Stat › DOE › Factorial design › Analyze factorial design: a response on the factors of a
//! 2-level design in coded units (−1 low, +1 high, 0 at a center point), with blocks and center
//! points, by least squares in double-double (`statlab-core`'s `least_squares.rs`).
//!
//! - The model: the constant, the blocks (coded 1 at a block, −1 at the last, 0 elsewhere), the
//!   terms asked for (each a product of factors' coded columns), and the center points' indicator
//!   (curvature) when the design has corner runs and center points. A term whose column is a
//!   combination of the ones before it is aliased and left out, as the QR decomposition finds it.
//! - Each term's effect is twice its coefficient: the mean response at its high level less the
//!   mean at its low level, in a balanced design.
//! - The analysis of variance: the model, the blocks, each order of terms (linear, two-way, …)
//!   and each term by its adjusted sum of squares b'(V)⁻¹b over its columns' block V of (X'X)⁻¹,
//!   the curvature, the error with its lack of fit and pure error (rows of the same settings and
//!   block), and the total.
//! - With no degrees of freedom for error, Lenth's (1989) pseudo standard error judges the
//!   effects: s₀ = 1.5·median|e|, PSE = 1.5·median{|e| : |e| < 2.5s₀}, ME = t(1 − α/2, m/3)·PSE
//!   and SME = t(γ, m/3)·PSE, γ = (1 + (1 − α)^(1/m))/2, for m effects.
//! - The effects plots: each effect, or its t statistic (the standardized effect) when there is an
//!   error to judge it by, against the normal scores Φ⁻¹((i − 0.5)/m) of its rank and its absolute
//!   value against the half-normal scores Φ⁻¹(0.5 + 0.5(i − 0.5)/m).
//! - The alias chains: the effects up to three factors whose columns are the same as a term's, or
//!   its negative, over every row.
//! - The regression equation in uncoded units: each numeric factor's coded value is
//!   (x − m)/h, m its levels' midpoint and h half their distance; each combination of the text
//!   factors' levels has an equation of its own, and the blocks are averaged out.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::scipy::t_quantile;

use crate::EngineError;
use crate::anova::{f_sf, t_two_sided, unit_shift};
use crate::regression::AnovaLine;

/// The most factors a design can have.
pub const MOST_FACTORS: usize = 15;

/// The most terms a model can have.
pub const MOST_TERMS: usize = 255;

/// The most combinations of the text factors' levels that get an equation each.
pub const MOST_EQUATIONS: usize = 64;

/// The farthest a coded setting may lie from its factor's center, in half-ranges.
pub const MOST_CODED: f64 = 1e6;

/// A leverage this close to 1 is 1.
const LEVERAGE_ONE: f64 = 1e-12;

/// Effects within this share of each other are tied when the plots rank them.
const TIED: f64 = 1e-12;

/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FactorialInput {
    pub y: Vec<f64>,
    /// Each factor's coded value in each row: −1, +1, or 0 at a center point.
    pub factors: Vec<Vec<f64>>,
    /// Each numeric factor's low and high levels, for the equation in uncoded units (none for a
    /// text factor).
    #[serde(default)]
    pub ranges: Vec<Option<[f64; 2]>>,
    /// Each row's block, from 0.
    #[serde(default)]
    pub blocks: Option<Vec<usize>>,
    /// Each term's factors, in order.
    pub terms: Vec<Vec<usize>>,
    /// Whether to fit the center points' indicator, when there are corner runs and center points.
    #[serde(default = "yes")]
    pub curvature: bool,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    /// Each row's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
    /// Analyze screening design (`screening.rs`): a term may be a factor's square (a factor
    /// twice), a run may have some factors at their center and others not, as a definitive
    /// screening design's have, there may be as many factors as a Plackett-Burman design takes,
    /// and no term at all when none was chosen.
    #[serde(default)]
    pub squares: bool,
}

fn yes() -> bool {
    true
}

fn default_alpha() -> f64 {
    0.05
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
    /// The center points' indicator.
    CenterPoint,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FactorialCoefficient {
    #[serde(flatten)]
    pub source: Source,
    /// Twice the coefficient, for a term.
    pub effect: Option<f64>,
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
    /// The terms of an order: 1 linear, 2 two-way and on.
    Order {
        order: usize,
    },
    Term {
        term: usize,
    },
    /// The factors' squares (Analyze screening design).
    Squares,
    Curvature,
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

/// An effect of the factors and its sign in an alias chain.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Alias {
    pub factors: Vec<usize>,
    /// +1 when the columns are the same, −1 when one is the other's negative.
    pub sign: i8,
}

/// A term fitted and the other effects of up to three factors that share its column.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AliasChain {
    pub term: usize,
    pub aliases: Vec<Alias>,
}

/// A term left out, and the terms fitted before it whose columns it repeats (none when it is a
/// combination of several).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Aliased {
    pub term: usize,
    pub with: Option<usize>,
    pub sign: i8,
    /// Confounded with the blocks: the term's column is the same within each block, so the
    /// blocks' columns hold it.
    pub blocks: bool,
}

/// An effect as the effects plots draw it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectPoint {
    pub term: usize,
    pub effect: f64,
    /// Its t statistic, when there is an error to judge it by.
    pub standardized: Option<f64>,
    /// The normal score of its rank among the effects (or standardized effects), smallest first.
    pub normal_score: f64,
    /// The half-normal score of its absolute value's rank.
    pub half_normal_score: f64,
    pub significant: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lenth {
    pub pse: f64,
    /// The margin of error and the simultaneous margin of error.
    pub me: f64,
    pub sme: f64,
    /// m/3.
    pub df: f64,
}

/// A term of an equation in uncoded units: the numeric factors it multiplies (none for the
/// constant) and its coefficient.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UncodedTerm {
    pub factors: Vec<usize>,
    pub coefficient: f64,
}

/// The equation in uncoded units at one combination of the text factors' levels (each text
/// factor's coded level, −1 or +1, in the order of the factors).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UncodedEquation {
    pub levels: Vec<i8>,
    pub terms: Vec<UncodedTerm>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FactorialUnusual {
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
pub struct FactorialOutput {
    pub n: usize,
    pub rank: usize,
    pub corner_points: usize,
    pub center_points: usize,
    pub blocks: usize,
    /// The runs with a factor off its planned levels (coded other than −1, 0 or +1).
    pub botched: usize,
    /// The terms fitted, by their place among the terms given.
    pub model: Vec<usize>,
    pub coefficients: Vec<FactorialCoefficient>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub press: Option<f64>,
    pub anova: Vec<AnovaRow>,
    pub aliased: Vec<Aliased>,
    pub aliases: Vec<AliasChain>,
    pub effects: Vec<EffectPoint>,
    /// The t critical value t(1 − α/2, error df) the standardized effects are judged by.
    pub critical: Option<f64>,
    pub lenth: Option<Lenth>,
    pub equations: Vec<UncodedEquation>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<f64>,
    pub unusual: Vec<FactorialUnusual>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The median of values (not empty).
fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    if n % 2 == 1 { values[n / 2] } else { (values[n / 2 - 1] + values[n / 2]) / 2.0 }
}

/// Lenth's pseudo standard error and margins of error of m effects.
pub fn lenth(effects: &[f64], alpha: f64) -> Option<Lenth> {
    let m = effects.len();
    if m < 2 {
        return None;
    }
    let mut absolute: Vec<f64> = effects.iter().map(|e| e.abs()).collect();
    let s0 = 1.5 * median(&mut absolute.clone());
    let mut small: Vec<f64> = absolute.iter().copied().filter(|&e| e < 2.5 * s0).collect();
    let pse = if small.is_empty() { 1.5 * median(&mut absolute) } else { 1.5 * median(&mut small) };
    let df = m as f64 / 3.0;
    let gamma = (1.0 + (1.0 - alpha).powf(1.0 / m as f64)) / 2.0;
    let me = -t_quantile(alpha / 2.0, df) * pse;
    let sme = -t_quantile(1.0 - gamma, df) * pse;
    Some(Lenth { pse, me, sme, df })
}

/// Whether a term is a factor's square.
fn is_square(term: &[usize]) -> bool {
    matches!(term, [a, b] if a == b)
}

/// The value of a column at row i: the product of its factors' coded values.
fn product(factors: &[Vec<f64>], term: &[usize], i: usize) -> f64 {
    term.iter().map(|&f| factors[f][i]).product()
}

/// Each plotted effect's normal score and half-normal score, from its rank among the effects and
/// its absolute value's rank among theirs; values within 1e-12 of each other are tied, as they are
/// on paper, and taken in the terms' order.
pub fn effect_scores(plotted: &[f64]) -> Vec<(f64, f64)> {
    let m = plotted.len() as f64;
    let rank_of = |values: &[f64], i: usize| -> usize {
        let v = values[i];
        let tied = |w: f64| (w - v).abs() <= TIED * w.abs().max(v.abs());
        values.iter().enumerate().filter(|&(j, &w)| if tied(w) { j < i } else { w < v }).count()
    };
    let absolute: Vec<f64> = plotted.iter().map(|v| v.abs()).collect();
    (0..plotted.len())
        .map(|i| {
            (normal_inv_cdf((rank_of(plotted, i) as f64 + 0.5) / m), normal_inv_cdf(0.5 + 0.5 * (rank_of(&absolute, i) as f64 + 0.5) / m))
        })
        .collect()
}

/// The equations in uncoded units at each combination of the text factors' levels (those with no
/// range), from the constant (`None`) and each term's coded coefficient as reported; none when no
/// ranges are given or the combinations are too many.
pub fn uncoded_equations(
    k: usize,
    terms: &[Vec<usize>],
    ranges: &[Option<[f64; 2]>],
    reported: &[(Option<usize>, f64)],
) -> Vec<UncodedEquation> {
    let text: Vec<usize> = (0..k).filter(|&f| ranges.get(f).is_none_or(Option::is_none)).collect();
    if ranges.is_empty() || (1usize << text.len()) > MOST_EQUATIONS {
        return Vec::new();
    }
    (0..1usize << text.len())
        .map(|combo| {
            let levels: Vec<i8> = (0..text.len()).map(|b| if combo >> b & 1 == 1 { 1 } else { -1 }).collect();
            // Summed in double-double from the coefficients as reported, since the uncoded
            // constant can be a small difference of large products of the midpoints.
            let mut sums: Vec<(Vec<usize>, Dd)> = vec![(Vec::new(), Dd::ZERO)];
            let mut add = |factors: Vec<usize>, value: Dd| match sums.iter_mut().find(|t| t.0 == factors) {
                Some(t) => t.1 = t.1 + value,
                None => sums.push((factors, value)),
            };
            for &(term, coefficient) in reported {
                let Some(term) = term else {
                    add(Vec::new(), Dd::new(coefficient));
                    continue;
                };
                let mut sign = 1.0;
                let mut numeric: Vec<(usize, Dd, Dd)> = Vec::new();
                for &f in &terms[term] {
                    match ranges[f] {
                        Some([low, high]) => {
                            let (low, high) = (Dd::new(low), Dd::new(high));
                            numeric.push((f, (low + high) * Dd::new(0.5), (high - low) * Dd::new(0.5)));
                        }
                        None => {
                            let place = text.iter().position(|&t| t == f).unwrap_or(0);
                            sign *= f64::from(levels[place]);
                        }
                    }
                }
                // ∏ (x − m)/h = Σ over subsets S: ∏_{S} x/h · ∏_{not S} (−m/h).
                for subset in 0..1usize << numeric.len() {
                    let mut value = Dd::new(sign * coefficient);
                    let mut factors = Vec::new();
                    for (b, &(f, mid, half)) in numeric.iter().enumerate() {
                        if subset >> b & 1 == 1 {
                            value = value / half;
                            factors.push(f);
                        } else {
                            value = Dd::ZERO - value * mid / half;
                        }
                    }
                    add(factors, value);
                }
            }
            let mut terms: Vec<UncodedTerm> =
                sums.into_iter().map(|(factors, value)| UncodedTerm { factors, coefficient: value.to_f64() }).collect();
            terms.sort_by(|a, b| a.factors.len().cmp(&b.factors.len()).then_with(|| a.factors.cmp(&b.factors)));
            UncodedEquation { levels, terms }
        })
        .collect()
}

pub fn analyze_factorial(input: &FactorialInput) -> Result<FactorialOutput, EngineError> {
    let n = input.y.len();
    let k = input.factors.len();
    let most_factors = if input.squares { crate::screening::MOST_SCREENED } else { MOST_FACTORS };
    if k == 0 || k > most_factors {
        return Err(EngineError::new(format!("Give from 1 to {most_factors} factors.")));
    }
    if input.factors.iter().any(|f| f.len() != n) {
        return Err(EngineError::new("Every factor needs a value in every row."));
    }
    if !input.ranges.is_empty() && input.ranges.len() != k {
        return Err(EngineError::new("Give each factor's levels, or none."));
    }
    if input.y.iter().any(|v| !v.is_finite()) {
        return Err(EngineError::new("Every response must be a finite number."));
    }
    if !(input.alpha > 0.0 && input.alpha < 1.0) {
        return Err(EngineError::new("The significance level must be between 0 and 1."));
    }
    for (j, factor) in input.factors.iter().enumerate() {
        if factor.iter().any(|v| !v.is_finite() || v.abs() > MOST_CODED) {
            return Err(EngineError::new(format!(
                "Factor {} must be coded as a finite number within {MOST_CODED} of its center (−1 low, +1 high).",
                j + 1
            )));
        }
        if !(factor.iter().any(|&v| v < 0.0) && factor.iter().any(|&v| v > 0.0)) {
            return Err(EngineError::new(format!("Factor {} needs runs at both its low and its high level.", j + 1)));
        }
    }
    // A run off its planned levels (a botched run) is coded as it was set, not −1 or +1.
    let botched = (0..n).filter(|&i| input.factors.iter().any(|f| f[i] != -1.0 && f[i] != 0.0 && f[i] != 1.0)).count();
    if (input.terms.is_empty() && !input.squares) || input.terms.len() > MOST_TERMS {
        return Err(EngineError::new(format!("Give from 1 to {MOST_TERMS} terms.")));
    }
    for (t, term) in input.terms.iter().enumerate() {
        let square = input.squares && is_square(term);
        if term.is_empty() || (term.windows(2).any(|w| w[0] >= w[1]) && !square) || term.iter().any(|&f| f >= k) {
            return Err(EngineError::new("Each term must name different factors, in order."));
        }
        if input.terms[..t].contains(term) {
            return Err(EngineError::new("A term is given twice."));
        }
    }
    // The center points: every factor at 0; a row with only some factors at 0 and the others at
    // their levels is not a 2-level run.
    let center: Vec<bool> = (0..n).map(|i| input.factors.iter().all(|f| f[i] == 0.0)).collect();
    if let Some(i) = (0..n).filter(|_| !input.squares).find(|&i| {
        !center[i] && input.factors.iter().any(|f| f[i] == 0.0) && input.factors.iter().all(|f| f[i].abs() == 1.0 || f[i] == 0.0)
    }) {
        let row = input.rows.get(i).copied().unwrap_or(i + 1);
        return Err(EngineError::new(format!(
            "Row {row} has some factors at their center and others not: a 2-level design has corner runs and center points only."
        )));
    }
    let center_points = center.iter().filter(|&&c| c).count();
    let corner_points = n - center_points;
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

    // The design matrix: the constant, the blocks, the terms, the center points.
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
        values.push((0..n).map(|i| product(&input.factors, term, i)).collect());
    }
    let curvature = input.curvature && center_points > 0 && corner_points > 0;
    if curvature {
        sources.push(Source::CenterPoint);
        values.push(center.iter().map(|&c| f64::from(u8::from(c))).collect());
    }
    let sy = unit_shift(&input.y);
    let ys: Vec<f64> = input.y.iter().map(|&v| ldexp(v, sy)).collect();
    // Each term's products in double-double, so a run off its levels keeps its digits.
    let columns: Vec<Vec<Dd>> = sources
        .iter()
        .zip(&values)
        .map(|(source, column)| match source {
            Source::Term { term } => {
                (0..n).map(|i| input.terms[*term].iter().fold(Dd::new(1.0), |product, &f| product * Dd::new(input.factors[f][i]))).collect()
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
    let coefficients: Vec<FactorialCoefficient> = sources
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
            let effect = matches!(source, Source::Term { .. }).then_some(2.0 * coefficient).and_then(finite);
            FactorialCoefficient { source: source.clone(), effect, coefficient, se, t, p: pv, vif: vif.and_then(finite) }
        })
        .collect();
    let model: Vec<usize> = sources
        .iter()
        .enumerate()
        .filter_map(|(j, source)| match source {
            Source::Term { term } if !fit.aliased[j] => Some(*term),
            _ => None,
        })
        .collect();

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
        line(own.len(), fit.adjusted_ss(&own).max(0.0))
    };
    let column_of = |wanted: &dyn Fn(&Source) -> bool| -> Vec<usize> { (0..sources.len()).filter(|&j| wanted(&sources[j])).collect() };
    let mut anova = vec![AnovaRow { source: SourceLine::Model, line: line(p - 1, (fit.sst - sse).max(0.0)) }];
    if block_count > 1 {
        anova.push(AnovaRow { source: SourceLine::Blocks, line: group(&column_of(&|s| matches!(s, Source::Block { .. }))) });
    }
    let highest = input.terms.iter().map(Vec::len).max().unwrap_or(0);
    // The squares, when there are any, come between the linear terms and the interactions.
    for (order, squares) in (1..=highest).flat_map(|order| [(order, false), (order, true)]) {
        let of_order = |term: &[usize]| if squares { order == 1 && is_square(term) } else { term.len() == order && !is_square(term) };
        let own = column_of(&|s| matches!(s, Source::Term { term } if of_order(&input.terms[*term])));
        if own.iter().all(|&j| fit.aliased[j]) {
            continue;
        }
        let source = if squares { SourceLine::Squares } else { SourceLine::Order { order } };
        anova.push(AnovaRow { source, line: group(&own) });
        for &j in &own {
            if let Source::Term { term } = sources[j]
                && !fit.aliased[j]
            {
                anova.push(AnovaRow { source: SourceLine::Term { term }, line: group(&[j]) });
            }
        }
    }
    if curvature {
        anova.push(AnovaRow { source: SourceLine::Curvature, line: group(&column_of(&|s| matches!(s, Source::CenterPoint))) });
    }
    // The error has no test of its own.
    anova.push(AnovaRow { source: SourceLine::Error, line: AnovaLine { f: None, p: None, ..line(df_error, sse) } });
    // Pure error: rows of the same settings and block.
    // Exactly the same settings: a botched run repeats no other run.
    let key = |i: usize| -> Vec<u64> {
        let mut key: Vec<u64> = input.factors.iter().map(|f| (f[i] + 0.0).to_bits()).collect();
        key.push(input.blocks.as_ref().map_or(0, |b| b[i] as u64));
        key
    };
    let mut groups: Vec<(Vec<u64>, Vec<f64>)> = Vec::new();
    for (i, &y) in ys.iter().enumerate() {
        let key = key(i);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, ys)) => ys.push(y),
            None => groups.push((key, vec![y])),
        }
    }
    let df_pure = n - groups.len();
    if df_pure > 0 && df_error > df_pure {
        // In double-double, since the lack of fit is the error less this and may cancel.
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
    let fixed = fit.unleveraged.iter().any(|&rest| rest <= LEVERAGE_ONE);
    let press_scaled =
        (!fixed).then(|| if sse == 0.0 { 0.0 } else { (0..n).map(|i| (fit.residuals[i] / fit.unleveraged[i]).powi(2)).sum::<f64>() });
    let r_squared_pred = press_scaled.filter(|_| sst > 0.0).map(|press| 1.0 - press / sst);
    let press = press_scaled.and_then(squares);

    // Which terms were left out, and whose columns they repeat.
    let same = |a: &[f64], b: &[f64]| -> Option<i8> {
        if a == b {
            Some(1)
        } else if a.iter().zip(b).all(|(x, y)| *x == -*y) {
            Some(-1)
        } else {
            None
        }
    };
    let aliased: Vec<Aliased> = sources
        .iter()
        .enumerate()
        .filter_map(|(j, source)| match source {
            Source::Term { term } if fit.aliased[j] => {
                let found = (0..j).find_map(|i| match sources[i] {
                    Source::Term { term: other } if !fit.aliased[i] => same(&values[j], &values[i]).map(|sign| (other, sign)),
                    _ => None,
                });
                let blocks = found.is_none()
                    && input
                        .blocks
                        .as_ref()
                        .is_some_and(|blocks| (0..n).all(|i| (0..i).all(|h| blocks[h] != blocks[i] || values[j][h] == values[j][i])));
                Some(Aliased { term: *term, with: found.map(|f| f.0), sign: found.map_or(1, |f| f.1), blocks })
            }
            _ => None,
        })
        .collect();

    // The alias chains of the terms fitted among the effects of up to three factors.
    let mut candidates: Vec<Vec<usize>> = Vec::new();
    for a in 0..k {
        candidates.push(vec![a]);
    }
    for a in 0..k {
        for b in a + 1..k {
            candidates.push(vec![a, b]);
        }
    }
    for a in 0..k {
        for b in a + 1..k {
            for c in b + 1..k {
                candidates.push(vec![a, b, c]);
            }
        }
    }
    let aliases: Vec<AliasChain> = model
        .iter()
        .filter_map(|&t| {
            let own: Vec<f64> = (0..n).map(|i| product(&input.factors, &input.terms[t], i)).collect();
            let chain: Vec<Alias> = candidates
                .iter()
                .filter(|c| **c != input.terms[t])
                .filter_map(|c| {
                    let column: Vec<f64> = (0..n).map(|i| product(&input.factors, c, i)).collect();
                    same(&column, &own).map(|sign| Alias { factors: c.clone(), sign })
                })
                .collect();
            (!chain.is_empty()).then_some(AliasChain { term: t, aliases: chain })
        })
        .collect();

    // The effects, Lenth's margins or the t critical value, and the plots' scores.
    let term_coefficients: Vec<&FactorialCoefficient> =
        coefficients.iter().filter(|c| matches!(c.source, Source::Term { .. }) && c.effect.is_some()).collect();
    let effect_values: Vec<f64> = term_coefficients.iter().filter_map(|c| c.effect).collect();
    let judged = df_error > 0 && mse > 0.0;
    let lenth = if judged { None } else { lenth(&effect_values, input.alpha) };
    let critical = judged.then(|| -t_quantile(input.alpha / 2.0, df_error as f64)).and_then(finite);
    let plotted: Vec<f64> = term_coefficients.iter().map(|c| if judged { c.t.unwrap_or(0.0) } else { c.effect.unwrap_or(0.0) }).collect();
    let scores = effect_scores(&plotted);
    let effects: Vec<EffectPoint> = term_coefficients
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let Source::Term { term } = c.source else { unreachable!() };
            let (normal_score, half_normal_score) = scores[i];
            let significant = if judged {
                c.p.is_some_and(|p| p < input.alpha)
            } else {
                lenth.as_ref().is_some_and(|l| c.effect.is_some_and(|e| e.abs() > l.me))
            };
            EffectPoint {
                term,
                effect: c.effect.unwrap_or(0.0),
                standardized: judged.then_some(c.t).flatten(),
                normal_score,
                half_normal_score,
                significant,
            }
        })
        .collect();

    // The equations in uncoded units, at each combination of the text factors' levels.
    let reported: Vec<(Option<usize>, f64)> = coefficients
        .iter()
        .filter_map(|c| match c.source {
            Source::Constant => Some((None, c.coefficient)),
            Source::Term { term } => Some((Some(term), c.coefficient)),
            Source::Block { .. } | Source::CenterPoint => None,
        })
        .collect();
    let equations = uncoded_equations(k, &input.terms, &input.ranges, &reported);

    // Each row's fit, residual and standardized residual, and the unusual rows.
    let standardized: Vec<Option<f64>> = (0..n)
        .map(|i| {
            let rest = fit.unleveraged[i];
            s.filter(|&s| s > 0.0 && rest > LEVERAGE_ONE).map(|s| fit.residuals[i] / (s * rest.sqrt())).and_then(finite)
        })
        .collect();
    let high_leverage = (3.0 * p as f64 / n as f64).min(0.99);
    let mut unusual = Vec::new();
    for (i, &standardized) in standardized.iter().enumerate() {
        let large_residual = standardized.is_some_and(|r| r.abs() > 2.0);
        let unusual_x = fit.leverage[i] > high_leverage;
        if large_residual || unusual_x {
            unusual.push(FactorialUnusual {
                row: rows[i],
                y: input.y[i],
                fit: back(fit.fitted[i]),
                residual: back(fit.residuals[i]),
                standardized,
                large_residual,
                unusual_x,
            });
        }
    }

    Ok(FactorialOutput {
        n,
        rank: p,
        corner_points,
        center_points,
        blocks: block_count,
        botched,
        model,
        coefficients,
        s: s.and_then(back),
        r_squared,
        r_squared_adj,
        r_squared_pred,
        press,
        anova,
        aliased,
        aliases,
        effects,
        critical,
        lenth,
        equations,
        fits: fit.fitted.iter().map(|&v| back(v)).collect(),
        residuals: fit.residuals.iter().map(|&v| back(v)).collect(),
        standardized,
        leverage: fit.leverage.clone(),
        unusual,
    })
}
