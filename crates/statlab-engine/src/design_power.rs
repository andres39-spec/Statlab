//! Stat › Power and Sample Size › 2-level factorial design and Plackett-Burman design (P7i). Each
//! takes values for two of replicates, effects and power values and works out the third for every
//! pair of the two given, as `power.rs` does for the tests.
//!
//! An effect Δ in a 2-level design is the mean at a factor's high level less its mean at the low
//! level. With N corner runs (the corner points of one replicate times the replicates) each mean
//! holds N/2 runs, so the effect's variance is 4σ²/N, and its t test is noncentral t with
//! δ = (Δ/σ)·√N/2 on the error's degrees of freedom: the runs (corner and center points) less the
//! model's terms and the constant. The model is the terms the design estimates (the builder counts
//! them, the factorial's up to an order with aliased terms counted once, the Plackett-Burman's main
//! effects), a term for each block past the first (one block per replicate) and, with center
//! points, the center points' term. Center points add degrees of freedom but no information about
//! the effects. The power is two-sided, P(|T′| > t₁₋α/₂), with no power when no degrees of freedom
//! are left.
//!
//! - power: at each number of replicates and effect;
//! - replicates: the fewest whose power reaches the target, found by doubling and then halving the
//!   gap, so the actual power is at or just above the target;
//! - effect: where the power is the target, by Brent's method between 0 and a far end found by
//!   doubling from σ.
//!
//! Each result also has a power curve for each number of replicates. The Show-code Python
//! (statlab-report's `scripts/design_power.rs`) computes the same, and
//! scripts/references/designPower.py holds both to mpmath at 30 digits.

use serde::{Deserialize, Serialize};
use statlab_core::noncentral::{nct_cdf, nct_sf};
use statlab_core::roots::brentq;
use statlab_core::scipy::t_quantile;

use crate::EngineError;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DesignPowerInput {
    /// The corner points of one replicate.
    pub corners: f64,
    /// The model's terms besides the constant, the blocks and the center points' term.
    pub terms: f64,
    /// The center points in each block (in the whole design when there are no blocks).
    #[serde(default)]
    pub centers: f64,
    /// Whether each replicate is a block of its own, with its term in the model.
    #[serde(default)]
    pub blocks: bool,
    /// Whether the center points' term is in the model (when there are center points).
    #[serde(default = "yes")]
    pub curvature: bool,
    pub replicates: Vec<f64>,
    pub effects: Vec<f64>,
    pub powers: Vec<f64>,
    pub sigma: f64,
    pub alpha: f64,
}

fn yes() -> bool {
    true
}

/// One row of the result: the replicates, the runs and the error's degrees of freedom they give,
/// an effect, the target power when the replicates were worked out, and the power. Replicates or
/// an effect that nothing reaches are null, and so is the power when no degrees of freedom are
/// left for the error.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DesignPowerRow {
    pub replicates: Option<f64>,
    pub runs: Option<f64>,
    pub df: Option<f64>,
    pub effect: Option<f64>,
    pub target: Option<f64>,
    pub power: Option<f64>,
}

/// A power curve: the power at each effect for one number of replicates.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DesignPowerCurve {
    pub replicates: f64,
    pub effects: Vec<f64>,
    pub powers: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DesignPowerOutput {
    /// What was worked out: `power`, `replicates` or `effect`.
    pub solve: &'static str,
    pub rows: Vec<DesignPowerRow>,
    pub curves: Vec<DesignPowerCurve>,
}

/// How many curves are drawn, and how many effects each has.
const CURVES: usize = 10;
const POINTS: usize = 101;
/// The most replicates looked for or taken.
pub const MOST_REPLICATES: f64 = 1e6;
/// The most corner points or center points a design takes.
const MOST_POINTS: f64 = 1e6;

/// A design's layout: what sets its runs and degrees of freedom.
#[derive(Debug, Clone, Copy)]
struct Design {
    corners: f64,
    terms: f64,
    centers: f64,
    blocks: bool,
    curvature: bool,
    sigma: f64,
    alpha: f64,
}

impl Design {
    /// The runs of r replicates: the corner runs and the center points.
    fn runs(self, r: f64) -> f64 {
        r * self.corners + self.centers * if self.blocks { r } else { 1.0 }
    }

    /// The error's degrees of freedom with r replicates: the runs less the model's terms, its
    /// blocks, its center points' term and its constant.
    fn df(self, r: f64) -> f64 {
        let blocks = if self.blocks { r - 1.0 } else { 0.0 };
        let curvature = if self.curvature && self.centers > 0.0 { 1.0 } else { 0.0 };
        self.runs(r) - self.terms - blocks - curvature - 1.0
    }

    /// The power of the two-sided t test of an effect Δ with r replicates; none with no degrees of
    /// freedom for the error.
    fn power(self, r: f64, effect: f64) -> Option<f64> {
        let nu = self.df(r);
        if nu < 1.0 {
            return None;
        }
        let lambda = effect / self.sigma * (r * self.corners).sqrt() / 2.0;
        let t = -t_quantile(self.alpha / 2.0, nu);
        let power = nct_sf(t, nu, lambda) + nct_cdf(-t, nu, lambda);
        // A NaN must not pass as power 1 through `min`.
        power.is_finite().then_some(power.min(1.0))
    }

    /// Whether the power with r replicates at Δ reaches the target, each power worked out once for
    /// all the targets at that effect (`known`), since a list of 100 targets otherwise repeats the
    /// same noncentral t integrals (M4 review 9).
    fn reaches(self, r: f64, effect: f64, target: f64, known: &mut Vec<(f64, Option<f64>)>) -> bool {
        let power = match known.iter().find(|(at, _)| *at == r) {
            Some(&(_, power)) => power,
            None => {
                let power = self.power(r, effect);
                known.push((r, power));
                power
            }
        };
        power.is_some_and(|power| power >= target)
    }

    /// The fewest replicates whose power at Δ reaches the target; none up to `MOST_REPLICATES`.
    fn replicates(self, effect: f64, target: f64, known: &mut Vec<(f64, Option<f64>)>) -> Option<f64> {
        let mut low = 1.0;
        if self.reaches(low, effect, target, known) {
            return Some(low);
        }
        let mut high = low;
        loop {
            high = (2.0 * high).min(MOST_REPLICATES);
            if self.reaches(high, effect, target, known) {
                break;
            }
            if high >= MOST_REPLICATES {
                return None;
            }
            low = high;
        }
        // The power fails at `low` and reaches the target at `high`.
        while high - low > 1.0 {
            let middle = ((low + high) / 2.0).floor();
            if self.reaches(middle, effect, target, known) {
                high = middle;
            } else {
                low = middle;
            }
        }
        Some(high)
    }

    /// The effect where the power with r replicates is the target; none where no effect reaches
    /// it (a target at or below α, or no degrees of freedom).
    fn effect(self, r: f64, target: f64) -> Option<f64> {
        let g = |e: f64| self.power(r, e).map_or(f64::NAN, |power| power - target);
        if g(0.0).partial_cmp(&0.0) != Some(std::cmp::Ordering::Less) {
            return None;
        }
        let mut far = self.sigma;
        for _ in 0..1100 {
            if g(far) > 0.0 || !far.is_finite() {
                break;
            }
            far *= 2.0;
        }
        if g(far).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
        brentq(g, 0.0, far, 1e-300, 4.0 * f64::EPSILON, 200).ok().map(|root| root.root)
    }
}

/// Whether every value is finite and passes the check.
fn all(values: &[f64], ok: impl Fn(f64) -> bool) -> bool {
    values.iter().all(|&v| v.is_finite() && ok(v))
}

fn whole(value: f64, least: f64, most: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value >= least && value <= most
}

/// The power, replicates or effects of a 2-level design, with its power curves.
pub fn design_power(input: &DesignPowerInput) -> Result<DesignPowerOutput, EngineError> {
    if !whole(input.corners, 2.0, MOST_POINTS) {
        return Err(EngineError::new("The corner points must be a whole number from 2 to 1,000,000."));
    }
    if !whole(input.terms, 1.0, input.corners - 1.0) {
        return Err(EngineError::new("The model's terms must be a whole number from 1 to one less than the corner points."));
    }
    if !whole(input.centers, 0.0, MOST_POINTS) {
        return Err(EngineError::new("The center points must be a whole number from 0 to 1,000,000."));
    }
    if !(input.sigma.is_finite() && input.sigma > 0.0) {
        return Err(EngineError::new("The standard deviation must be above 0."));
    }
    let alpha = input.alpha;
    if !(alpha > 0.0 && alpha < 1.0) {
        return Err(EngineError::new("The significance level must be between 0 and 1."));
    }
    let given = [!input.replicates.is_empty(), !input.effects.is_empty(), !input.powers.is_empty()];
    if given.iter().filter(|&&g| g).count() != 2 {
        return Err(EngineError::new("Give values for two of replicates, effects and power values, and leave the third empty."));
    }
    if [&input.replicates, &input.effects, &input.powers].iter().any(|list| list.len() > 100) {
        return Err(EngineError::new("Give at most 100 values."));
    }
    if !all(&input.replicates, |r| whole(r, 1.0, MOST_REPLICATES)) {
        return Err(EngineError::new("Each number of replicates must be a whole number from 1 to 1,000,000."));
    }
    if !all(&input.effects, |e| e > 0.0) {
        return Err(EngineError::new("Each effect must be above 0."));
    }
    if !all(&input.powers, |p| p > 0.0 && p < 1.0) {
        return Err(EngineError::new("Each power value must be between 0 and 1."));
    }
    let design = Design {
        corners: input.corners,
        terms: input.terms,
        centers: input.centers,
        blocks: input.blocks,
        curvature: input.curvature,
        sigma: input.sigma,
        alpha,
    };
    let row = |r: Option<f64>, effect: Option<f64>, target: Option<f64>, power: Option<f64>| DesignPowerRow {
        replicates: r,
        runs: r.map(|r| design.runs(r)),
        df: r.map(|r| design.df(r)),
        effect,
        target,
        power,
    };
    let mut rows = Vec::new();
    let solve = if input.powers.is_empty() {
        for &r in &input.replicates {
            for &e in &input.effects {
                rows.push(row(Some(r), Some(e), None, design.power(r, e)));
            }
        }
        "power"
    } else if input.replicates.is_empty() {
        for &e in &input.effects {
            let mut known = Vec::new();
            for &target in &input.powers {
                let r = design.replicates(e, target, &mut known);
                rows.push(row(r, Some(e), Some(target), r.and_then(|r| design.power(r, e))));
            }
        }
        "replicates"
    } else {
        for &r in &input.replicates {
            for &target in &input.powers {
                let effect = design.effect(r, target);
                rows.push(row(Some(r), effect, None, Some(target)));
            }
        }
        "effect"
    };
    let mut replicates: Vec<f64> = Vec::new();
    for r in rows.iter().filter_map(|row| row.replicates) {
        if !replicates.contains(&r) && replicates.len() < CURVES && design.df(r) >= 1.0 {
            replicates.push(r);
        }
    }
    let widest = rows.iter().filter_map(|row| row.effect).reduce(f64::max);
    let reach = 1.5 * widest.unwrap_or(2.0 * input.sigma);
    let step = (POINTS - 1) as f64;
    let effects: Vec<f64> = (0..POINTS).map(|i| reach * i as f64 / step).collect();
    let curves = replicates
        .into_iter()
        .map(|r| DesignPowerCurve {
            replicates: r,
            powers: effects.iter().map(|&e| design.power(r, e).unwrap_or(f64::NAN)).collect(),
            effects: effects.clone(),
        })
        .collect();
    Ok(DesignPowerOutput { solve, rows, curves })
}
