//! Stat › DOE › Mixture design › Analyze mixture design: a response on the proportions of a
//! blend's components by Scheffé's polynomials, by least squares in double-double
//! (`statlab-core`'s `least_squares.rs`), as Cornell's Experiments with Mixtures (3rd ed.,
//! chapters 2 and 3) and Montgomery's Design and Analysis of Experiments (8th ed., section 11.6)
//! fit them.
//!
//! - The proportions: each run's amounts divided by the run's own total, so the components add up
//!   to 1; every run must have about the same total (within half a percent of the first's).
//! - Pseudo-components, when asked: Lᵢ the smallest proportion of component i in the runs and
//!   zᵢ = (xᵢ − Lᵢ)/(1 − ΣL), which add up to 1 too; the model is fitted on the z's.
//! - The model, with no constant (the linear terms hold it, since the proportions add up to 1):
//!   the linear terms xᵢ, the quadratic xᵢxⱼ, the full cubic's xᵢxⱼ(xᵢ − xⱼ) and the special
//!   cubic's xᵢxⱼxₖ, as the model asks, and the blocks coded 1 at a block, −1 at the last and 0
//!   elsewhere. A column that is a combination of the ones before it is aliased and left out.
//! - The analysis of variance: the regression (SST about the mean less SSE), the blocks and each
//!   group of nonlinear terms and each nonlinear term by its adjusted sum of squares b'V⁻¹b over its
//!   columns' block V of (X'X)⁻¹; the linear terms by the test that their coefficients are all
//!   equal, the error gained when a constant takes their place;
//!   the error with its lack of fit and pure error (runs of the same proportions and block), and the
//!   total.
//! - The coefficients: each with its standard error; the nonlinear ones with their t tests (a
//!   linear coefficient is the response of the pure component, not an effect to test against 0).
//! - Cox's response trace: from the reference blend s (the average of the different blends run),
//!   each component moved by Δ with the others moved in proportion to their shares,
//!   xᵢ = sᵢ + Δ and xⱼ = sⱼ − Δ·sⱼ/(1 − sᵢ), over the Δ that keep every component within the
//!   proportions the runs took; the fit along each, from the coefficients as reported.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::anova::{f_sf, t_two_sided, unit_shift};
use crate::regression::AnovaLine;

/// The fewest and the most components a mixture can have.
pub const FEWEST_COMPONENTS: usize = 2;
pub const MOST_COMPONENTS: usize = 10;

/// How far a run's total may be from the first run's, as a share of it.
pub const TOTAL_TOLERANCE: f64 = 0.005;

/// The points along each response trace.
pub const TRACE_POINTS: usize = 31;

/// A leverage this close to 1 is 1.
const LEVERAGE_ONE: f64 = 1e-12;

/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

/// Scheffé's models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MixtureModel {
    Linear,
    Quadratic,
    SpecialCubic,
    FullCubic,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MixtureInput {
    pub y: Vec<f64>,
    /// Each component's amount in each run, in its own units.
    pub components: Vec<Vec<f64>>,
    pub model: MixtureModel,
    /// Whether to fit on the pseudo-components.
    #[serde(default)]
    pub pseudo: bool,
    /// Each run's block, from 0.
    #[serde(default)]
    pub blocks: Option<Vec<usize>>,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    /// Each run's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
}

fn default_alpha() -> f64 {
    0.05
}

/// A term of Scheffé's polynomial: the product of its components' proportions, times the
/// difference of the first two's for a full cubic term.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixtureTerm {
    pub components: Vec<usize>,
    pub difference: bool,
}

/// The kind of a term.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermKind {
    Linear,
    Quadratic,
    FullCubic,
    SpecialCubic,
}

impl MixtureTerm {
    pub fn kind(&self) -> TermKind {
        match (self.components.len(), self.difference) {
            (1, _) => TermKind::Linear,
            (2, false) => TermKind::Quadratic,
            (2, true) => TermKind::FullCubic,
            _ => TermKind::SpecialCubic,
        }
    }
}

/// The terms of a model of q components: the linear terms, the quadratic, then the full cubic's
/// differences and the special cubic's products of three.
pub fn mixture_terms(q: usize, model: MixtureModel) -> Vec<MixtureTerm> {
    let term = |components: Vec<usize>, difference: bool| MixtureTerm { components, difference };
    let mut terms: Vec<MixtureTerm> = (0..q).map(|a| term(vec![a], false)).collect();
    if model == MixtureModel::Linear {
        return terms;
    }
    let pairs: Vec<(usize, usize)> = (0..q).flat_map(|a| (a + 1..q).map(move |b| (a, b))).collect();
    terms.extend(pairs.iter().map(|&(a, b)| term(vec![a, b], false)));
    if model == MixtureModel::FullCubic {
        terms.extend(pairs.iter().map(|&(a, b)| term(vec![a, b], true)));
    }
    if matches!(model, MixtureModel::SpecialCubic | MixtureModel::FullCubic) {
        for a in 0..q {
            for b in a + 1..q {
                terms.extend((b + 1..q).map(|c| term(vec![a, b, c], false)));
            }
        }
    }
    terms
}

/// Below this, two components' shares of a blend are the same share and their difference is 0: on
/// pseudo-components, (xᵢ − L)/(1 − ΣL) leaves rounding of about 1e-33 where two shares are equal,
/// a column the least squares would otherwise keep and blow up by 1e32 (M4 review 9).
const SAME_SHARE: f64 = 1e-12;

/// Two runs whose every proportion is within this of the other's are the same blend.
const SAME_BLEND: f64 = 1e-9;

/// A term's value at a blend.
fn term_value(term: &MixtureTerm, z: &[Dd]) -> Dd {
    let product = term.components.iter().fold(Dd::ONE, |acc, &c| acc * z[c]);
    if !term.difference {
        return product;
    }
    let difference = z[term.components[0]] - z[term.components[1]];
    if difference.hi.abs() < SAME_SHARE { Dd::ZERO } else { product * difference }
}

/// What a coefficient belongs to.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Source {
    /// A term, by its place among the model's terms.
    Term { term: usize },
    /// A block's column (the block from 0; the last has none).
    Block { block: usize },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixtureCoefficient {
    #[serde(flatten)]
    pub source: Source,
    pub coefficient: f64,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
}

/// A line of the analysis of variance.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum SourceLine {
    Regression,
    Blocks,
    Linear,
    Quadratic,
    FullCubic,
    SpecialCubic,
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

/// The fit along one component's trace: each deviation Δ from the reference blend and the fit
/// there.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Trace {
    pub deviation: Vec<f64>,
    pub fit: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixtureUnusual {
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
pub struct MixtureOutput {
    pub n: usize,
    pub rank: usize,
    pub blocks: usize,
    /// The runs' total (the first run's).
    pub total: f64,
    /// The different blends run.
    pub blends: usize,
    /// Whether the fit is on pseudo-components, each component's lower limit L as a proportion
    /// and 1 − ΣL.
    pub pseudo: bool,
    pub lower: Vec<f64>,
    pub scale: f64,
    pub terms: Vec<MixtureTerm>,
    /// The terms fitted, and those left out, by their place among the terms.
    pub model: Vec<usize>,
    pub aliased: Vec<usize>,
    pub coefficients: Vec<MixtureCoefficient>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub press: Option<f64>,
    pub anova: Vec<AnovaRow>,
    /// The reference blend of the response trace, in proportions, and each component's trace.
    pub reference: Vec<f64>,
    pub trace: Vec<Trace>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<f64>,
    pub unusual: Vec<MixtureUnusual>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The smaller of two double-doubles.
fn smaller(a: Dd, b: Dd) -> Dd {
    if (a - b).hi < 0.0 { a } else { b }
}

/// The larger of two double-doubles.
fn larger(a: Dd, b: Dd) -> Dd {
    if (a - b).hi > 0.0 { a } else { b }
}

pub fn analyze_mixture(input: &MixtureInput) -> Result<MixtureOutput, EngineError> {
    let n = input.y.len();
    let q = input.components.len();
    if !(FEWEST_COMPONENTS..=MOST_COMPONENTS).contains(&q) {
        return Err(EngineError::new(format!("Give from {FEWEST_COMPONENTS} to {MOST_COMPONENTS} components.")));
    }
    if input.components.iter().any(|c| c.len() != n) {
        return Err(EngineError::new("Every component needs an amount in every run."));
    }
    if input.y.iter().any(|v| !v.is_finite()) || input.components.iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("Every response and amount must be a finite number."));
    }
    if input.components.iter().flatten().any(|&v| v < 0.0) {
        return Err(EngineError::new("An amount cannot be below 0."));
    }
    if !(input.alpha > 0.0 && input.alpha < 1.0) {
        return Err(EngineError::new("The significance level must be between 0 and 1."));
    }
    if q < 3 && matches!(input.model, MixtureModel::SpecialCubic) {
        return Err(EngineError::new("The special cubic model needs at least three components."));
    }
    let terms = mixture_terms(q, input.model);
    // As many runs as terms fits every coefficient with no error left (a saturated design, which
    // the story says cannot be judged); fewer cannot.
    if n < terms.len() {
        return Err(EngineError::new(format!("The model has {} terms, so the design needs at least {} runs.", terms.len(), terms.len())));
    }
    let block_count = match &input.blocks {
        Some(blocks) => {
            if blocks.len() != n {
                return Err(EngineError::new("Every run needs a block."));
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

    // Each run's total and proportions.
    let totals: Vec<Dd> = (0..n).map(|i| sum(input.components.iter().map(|c| Dd::new(c[i])))).collect();
    let first = totals[0].to_f64();
    for (i, total) in totals.iter().enumerate() {
        let t = total.to_f64();
        if !t.is_finite() {
            return Err(EngineError::new(format!("The components of run {} add up to more than the largest number there is.", rows[i])));
        }
        if t <= 0.0 {
            return Err(EngineError::new(format!("The components of run {} add up to {t}: every run needs some of them.", rows[i])));
        }
        if (t - first).abs() > TOTAL_TOLERANCE * first {
            return Err(EngineError::new(format!(
                "Every run's components must add up to the same total: run {} adds up to {t} where run {} adds up to {first}.",
                rows[i], rows[0]
            )));
        }
    }
    let x: Vec<Vec<Dd>> = input.components.iter().map(|c| c.iter().zip(&totals).map(|(&a, &t)| Dd::new(a) / t).collect()).collect();
    // Each component's smallest and largest proportion.
    let low: Vec<Dd> = x.iter().map(|c| c.iter().copied().reduce(smaller).unwrap_or(Dd::ZERO)).collect();
    let high: Vec<Dd> = x.iter().map(|c| c.iter().copied().reduce(larger).unwrap_or(Dd::ZERO)).collect();
    for (j, (lo, hi)) in low.iter().zip(&high).enumerate() {
        if (*hi - *lo).hi <= 0.0 {
            return Err(EngineError::new(format!(
                "Component {} takes the same share of every blend, so the runs cannot tell what it does.",
                j + 1
            )));
        }
    }
    // The pseudo-components' lower limits and 1 − ΣL.
    let (lower, scale) = if input.pseudo { (low.clone(), Dd::ONE - sum(low.iter().copied())) } else { (vec![Dd::ZERO; q], Dd::ONE) };
    if scale.hi <= 0.0 {
        return Err(EngineError::new("The components' smallest shares add up to the whole blend, so there is nothing left to vary."));
    }
    let to_z = |xs: &[Dd]| -> Vec<Dd> { xs.iter().zip(&lower).map(|(&v, &l)| (v - l) / scale).collect() };
    let z: Vec<Vec<Dd>> = (0..n).map(|i| to_z(&x.iter().map(|c| c[i]).collect::<Vec<_>>())).collect();

    // The design matrix: the linear terms, the blocks, the nonlinear terms.
    let linear_count = q;
    let mut sources: Vec<Source> = (0..linear_count).map(|t| Source::Term { term: t }).collect();
    let mut columns: Vec<Vec<Dd>> = (0..linear_count).map(|t| z.iter().map(|row| term_value(&terms[t], row)).collect()).collect();
    if let Some(blocks) = &input.blocks {
        for b in 0..block_count.saturating_sub(1) {
            sources.push(Source::Block { block: b });
            columns.push(
                blocks
                    .iter()
                    .map(|&code| {
                        Dd::new(if code == b {
                            1.0
                        } else if code == block_count - 1 {
                            -1.0
                        } else {
                            0.0
                        })
                    })
                    .collect(),
            );
        }
    }
    for (t, term) in terms.iter().enumerate().skip(linear_count) {
        sources.push(Source::Term { term: t });
        columns.push(z.iter().map(|row| term_value(term, row)).collect());
    }
    let column_of = |t: usize| -> usize { sources.iter().position(|s| *s == Source::Term { term: t }).unwrap_or(0) };
    let sy = unit_shift(&input.y);
    let ys: Vec<f64> = input.y.iter().map(|&v| ldexp(v, sy)).collect();
    let mut fit = least_squares(&columns, &ys, None);
    // The total sum of squares about the mean (the fit has no constant column of its own).
    let mean = sum(ys.iter().map(|&v| Dd::new(v))) / Dd::new(n as f64);
    let sst = sum(ys.iter().map(|&v| (Dd::new(v) - mean).square())).to_f64();
    // A flat response is the same at every pure component exactly.
    if let Some(&level) = ys.first()
        && ys.iter().all(|&v| v == level)
    {
        for (j, b) in fit.coefficients.iter_mut().enumerate() {
            if !fit.aliased[j] {
                *b = if matches!(sources[j], Source::Term { term } if term < linear_count) { level } else { 0.0 };
            }
        }
        fit.sse = 0.0;
        fit.fitted.iter_mut().for_each(|f| *f = level);
        fit.residuals.iter_mut().for_each(|r| *r = 0.0);
    }
    let p = fit.rank;
    let sse = if fit.sse <= ROUNDING * sst || sst == 0.0 { 0.0 } else { fit.sse };
    let df_error = n - p;
    let mse = if df_error > 0 { sse / df_error as f64 } else { f64::NAN };
    let s = (df_error > 0).then(|| mse.sqrt());
    let inverse = fit.inverse();
    let back = |v: f64| finite(ldexp(v, -sy));
    let squares = |v: f64| finite(ldexp(v, -2 * sy));

    // The coefficients: the terms in their order, then the blocks.
    let mut order: Vec<usize> = (0..terms.len()).map(column_of).collect();
    order.extend((0..sources.len()).filter(|&j| matches!(sources[j], Source::Block { .. })));
    let coefficients: Vec<MixtureCoefficient> = order
        .iter()
        .filter(|&&j| !fit.aliased[j])
        .map(|&j| {
            let coefficient = ldexp(fit.coefficients[j], -sy);
            let se = s.filter(|_| inverse[j][j] >= 0.0).map(|s| ldexp(s * inverse[j][j].sqrt(), -sy)).and_then(finite);
            let tested = !matches!(sources[j], Source::Term { term } if term < linear_count);
            let t = se.filter(|&se| se > 0.0 && tested).map(|se| coefficient / se).and_then(finite);
            let pv = t.map(|t| t_two_sided(t, df_error as f64));
            MixtureCoefficient { source: sources[j].clone(), coefficient, se, t, p: pv }
        })
        .collect();
    let model: Vec<usize> = (0..terms.len()).filter(|&t| !fit.aliased[column_of(t)]).collect();
    let aliased: Vec<usize> = (0..terms.len()).filter(|&t| fit.aliased[column_of(t)]).collect();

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
    let mut anova = vec![AnovaRow { source: SourceLine::Regression, line: line(p - 1, (sst - sse).max(0.0)) }];
    if block_count > 1 {
        let own: Vec<usize> = (0..sources.len()).filter(|&j| matches!(sources[j], Source::Block { .. })).collect();
        anova.push(AnovaRow { source: SourceLine::Blocks, line: group(&own) });
    }
    // The linear terms: whether their coefficients all differ, by the error the fit gains when a
    // constant takes their place (the same as (Cb)'(CVC')⁻¹(Cb) with C the differences from the
    // last, but in double-double, so a response far from 0 keeps its digits).
    let kept_linear = (0..linear_count).filter(|&t| !fit.aliased[column_of(t)]).count();
    let linear_line = if kept_linear < 2 {
        line(0, 0.0)
    } else {
        let reduced: Vec<Vec<Dd>> = std::iter::once(vec![Dd::ONE; n])
            .chain((0..sources.len()).filter(|&j| j >= linear_count && !fit.aliased[j]).map(|j| columns[j].clone()))
            .collect();
        let without = least_squares(&reduced, &ys, None);
        line(kept_linear - 1, (without.sse - sse).max(0.0))
    };
    anova.push(AnovaRow { source: SourceLine::Linear, line: linear_line });
    for (kind, heading) in [
        (TermKind::Quadratic, SourceLine::Quadratic),
        (TermKind::FullCubic, SourceLine::FullCubic),
        (TermKind::SpecialCubic, SourceLine::SpecialCubic),
    ] {
        let own: Vec<usize> = (0..terms.len()).filter(|&t| terms[t].kind() == kind).map(column_of).collect();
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
    // Pure error: runs of the same blend and block, the blend by its proportions, so batches of
    // the same recipe weighed to slightly different totals repeat each other.
    // Proportions within 1e-9 of each other are the same: 29.964 g of 99.88 and 30.03 g of 100.1
    // are both 30%, which the doubles can miss by a unit in the last place (M4 review 9).
    type Blend = (Vec<f64>, usize);
    let mut groups: Vec<(Blend, Vec<f64>)> = Vec::new();
    for (i, &y) in ys.iter().enumerate() {
        let shares: Vec<f64> = x.iter().map(|c| c[i].to_f64()).collect();
        let block = input.blocks.as_ref().map_or(0, |b| b[i]);
        let same =
            |(other, other_block): &Blend| *other_block == block && other.iter().zip(&shares).all(|(a, b)| (a - b).abs() <= SAME_BLEND);
        match groups.iter_mut().find(|(k, _)| same(k)) {
            Some((_, ys)) => ys.push(y),
            None => groups.push(((shares, block), vec![y])),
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
    anova
        .push(AnovaRow { source: SourceLine::Total, line: AnovaLine { df: (n - 1) as f64, ss: squares(sst), ms: None, f: None, p: None } });

    // R² and its kin.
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

    // The response trace from the average of the different blends run.
    let mut blends: Vec<Vec<Dd>> = Vec::new();
    for i in 0..n {
        let blend: Vec<Dd> = x.iter().map(|c| c[i]).collect();
        if !blends.iter().any(|b| b.iter().zip(&blend).all(|(u, v)| u.hi == v.hi && u.lo == v.lo)) {
            blends.push(blend);
        }
    }
    let count = Dd::new(blends.len() as f64);
    let reference: Vec<f64> = (0..q).map(|j| (sum(blends.iter().map(|b| b[j])) / count).to_f64()).collect();
    let low_f: Vec<f64> = low.iter().map(|v| v.to_f64()).collect();
    let high_f: Vec<f64> = high.iter().map(|v| v.to_f64()).collect();
    // The coefficients as reported, 0 for a term left out.
    let reported: Vec<f64> =
        (0..terms.len()).map(|t| if fit.aliased[column_of(t)] { 0.0 } else { ldexp(fit.coefficients[column_of(t)], -sy) }).collect();
    let trace: Vec<Trace> = (0..q)
        .map(|i| {
            let si = reference[i];
            let rest = 1.0 - si;
            let mut lo = low_f[i] - si;
            let mut hi = high_f[i] - si;
            for j in 0..q {
                if j == i || reference[j] <= 0.0 {
                    continue;
                }
                // xⱼ = sⱼ − Δ·sⱼ/(1 − sᵢ) must stay within the shares component j took.
                hi = hi.min((reference[j] - low_f[j]) * rest / reference[j]);
                lo = lo.max((reference[j] - high_f[j]) * rest / reference[j]);
            }
            if lo.partial_cmp(&hi) != Some(std::cmp::Ordering::Less) || rest <= 0.0 {
                return Trace { deviation: Vec::new(), fit: Vec::new() };
            }
            let deviation: Vec<f64> = (0..TRACE_POINTS).map(|k| lo + (hi - lo) * k as f64 / (TRACE_POINTS - 1) as f64).collect();
            let fit: Vec<f64> = deviation
                .iter()
                .map(|&d| {
                    let (d, si, rest) = (Dd::new(d), Dd::new(si), Dd::new(rest));
                    let blend: Vec<Dd> =
                        (0..q).map(|j| if j == i { si + d } else { Dd::new(reference[j]) - d * Dd::new(reference[j]) / rest }).collect();
                    let zs = to_z(&blend);
                    sum(terms.iter().zip(&reported).map(|(term, &b)| term_value(term, &zs) * Dd::new(b))).to_f64()
                })
                .collect();
            Trace { deviation, fit }
        })
        .collect();

    // Each run's fit, residual and standardized residual, and the unusual runs.
    let fits: Vec<Option<f64>> = fit.fitted.iter().map(|&v| back(v)).collect();
    let residuals: Vec<Option<f64>> = fit.residuals.iter().map(|&v| back(if sse == 0.0 { 0.0 } else { v })).collect();
    let standardized: Vec<Option<f64>> = (0..n)
        .map(|i| {
            let rest = fit.unleveraged[i];
            (df_error > 0 && mse > 0.0 && rest > LEVERAGE_ONE).then(|| fit.residuals[i] / (mse * rest).sqrt()).and_then(finite)
        })
        .collect();
    let high_leverage = (3.0 * p as f64 / n as f64).min(0.99);
    let unusual: Vec<MixtureUnusual> = (0..n)
        .filter_map(|i| {
            let large = standardized[i].is_some_and(|r| r.abs() > 2.0);
            let unusual_x = fit.leverage[i] > high_leverage;
            (large || unusual_x).then(|| MixtureUnusual {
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

    Ok(MixtureOutput {
        n,
        rank: p,
        blocks: block_count,
        total: first,
        blends: blends.len(),
        pseudo: input.pseudo,
        lower: lower.iter().map(|v| v.to_f64()).collect(),
        scale: scale.to_f64(),
        terms,
        model,
        aliased,
        coefficients,
        s: s.and_then(back),
        r_squared,
        r_squared_adj,
        r_squared_pred,
        press,
        anova,
        reference,
        trace,
        fits,
        residuals,
        standardized,
        leverage: fit.leverage.clone(),
        unusual,
    })
}
