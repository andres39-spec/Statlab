//! Stat › DOE › Factorial design › Analyze binary response: the chance of an event in a 2-level
//! factorial or Plackett-Burman design, by maximum likelihood (`glm.rs`'s binary logistic
//! regression) on Analyze factorial design's model.
//!
//! - The model: the constant, the blocks (coded 1 at a block, −1 at the last, 0 elsewhere), the
//!   terms asked for (each a product of factors' coded columns), and the center points' indicator
//!   (curvature) when the design has corner runs and center points. The terms left out, and the
//!   alias chains, are Analyze factorial design's, which depend on the codes alone.
//! - Each term's effect is twice its coefficient: the change in the link (the log odds for the
//!   logit) from the low level to the high.
//! - The deviance table: the regression's likelihood ratio against the constant alone; the
//!   blocks', each order's and the curvature's, the deviance gained by fitting without them; each
//!   term's from `glm.rs`; the error, the deviance of the rows as given on n − p degrees of
//!   freedom; and the total.
//! - For the logit, the odds ratio from the low level to the high, e^(2b), of each factor whose
//!   main effect is in no interaction fitted, with its 100(1 − α)% interval.
//! - The effects plots: each term's z against the normal scores of its rank, and |z| against the
//!   half-normal scores, judged against z(1 − α/2).
//! - The equation of the link in uncoded units, as Analyze factorial design writes it.

use serde::{Deserialize, Serialize};
use statlab_core::pymath::normal_inv_cdf;

use crate::EngineError;
use crate::basic_tests::chi2_ge;
use crate::factorial::{
    AliasChain, Aliased, EffectPoint, FactorialInput, Source, UncodedEquation, analyze_factorial, effect_scores, uncoded_equations,
};
use crate::glm::{GlmInput, GlmOutput, GlmUnusual, Goodness, binary_logistic};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BinaryFactorialInput {
    /// Each run's events, 0 or 1 when there are no trials.
    pub y: Vec<f64>,
    #[serde(default)]
    pub trials: Option<Vec<f64>>,
    /// Each factor's coded value in each row: −1, +1, 0 at a center point, or as it was run.
    pub factors: Vec<Vec<f64>>,
    #[serde(default)]
    pub ranges: Vec<Option<[f64; 2]>>,
    #[serde(default)]
    pub blocks: Option<Vec<usize>>,
    pub terms: Vec<Vec<usize>>,
    #[serde(default = "yes")]
    pub curvature: bool,
    /// "logit" (the default), "normit" or "gompit".
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    #[serde(default)]
    pub rows: Vec<usize>,
}

fn yes() -> bool {
    true
}

fn default_alpha() -> f64 {
    0.05
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BinaryCoefficient {
    #[serde(flatten)]
    pub source: Source,
    /// Twice the coefficient, for a term.
    pub effect: Option<f64>,
    pub coefficient: Option<f64>,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
    pub vif: Option<f64>,
}

/// What a line of the deviance table is.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DevianceSource {
    Regression,
    Blocks,
    Order { order: usize },
    Term { term: usize },
    Curvature,
    Error,
    Total,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevianceLine {
    #[serde(flatten)]
    pub source: DevianceSource,
    pub df: usize,
    /// The deviance gained by fitting without these terms (the likelihood-ratio chi-square), or
    /// the error's and the total's deviance.
    pub deviance: Option<f64>,
    pub mean: Option<f64>,
    pub p: Option<f64>,
}

/// A factor's odds ratio from its low level to its high, with its interval.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OddsRatio {
    pub factor: usize,
    pub ratio: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BinaryFactorialOutput {
    pub n: usize,
    pub patterns: usize,
    pub rank: usize,
    pub link: String,
    pub events: Option<f64>,
    pub trials: Option<f64>,
    pub corner_points: usize,
    pub center_points: usize,
    pub blocks: usize,
    pub botched: usize,
    pub model: Vec<usize>,
    pub coefficients: Vec<BinaryCoefficient>,
    pub odds_ratios: Vec<OddsRatio>,
    pub deviance: Option<f64>,
    pub null_deviance: Option<f64>,
    pub deviance_r_squared: Option<f64>,
    pub deviance_r_squared_adj: Option<f64>,
    pub log_likelihood: Option<f64>,
    pub aic: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
    pub auc: Option<f64>,
    pub table: Vec<DevianceLine>,
    pub goodness: Goodness,
    pub aliased: Vec<Aliased>,
    pub aliases: Vec<AliasChain>,
    pub effects: Vec<EffectPoint>,
    /// z(1 − α/2), the line the standardized effects are judged by.
    pub critical: Option<f64>,
    pub equations: Vec<UncodedEquation>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<Option<f64>>,
    pub unusual: Vec<GlmUnusual>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

pub fn analyze_binary(input: &BinaryFactorialInput) -> Result<BinaryFactorialOutput, EngineError> {
    let n = input.y.len();
    if input.trials.as_ref().is_some_and(|t| t.len() != n) {
        return Err(EngineError::new("The events and the trials must have the same number of values."));
    }
    if !(input.alpha > 0.0 && input.alpha < 1.0) {
        return Err(EngineError::new("The significance level must be between 0 and 1."));
    }
    // The design's structure (its counts, the terms left out and their alias chains) is Analyze
    // factorial design's, which depends on the codes alone: on each run's share of events.
    let shares: Vec<f64> = (0..n).map(|i| input.y[i] / input.trials.as_ref().map_or(1.0, |t| t[i])).collect();
    let structure = analyze_factorial(&FactorialInput {
        y: shares.iter().map(|&v| if v.is_finite() { v } else { 0.0 }).collect(),
        factors: input.factors.clone(),
        ranges: input.ranges.clone(),
        blocks: input.blocks.clone(),
        terms: input.terms.clone(),
        curvature: input.curvature,
        alpha: input.alpha,
        rows: input.rows.clone(),
        squares: false,
    })?;
    let k = input.factors.len();
    let nb = structure.blocks;
    let curvature = input.curvature && structure.center_points > 0 && structure.corner_points > 0;

    // The predictors: the blocks' columns, the terms' and the center points' indicator.
    let mut continuous: Vec<Vec<f64>> = Vec::new();
    let mut sources: Vec<Source> = Vec::new();
    if let Some(blocks) = &input.blocks {
        for b in 0..nb.saturating_sub(1) {
            continuous.push(
                blocks
                    .iter()
                    .map(|&code| {
                        if code == b {
                            1.0
                        } else if code == nb - 1 {
                            -1.0
                        } else {
                            0.0
                        }
                    })
                    .collect(),
            );
            sources.push(Source::Block { block: b });
        }
    }
    let offset = continuous.len();
    // Each term its own column, the product of its factors' codes, so interactions of any order
    // enter as one predictor each.
    for &t in &structure.model {
        continuous.push((0..n).map(|i| input.terms[t].iter().map(|&f| input.factors[f][i]).product()).collect());
        sources.push(Source::Term { term: t });
    }
    if curvature {
        continuous.push((0..n).map(|i| f64::from(u8::from(input.factors.iter().all(|f| f[i] == 0.0)))).collect());
        sources.push(Source::CenterPoint);
    }
    let glm_terms: Vec<Vec<usize>> = (0..continuous.len()).map(|j| vec![j]).collect();
    if glm_terms.is_empty() {
        return Err(EngineError::new("None of the terms can be estimated from this design."));
    }
    let glm_input = |terms: Vec<Vec<usize>>| GlmInput {
        y: input.y.clone(),
        trials: input.trials.clone(),
        exposure: None,
        link: input.link.clone(),
        continuous: continuous.clone(),
        categorical: Vec::new(),
        terms,
        rows: input.rows.clone(),
        level: 1.0 - input.alpha,
        units: Vec::new(),
        predict: None,
    };
    let full: GlmOutput = binary_logistic(&glm_input(glm_terms.clone()))?;
    if full.coefficients.iter().any(|c| c.aliased) {
        return Err(EngineError::new("A term of the design cannot be estimated from these runs."));
    }
    let p = full.rank;
    let deviance = full.deviance;

    // The coefficients: the constant first, then each source's.
    let coefficients: Vec<BinaryCoefficient> = full
        .coefficients
        .iter()
        .enumerate()
        .map(|(j, c)| {
            let source = if j == 0 { Source::Constant } else { sources[j - 1].clone() };
            let effect = matches!(source, Source::Term { .. }).then(|| c.coef.map(|b| 2.0 * b)).flatten().and_then(finite);
            BinaryCoefficient { source, effect, coefficient: c.coef, se: c.se, z: c.z, p: c.p, vif: c.vif }
        })
        .collect();

    // The deviance table.
    let without = |drop: &[usize]| -> Option<f64> {
        let kept: Vec<Vec<usize>> = glm_terms.iter().enumerate().filter(|(g, _)| !drop.contains(g)).map(|(_, t)| t.clone()).collect();
        if kept.is_empty() {
            return full.null_deviance;
        }
        binary_logistic(&glm_input(kept)).ok().and_then(|refit| refit.deviance)
    };
    let line = |source: DevianceSource, drop: &[usize]| -> DevianceLine {
        let df = drop.len();
        let lr = match (without(drop), deviance) {
            (Some(reduced), Some(full)) => finite((reduced - full).max(0.0)),
            _ => None,
        };
        DevianceLine { source, df, deviance: lr, mean: lr.map(|v| v / df as f64), p: lr.map(|v| chi2_ge(v, df as f64)).and_then(finite) }
    };
    let regression_lr = full.regression.lr;
    let mut table = vec![DevianceLine {
        source: DevianceSource::Regression,
        df: p - 1,
        deviance: regression_lr,
        mean: regression_lr.filter(|_| p > 1).map(|v| v / (p - 1) as f64),
        p: full.regression.lr_p,
    }];
    if nb > 1 {
        table.push(line(DevianceSource::Blocks, &(0..offset).collect::<Vec<_>>()));
    }
    let highest = structure.model.iter().map(|&t| input.terms[t].len()).max().unwrap_or(0);
    for order in 1..=highest {
        let own: Vec<usize> =
            (0..sources.len()).filter(|&g| matches!(sources[g], Source::Term { term } if input.terms[term].len() == order)).collect();
        if own.is_empty() {
            continue;
        }
        table.push(line(DevianceSource::Order { order }, &own));
        for &g in &own {
            let Source::Term { term } = sources[g] else { continue };
            let test = &full.terms[g];
            let lr = test.lr;
            table.push(DevianceLine { source: DevianceSource::Term { term }, df: test.df, deviance: lr, mean: lr, p: test.lr_p });
        }
    }
    if curvature {
        table.push(line(DevianceSource::Curvature, &[sources.len() - 1]));
    }
    table.push(DevianceLine {
        source: DevianceSource::Error,
        df: n - p,
        deviance,
        mean: deviance.filter(|_| n > p).map(|d| d / (n - p) as f64),
        p: None,
    });
    table.push(DevianceLine { source: DevianceSource::Total, df: n - 1, deviance: full.null_deviance, mean: None, p: None });

    // Odds ratios from the low level to the high, for the logit.
    let z = -normal_inv_cdf(input.alpha / 2.0);
    let mut odds_ratios = Vec::new();
    if full.link == "logit" {
        for f in 0..k {
            let holding: Vec<usize> = structure.model.iter().copied().filter(|&t| input.terms[t].contains(&f)).collect();
            if holding.len() != 1 || input.terms[holding[0]] != [f] {
                continue;
            }
            let Some(c) = coefficients.iter().find(|c| c.source == Source::Term { term: holding[0] }) else { continue };
            let (Some(b), Some(se)) = (c.coefficient, c.se) else { continue };
            odds_ratios.push(OddsRatio {
                factor: f,
                ratio: finite((2.0 * b).exp()),
                lower: finite((2.0 * (b - z * se)).exp()),
                upper: finite((2.0 * (b + z * se)).exp()),
            });
        }
    }

    // The effects plots.
    let term_coefficients: Vec<&BinaryCoefficient> =
        coefficients.iter().filter(|c| matches!(c.source, Source::Term { .. }) && c.effect.is_some()).collect();
    let plotted: Vec<f64> = term_coefficients.iter().map(|c| c.z.unwrap_or(0.0)).collect();
    let scores = effect_scores(&plotted);
    let effects: Vec<EffectPoint> = term_coefficients
        .iter()
        .zip(&scores)
        .map(|(c, &(normal_score, half_normal_score))| {
            let Source::Term { term } = c.source else { unreachable!() };
            EffectPoint {
                term,
                effect: c.effect.unwrap_or(0.0),
                standardized: c.z,
                normal_score,
                half_normal_score,
                significant: c.p.is_some_and(|p| p < input.alpha),
            }
        })
        .collect();

    // The equations of the link in uncoded units.
    let reported: Vec<(Option<usize>, f64)> = coefficients
        .iter()
        .filter_map(|c| match (&c.source, c.coefficient) {
            (Source::Constant, Some(b)) => Some((None, b)),
            (Source::Term { term }, Some(b)) => Some((Some(*term), b)),
            _ => None,
        })
        .collect();
    let equations = uncoded_equations(k, &input.terms, &input.ranges, &reported);

    Ok(BinaryFactorialOutput {
        n,
        patterns: full.patterns,
        rank: p,
        link: full.link.clone(),
        events: full.events,
        trials: full.trials,
        corner_points: structure.corner_points,
        center_points: structure.center_points,
        blocks: nb,
        botched: structure.botched,
        model: structure.model.clone(),
        coefficients,
        odds_ratios,
        deviance,
        null_deviance: full.null_deviance,
        deviance_r_squared: full.deviance_r_squared,
        deviance_r_squared_adj: full.deviance_r_squared_adj,
        log_likelihood: full.log_likelihood,
        aic: full.aic,
        aicc: full.aicc,
        bic: full.bic,
        auc: full.auc,
        table,
        goodness: full.goodness.clone(),
        aliased: structure.aliased,
        aliases: structure.aliases,
        effects,
        critical: finite(z),
        equations,
        fits: full.fits.clone(),
        residuals: full.residuals.clone(),
        standardized: full.standardized.clone(),
        leverage: full.leverage.clone(),
        unusual: full.unusual.clone(),
    })
}
