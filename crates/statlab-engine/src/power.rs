//! Stat › Power and Sample Size for the tests: 1-sample Z, 1-sample t, 2-sample t, paired t,
//! 1 and 2 proportions, 1 and 2 variances and one-way ANOVA. Each takes values for two of sample
//! sizes, effects (differences, comparison proportions, ratios or the largest difference between
//! means) and power values, and works out the third for every pair of the two given:
//!
//! - power: the chance the test rejects at that size and effect, by the methods common quality software's help
//!   describes: the normal distribution for Z and for proportions, noncentral t for the t tests,
//!   chi-square and F for variances (or Levene's test's normal approximation), and noncentral F with
//!   λ = n·D²/(2σ²) for one-way ANOVA, the least favourable means for a largest difference D;
//! - sample size: the smallest whole size whose power reaches the target, found by doubling and
//!   then halving the gap, so the actual power is at or just above the target;
//! - effect: where the power equals the target, by Brent's method between the null value and a far
//!   end found by doubling; on the side the alternative gives, and on both sides of the null value
//!   for a two-sided test of proportions or variances (a difference's power is the same on either
//!   side, so a two-sided test gives the positive one).
//!
//! Each result also has a power curve for each sample size: the power across 101 effects. The
//! Show-code Python (statlab-report's `scripts/power.rs`) computes the same with SciPy, and
//! scripts/references/powerSampleSize.py holds both to mpmath at 30 digits.

use serde::{Deserialize, Serialize};
use statlab_core::incomplete::{beta_inc, beta_inc_inv, gamma_inc, gamma_inc_inv};
use statlab_core::noncentral::{ncf_sf, nct_cdf, nct_sf};
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::roots::brentq;
use statlab_core::scipy::{ndtr, t_quantile};

use crate::EngineError;
use crate::means_tests::Alternative;

/// Whether ratios of spread are of standard deviations or of variances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scale {
    Stdev,
    Variance,
}

/// The test whose power two variances take: the F test or Levene's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Method {
    F,
    Levene,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerInput {
    pub sizes: Vec<f64>,
    pub effects: Vec<f64>,
    pub powers: Vec<f64>,
    #[serde(default)]
    pub alternative: Option<Alternative>,
    pub alpha: f64,
    /// The standard deviation (Z, t and ANOVA).
    #[serde(default)]
    pub sigma: Option<f64>,
    /// The hypothesized proportion (1 proportion) or the baseline one (2 proportions).
    #[serde(default)]
    pub hypothesized: Option<f64>,
    #[serde(default)]
    pub scale: Option<Scale>,
    #[serde(default)]
    pub method: Option<Method>,
    /// The number of levels (one-way ANOVA).
    #[serde(default)]
    pub levels: Option<f64>,
}

/// One row of the result: a size, an effect, the target power when the size was worked out, and
/// the power. A size or effect that no value reaches is null.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PowerRow {
    pub size: Option<f64>,
    pub effect: Option<f64>,
    pub target: Option<f64>,
    pub power: Option<f64>,
}

/// A power curve: the power at each effect for one sample size.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PowerCurve {
    pub size: f64,
    pub effects: Vec<f64>,
    pub powers: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PowerOutput {
    /// What was worked out: `power`, `size` or `effect`.
    pub solve: &'static str,
    pub rows: Vec<PowerRow>,
    pub curves: Vec<PowerCurve>,
}

/// The test whose power is wanted, with what it needs beyond the size and effect.
#[derive(Debug, Clone, Copy)]
enum Model {
    Z { sigma: f64 },
    OneT { sigma: f64 },
    TwoT { sigma: f64 },
    OneP { p0: f64 },
    TwoP { p2: f64 },
    OneV { squared: bool },
    TwoV { squared: bool, levene: bool },
    Anova { k: f64, sigma: f64 },
}

/// How many sizes the curves are drawn for, and how many effects each has.
const CURVES: usize = 10;
const POINTS: usize = 101;
/// The largest sample size looked for.
const MAX_SIZE: f64 = 1e9;

/// z with P(Z > z) = a.
fn z_upper(a: f64) -> f64 {
    -normal_inv_cdf(a)
}

/// t with P(T > t) = a, ν degrees of freedom.
fn t_upper(a: f64, nu: f64) -> f64 {
    -t_quantile(a, nu)
}

/// The x with P(χ²_k > x) = a, or (`lower`) P(χ²_k ≤ x) = a.
fn chi2_quantile(a: f64, k: f64, lower: bool) -> f64 {
    2.0 * gamma_inc_inv(a, k / 2.0, !lower)
}

/// P(χ²_k > x), or (`lower`) P(χ²_k ≤ x).
fn chi2_tail(x: f64, k: f64, lower: bool) -> f64 {
    gamma_inc(k / 2.0, x / 2.0, !lower)
}

/// The x with P(F > x) = a, or (`lower`) P(F ≤ x) = a.
fn f_quantile(a: f64, d1: f64, d2: f64, lower: bool) -> f64 {
    let (y, ym) = beta_inc_inv(a, d1 / 2.0, d2 / 2.0, !lower);
    d2 * y / (d1 * ym)
}

/// P(F > x), or (`lower`) P(F ≤ x).
fn f_tail(x: f64, d1: f64, d2: f64, lower: bool) -> f64 {
    let (y, ym) = (d1 * x / (d1 * x + d2), d2 / (d1 * x + d2));
    beta_inc(d1 / 2.0, d2 / 2.0, y, ym, !lower)
}

impl Model {
    /// The smallest sample size the test takes.
    fn least(self) -> f64 {
        match self {
            Model::Z { .. } | Model::OneP { .. } | Model::TwoP { .. } => 1.0,
            _ => 2.0,
        }
    }

    /// The effect where there is none: no difference, the hypothesized proportion, a ratio of 1.
    fn null(self) -> f64 {
        match self {
            Model::OneP { p0 } => p0,
            Model::TwoP { p2 } => p2,
            Model::OneV { .. } | Model::TwoV { .. } => 1.0,
            _ => 0.0,
        }
    }

    /// The power at size n and effect e.
    fn power(self, n: f64, e: f64, alternative: Alternative, alpha: f64) -> f64 {
        let two = alternative == Alternative::NotEqual;
        let a = if two { alpha / 2.0 } else { alpha };
        let sides = |upper: &dyn Fn() -> f64, lower: &dyn Fn() -> f64| match alternative {
            Alternative::Greater => upper(),
            Alternative::Less => lower(),
            Alternative::NotEqual => upper() + lower(),
        };
        match self {
            Model::Z { sigma } => {
                let (lambda, z) = (e * n.sqrt() / sigma, z_upper(a));
                sides(&|| ndtr(lambda - z), &|| ndtr(-z - lambda))
            }
            Model::OneT { sigma } | Model::TwoT { sigma } => {
                let (nu, lambda) = match self {
                    Model::OneT { .. } => (n - 1.0, e * n.sqrt() / sigma),
                    _ => (2.0 * n - 2.0, e * (n / 2.0).sqrt() / sigma),
                };
                let t = t_upper(a, nu);
                sides(&|| nct_sf(t, nu, lambda), &|| nct_cdf(-t, nu, lambda))
            }
            Model::OneP { p0 } => {
                let (s0, s1, z) = ((p0 * (1.0 - p0) / n).sqrt(), (e * (1.0 - e) / n).sqrt(), z_upper(a));
                sides(&|| ndtr((e - p0 - z * s0) / s1), &|| ndtr((p0 - e - z * s0) / s1))
            }
            Model::TwoP { p2 } => {
                let pc = (e + p2) / 2.0;
                let sc = (2.0 * pc * (1.0 - pc) / n).sqrt();
                let s = (p2 * (1.0 - p2) / n + e * (1.0 - e) / n).sqrt();
                let (d, z) = (e - p2, z_upper(a));
                sides(&|| ndtr((d - z * sc) / s), &|| ndtr((-d - z * sc) / s))
            }
            Model::OneV { squared } => {
                let (v, k) = (if squared { e * e } else { e }, n - 1.0);
                sides(&|| chi2_tail(chi2_quantile(a, k, false) / v, k, false), &|| chi2_tail(chi2_quantile(a, k, true) / v, k, true))
            }
            Model::TwoV { squared, levene: false } => {
                let (v, k) = (if squared { e * e } else { e }, n - 1.0);
                sides(&|| f_tail(f_quantile(a, k, k, false) / v, k, k, false), &|| f_tail(f_quantile(a, k, k, true) / v, k, k, true))
            }
            Model::TwoV { squared, levene: true } => {
                // ρ = σ₁/σ₂; with equal sizes θ is 1.
                let rho = if squared { e } else { e.sqrt() };
                let c = (std::f64::consts::FRAC_PI_2 - 1.0).sqrt();
                let w = c * ((rho * rho + 1.0) / n).sqrt();
                let t = t_upper(a, 2.0 * n - 2.0);
                let shift = (rho - 1.0) / w;
                sides(&|| ndtr(shift - t), &|| ndtr(-t - shift))
            }
            Model::Anova { k, sigma } => {
                let (d1, d2) = (k - 1.0, k * (n - 1.0));
                let lambda = n * e * e / (2.0 * sigma * sigma);
                ncf_sf(f_quantile(alpha, d1, d2, false), d1, d2, lambda)
            }
        }
    }

    /// The smallest size whose power at effect e reaches the target; none below `MAX_SIZE`.
    fn size(self, e: f64, target: f64, alternative: Alternative, alpha: f64) -> Option<f64> {
        let reaches = |n: f64| self.power(n, e, alternative, alpha) >= target;
        let mut low = self.least();
        if reaches(low) {
            return Some(low);
        }
        let mut high = low;
        loop {
            high = (2.0 * high).min(MAX_SIZE);
            if reaches(high) {
                break;
            }
            if high >= MAX_SIZE {
                return None;
            }
            low = high;
        }
        // Power fails at `low` and reaches the target at `high`.
        while high - low > 1.0 {
            let middle = ((low + high) / 2.0).floor();
            if reaches(middle) {
                high = middle;
            } else {
                low = middle;
            }
        }
        Some(high)
    }

    /// Where the power at size n is the target, between the null value and `far`; none where the
    /// power does not pass the target there.
    fn effect_between(self, n: f64, target: f64, far: f64, alternative: Alternative, alpha: f64) -> Option<f64> {
        let g = |e: f64| self.power(n, e, alternative, alpha) - target;
        let near = self.null();
        if !(g(near) < 0.0 && g(far) > 0.0) {
            return None;
        }
        brentq(g, near, far, 1e-300, 4.0 * f64::EPSILON, 200).ok().map(|root| root.root)
    }

    /// A far end on a side of the null value where the power passes the target, by doubling (or
    /// halving, for a ratio below 1), or the side's own end for a proportion.
    fn far(self, n: f64, target: f64, upward: bool, alternative: Alternative, alpha: f64) -> f64 {
        let passes = |e: f64| self.power(n, e, alternative, alpha) > target;
        match self {
            Model::OneP { .. } | Model::TwoP { .. } => {
                if upward {
                    1.0 - f64::EPSILON / 2.0
                } else {
                    f64::MIN_POSITIVE
                }
            }
            Model::OneV { .. } | Model::TwoV { .. } => {
                let (mut e, step) = if upward { (2.0, 2.0) } else { (0.5, 0.5) };
                for _ in 0..60 {
                    if passes(e) {
                        break;
                    }
                    e *= step;
                }
                e
            }
            Model::Z { sigma } | Model::OneT { sigma } | Model::TwoT { sigma } | Model::Anova { sigma, .. } => {
                let mut e = if upward { sigma } else { -sigma };
                for _ in 0..60 {
                    if passes(e) {
                        break;
                    }
                    e *= 2.0;
                }
                e
            }
        }
    }

    /// The effects where the power at size n is the target: one, on the side the alternative
    /// gives, or for proportions and variances tested two-sided, one on each side (lower first).
    fn effects(self, n: f64, target: f64, alternative: Alternative, alpha: f64) -> Vec<Option<f64>> {
        let one_side = |upward: bool| self.effect_between(n, target, self.far(n, target, upward, alternative, alpha), alternative, alpha);
        let both = matches!(self, Model::OneP { .. } | Model::TwoP { .. } | Model::OneV { .. } | Model::TwoV { .. });
        match alternative {
            Alternative::Less => vec![one_side(false)],
            Alternative::NotEqual if both => {
                let found: Vec<Option<f64>> = [one_side(false), one_side(true)].into_iter().filter(Option::is_some).collect();
                if found.is_empty() { vec![None] } else { found }
            }
            _ => vec![one_side(true)],
        }
    }

    /// The effects a curve spans: 101 from one end to the other, the ends a proportion or a ratio
    /// cannot take left out.
    fn curve_effects(self, widest: Option<f64>, alternative: Alternative) -> Vec<f64> {
        let (lo, hi) = match self {
            Model::OneP { p0: p } | Model::TwoP { p2: p } => match alternative {
                Alternative::Greater => (p, 1.0),
                Alternative::Less => (0.0, p),
                Alternative::NotEqual => (0.0, 1.0),
            },
            Model::OneV { .. } | Model::TwoV { .. } => {
                let top = (1.5 * widest.unwrap_or(1.0)).max(1.5);
                match alternative {
                    Alternative::Greater => (1.0, top),
                    Alternative::Less => (0.0, 1.0),
                    Alternative::NotEqual => (0.0, top),
                }
            }
            Model::Z { sigma } | Model::OneT { sigma } | Model::TwoT { sigma } | Model::Anova { sigma, .. } => {
                let reach = 1.5 * widest.filter(|&m| m > 0.0).unwrap_or(sigma);
                match (self, alternative) {
                    (Model::Anova { .. }, _) | (_, Alternative::Greater) => (0.0, reach),
                    (_, Alternative::Less) => (-reach, 0.0),
                    _ => (-reach, reach),
                }
            }
        };
        let step = (POINTS - 1) as f64;
        (0..POINTS)
            // Each point weighs the two ends, so a span symmetric about 0 has 0 itself at its middle
            // (lo + (hi − lo)·½ can miss it by a few units in the last place of the ends).
            .map(|i| match i {
                0 => lo,
                _ if i == POINTS - 1 => hi,
                _ => (lo * (step - i as f64) + hi * i as f64) / step,
            })
            .filter(|&e| match self {
                Model::OneP { .. } | Model::TwoP { .. } => e > 0.0 && e < 1.0,
                Model::OneV { .. } | Model::TwoV { .. } => e > 0.0,
                _ => true,
            })
            .collect()
    }
}

/// Whether every value is finite and passes the check.
fn all(values: &[f64], ok: impl Fn(f64) -> bool) -> bool {
    values.iter().all(|&v| v.is_finite() && ok(v))
}

/// The model a command's input asks for, once its values are checked.
fn model_of(command: &str, input: &PowerInput) -> Result<Model, EngineError> {
    let sigma = || match input.sigma {
        Some(sigma) if sigma.is_finite() && sigma > 0.0 => Ok(sigma),
        _ => Err(EngineError::new("The standard deviation must be above 0.")),
    };
    let proportion = |p: Option<f64>, what: &str| match p {
        Some(p) if p > 0.0 && p < 1.0 => Ok(p),
        _ => Err(EngineError::new(format!("The {what} must be between 0 and 1."))),
    };
    let squared = || input.scale.unwrap_or(Scale::Stdev) == Scale::Stdev;
    Ok(match command {
        "one-z" => Model::Z { sigma: sigma()? },
        "one-t" | "paired-t" => Model::OneT { sigma: sigma()? },
        "two-t" => Model::TwoT { sigma: sigma()? },
        "one-proportion" => Model::OneP { p0: proportion(input.hypothesized, "hypothesized proportion")? },
        "two-proportions" => Model::TwoP { p2: proportion(input.hypothesized, "baseline proportion")? },
        "one-variance" => Model::OneV { squared: squared() },
        "two-variances" => Model::TwoV { squared: squared(), levene: input.method == Some(Method::Levene) },
        "one-way" => {
            let k = input.levels.unwrap_or(f64::NAN);
            if !((2.0..=1000.0).contains(&k) && k.fract() == 0.0) {
                return Err(EngineError::new("The number of levels must be a whole number from 2 to 1000."));
            }
            Model::Anova { k, sigma: sigma()? }
        }
        _ => return Err(EngineError::new(format!("There is no power calculation {command}."))),
    })
}

/// The power, sample sizes or effects of a test, with its power curves; `command` is the name
/// after `stat.power.`.
pub fn power(command: &str, input: &PowerInput) -> Result<PowerOutput, EngineError> {
    let model = model_of(command, input)?;
    let alternative = match (model, input.alternative) {
        (Model::Anova { .. }, _) => Alternative::Greater,
        (_, Some(alternative)) => alternative,
        (_, None) => return Err(EngineError::new("The test needs its alternative hypothesis.")),
    };
    let alpha = input.alpha;
    if !(alpha > 0.0 && alpha < 1.0) {
        return Err(EngineError::new("The significance level must be between 0 and 1."));
    }
    let given = [!input.sizes.is_empty(), !input.effects.is_empty(), !input.powers.is_empty()];
    if given.iter().filter(|&&g| g).count() != 2 {
        return Err(EngineError::new("Give values for two of sample sizes, effects and power values, and leave the third empty."));
    }
    let least = model.least();
    if !all(&input.sizes, |n| n >= least && n <= MAX_SIZE && n.fract() == 0.0) {
        return Err(EngineError::new(format!("Each sample size must be a whole number from {least} to 1,000,000,000.")));
    }
    if !all(&input.powers, |p| p > 0.0 && p < 1.0) {
        return Err(EngineError::new("Each power value must be between 0 and 1."));
    }
    let effects_ok = match model {
        Model::OneP { .. } | Model::TwoP { .. } => all(&input.effects, |p| p > 0.0 && p < 1.0),
        Model::OneV { .. } | Model::TwoV { .. } => all(&input.effects, |r| r > 0.0),
        Model::Anova { .. } => all(&input.effects, |d| d >= 0.0),
        _ => all(&input.effects, |_| true),
    };
    if !effects_ok {
        return Err(EngineError::new(match model {
            Model::OneP { .. } | Model::TwoP { .. } => "Each comparison proportion must be between 0 and 1.",
            Model::OneV { .. } | Model::TwoV { .. } => "Each ratio must be above 0.",
            Model::Anova { .. } => "Each largest difference between means must be 0 or more.",
            _ => "Each difference must be a number.",
        }));
    }
    let mut rows = Vec::new();
    let solve = if input.powers.is_empty() {
        for &n in &input.sizes {
            for &e in &input.effects {
                rows.push(PowerRow { size: Some(n), effect: Some(e), target: None, power: Some(model.power(n, e, alternative, alpha)) });
            }
        }
        "power"
    } else if input.sizes.is_empty() {
        for &e in &input.effects {
            for &target in &input.powers {
                let size = model.size(e, target, alternative, alpha);
                let power = size.map(|n| model.power(n, e, alternative, alpha));
                rows.push(PowerRow { size, effect: Some(e), target: Some(target), power });
            }
        }
        "size"
    } else {
        for &n in &input.sizes {
            for &target in &input.powers {
                for effect in model.effects(n, target, alternative, alpha) {
                    rows.push(PowerRow { size: Some(n), effect, target: None, power: Some(target) });
                }
            }
        }
        "effect"
    };
    let mut sizes: Vec<f64> = Vec::new();
    for size in rows.iter().filter_map(|row| row.size) {
        if !sizes.contains(&size) && sizes.len() < CURVES {
            sizes.push(size);
        }
    }
    let widest = rows.iter().filter_map(|row| row.effect).map(f64::abs).reduce(f64::max);
    let effects = model.curve_effects(widest, alternative);
    let curves = sizes
        .into_iter()
        .map(|n| PowerCurve {
            size: n,
            powers: effects.iter().map(|&e| model.power(n, e, alternative, alpha)).collect(),
            effects: effects.clone(),
        })
        .collect();
    Ok(PowerOutput { solve, rows, curves })
}
