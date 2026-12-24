//! Stat › Basic Statistics › 1 Proportion, 2 Proportions, 1-Sample Poisson Rate, 2-Sample Poisson
//! Rate, 1 Variance and 2 Variances, by the methods common quality software's help describes:
//!
//! - 1 Proportion's exact method is the adjusted Blaker interval and test (Klaschka and Reiczigel,
//!   2021) for a two-sided alternative, and Clopper-Pearson's bound with the exact tail for a
//!   one-sided one; the Wilson score, Agresti-Coull and Wald intervals come with the score test,
//!   and Agresti-Coull's p-value inverts its interval.
//! - 2 Proportions: the normal approximation, with separate or pooled estimates, and Fisher's exact
//!   test, its two tails found from the hypergeometric distribution's mode.
//! - 1-Sample Poisson Rate: the exact test (the likelihood ratio's two tails) with Garwood's
//!   interval, or the normal approximation; 2-Sample Poisson Rate: the normal approximation and the
//!   exact conditional binomial test of equal rates.
//! - 1 Variance: the chi-square method and Bonett's (2006); 2 Variances: Bonett's, Levene's on the
//!   absolute deviations from the medians, or the F test for normal data.
//!
//! Where another tail's outcome is as probable as the observed one (within 1e-12), it is not
//! counted in that tail, as Klaschka and Reiczigel's algorithm and common quality software's Fisher test do. The
//! Show-code Python (statlab-report's `scripts/basic_tests.rs`) computes the same with SciPy, and
//! scripts/references/basicTests.py holds both to mpmath and the published examples.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use statlab_core::incomplete::{beta_inc, beta_inc_inv, gamma_inc, gamma_inc_inv};
use statlab_core::moments::deviation_shift;
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::roots::brentq;
use statlab_core::scipy::{hypergeometric_pmf, ndtr, t_quantile, t_upper_tail};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::descriptive::present;
use crate::means_tests::Alternative;

/// The smallest level an inverted interval is searched from.
const TINY: f64 = 1e-300;
/// Two probabilities this close, relatively, are a tie.
const TIE: f64 = 1e-12;

// ---- Distributions -----------------------------------------------------------------------------

/// P(X ≤ k) for X binomial(n, p).
pub(crate) fn binom_le(k: f64, n: f64, p: f64) -> f64 {
    if k < 0.0 {
        0.0
    } else if k >= n {
        1.0
    } else {
        beta_inc(n - k, k + 1.0, 1.0 - p, p, false)
    }
}

/// P(X ≥ k).
pub(crate) fn binom_ge(k: f64, n: f64, p: f64) -> f64 {
    if k <= 0.0 {
        1.0
    } else if k > n {
        0.0
    } else {
        beta_inc(k, n - k + 1.0, p, 1.0 - p, false)
    }
}

/// The x with I_x(a, b) = q.
fn beta_quantile(q: f64, a: f64, b: f64) -> f64 {
    beta_inc_inv(q, a, b, false).0
}

/// P(X ≤ k) for X Poisson with this mean.
fn poisson_le(k: f64, mean: f64) -> f64 {
    if k < 0.0 { 0.0 } else { gamma_inc(k + 1.0, mean, true) }
}

/// P(X ≥ k).
fn poisson_ge(k: f64, mean: f64) -> f64 {
    if k <= 0.0 { 1.0 } else { gamma_inc(k, mean, false) }
}

fn chi2_le(x: f64, df: f64) -> f64 {
    gamma_inc(df / 2.0, x / 2.0, false)
}

pub(crate) fn chi2_ge(x: f64, df: f64) -> f64 {
    gamma_inc(df / 2.0, x / 2.0, true)
}

/// The x with P(χ² ≤ x) = q.
pub(crate) fn chi2_quantile(q: f64, df: f64) -> f64 {
    2.0 * gamma_inc_inv(q, df / 2.0, false)
}

/// P(F ≤ x) and P(F > x) for Fisher's F with d1 and d2 degrees of freedom.
pub(crate) fn f_tails(x: f64, d1: f64, d2: f64) -> (f64, f64) {
    let (y, ym) = (d1 * x / (d1 * x + d2), d2 / (d1 * x + d2));
    (beta_inc(d1 / 2.0, d2 / 2.0, y, ym, false), beta_inc(d1 / 2.0, d2 / 2.0, y, ym, true))
}

/// The x with P(F ≤ x) = q.
fn f_quantile(q: f64, d1: f64, d2: f64) -> f64 {
    let (y, ym) = beta_inc_inv(q, d1 / 2.0, d2 / 2.0, false);
    d2 * y / (d1 * ym)
}

/// z with P(Z > z) = γ, kept accurate for small γ.
pub(crate) fn z_upper_quantile(gamma: f64) -> f64 {
    -normal_inv_cdf(gamma)
}

/// The p-value of a standard normal statistic.
fn normal_p(z: f64, alternative: Alternative) -> f64 {
    match alternative {
        Alternative::Less => ndtr(z),
        Alternative::Greater => ndtr(-z),
        Alternative::NotEqual => (2.0 * ndtr(-z.abs())).min(1.0),
    }
}

/// The p-value from the one-sided levels at which each end of an interval reaches the hypothesized
/// value: α_L for the lower end (the value below the estimate), α_U for the upper; on the other
/// side of the estimate each is 1/2.
fn one_sided_pair(alpha_l: f64, alpha_u: f64, alternative: Alternative) -> f64 {
    match alternative {
        Alternative::Greater if alpha_l < 0.5 || alpha_u == 0.5 => alpha_l,
        Alternative::Greater => 1.0 - alpha_u,
        Alternative::Less if alpha_u < 0.5 || alpha_l == 0.5 => alpha_u,
        Alternative::Less => 1.0 - alpha_l,
        Alternative::NotEqual => (2.0 * alpha_l.min(alpha_u)).min(1.0),
    }
}

/// A root of f between a and b to the last bit, by SciPy's brentq.
/// It calls brentq through `dyn`, so the WebAssembly holds one copy of it rather than one per closure.
pub(crate) fn solve(mut f: impl FnMut(f64) -> f64, a: f64, b: f64) -> f64 {
    let f: &mut dyn FnMut(f64) -> f64 = &mut f;
    brentq(f, a, b, TINY, 4.0 * f64::EPSILON, 500).map_or(f64::NAN, |root| root.root)
}

/// The smallest root of Bonett's L(z) = ln(na/nb) + ln((nb − z)/(na − z)) − z·se + log_ratio for
/// z below both sizes (a white paper of common quality software on 2 variances): with equal sizes a line, whose root is
/// log_ratio/se however far out; with na < nb convex, its smallest root left of its minimum z_m, or
/// none when L(z_m) > 0; with na > nb falling from +∞ to −∞, its one root below nb. That last one
/// is solved in u = ln(nb − z), in which L rises, so a root a hair below nb (one variance 10²⁰
/// times the other) is found rather than lost past the last double below nb.
pub(crate) fn bonett_root(na: f64, nb: f64, log_ratio: f64, se: f64) -> Option<f64> {
    if na == nb {
        return Some(log_ratio / se);
    }
    if na < nb {
        let l = |z: f64| (na / nb).ln() + ((nb - z) / (na - z)).ln() - z * se + log_ratio;
        let high = (na + nb - ((na - nb) * (na - nb - 4.0 / se)).sqrt()) / 2.0;
        if l(high) > 0.0 {
            return None;
        }
        let mut low = high - 1.0;
        while l(low) <= 0.0 {
            low = high - 2.0 * (high - low);
        }
        return Some(solve(|z| -l(z), low, high));
    }
    let (gap, shift) = (na - nb, (na / nb).ln() + log_ratio);
    let l = |u: f64| {
        let e = u.exp();
        shift + u - (gap + e).ln() - (nb - e) * se
    };
    // From z = 0 (u = ln nb), steps of 1, 2, 4, … until L changes sign; z = nb − e^u stays finite
    // below u = 709.
    let (mut low, mut high) = (nb.ln(), nb.ln());
    let mut step = 1.0;
    if l(low) > 0.0 {
        while l(low) > 0.0 {
            low -= step;
            step *= 2.0;
        }
    } else {
        while l(high) <= 0.0 {
            if high >= 709.0 {
                return Some(nb - high.exp());
            }
            high = (high + step).min(709.0);
            step *= 2.0;
        }
    }
    Some(nb - solve(l, low, high).exp())
}

/// The one-sided level γ in (`from`, 1/2) at which `reach(γ)`, rising with γ, reaches 0; 0 when it
/// is above 0 already at `from`. It is solved in ln γ, so a level of 1e-100 keeps its digits.
fn level_reaching(mut reach: impl FnMut(f64) -> f64, from: f64) -> f64 {
    if reach(from) >= 0.0 { 0.0 } else { solve(|u| reach(u.exp()), from.ln(), 0.5f64.ln()).exp() }
}

/// The interval's ends, with None for the end a one-sided alternative does not have.
fn sided(lower: f64, upper: f64, alternative: Alternative) -> (Option<f64>, Option<f64>) {
    ((alternative != Alternative::Less).then_some(lower), (alternative != Alternative::Greater).then_some(upper))
}

/// The one-sided level of each end: α/2 for a two-sided interval, α for a bound.
fn tail_level(level: f64, alternative: Alternative) -> f64 {
    if alternative == Alternative::NotEqual { (1.0 - level) / 2.0 } else { 1.0 - level }
}

fn check_level(level: f64) -> Result<(), EngineError> {
    if level > 0.0 && level < 1.0 { Ok(()) } else { Err(EngineError::new("The confidence level is not between 0 and 1.")) }
}

fn whole(value: f64) -> bool {
    value >= 0.0 && value.fract() == 0.0 && value <= 9_007_199_254_740_992.0
}

// ---- 1 and 2 Proportions -----------------------------------------------------------------------

/// A sample of trials: a column's values with the value that is the event, or the counts.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProportionSample {
    #[serde(default)]
    pub values: Option<Vec<Value>>,
    #[serde(default)]
    pub event: Option<Value>,
    #[serde(default)]
    pub events: Option<f64>,
    #[serde(default)]
    pub trials: Option<f64>,
}

/// Whether a cell is the event: the same number, or the same text.
fn is_event(cell: &Value, event: &Value) -> bool {
    match (cell, event) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::String(a), Value::String(b)) => a == b,
        _ => false,
    }
}

/// A sample's events and trials; a missing value (null or an empty text) is not a trial.
fn counts(sample: &ProportionSample) -> Result<(f64, f64), EngineError> {
    let (events, trials) = match sample {
        ProportionSample { values: Some(values), event: Some(event), events: None, trials: None } => {
            let cells: Vec<&Value> = values.iter().filter(|cell| !matches!(cell, Value::Null) && cell.as_str() != Some("")).collect();
            let mut distinct: Vec<&Value> = Vec::new();
            for cell in &cells {
                if !distinct.iter().any(|seen| is_event(seen, cell)) {
                    distinct.push(cell);
                }
            }
            if distinct.len() > 2 {
                return Err(EngineError::new(
                    "A sample's column holds more than two different values; each value is either the event or not.",
                ));
            }
            let (mut events, mut trials) = (0.0, 0.0);
            for cell in cells {
                trials += 1.0;
                if is_event(cell, event) {
                    events += 1.0;
                }
            }
            (events, trials)
        }
        ProportionSample { values: None, event: None, events: Some(events), trials: Some(trials) } => (*events, *trials),
        _ => return Err(EngineError::new("A sample takes either its values and its event, or its events and trials.")),
    };
    if !whole(events) || !whole(trials) || trials < 1.0 || events > trials {
        return Err(EngineError::new("A sample needs at least one trial, and as many events as trials or fewer, in whole numbers."));
    }
    Ok((events, trials))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProportionMethod {
    Exact,
    Wilson,
    AgrestiCoull,
    Normal,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneProportionInput {
    pub samples: Vec<ProportionSample>,
    pub hypothesized: Option<f64>,
    pub alternative: Alternative,
    pub level: f64,
    pub method: ProportionMethod,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProportionRow {
    #[serde(rename = "N")]
    pub n: f64,
    pub events: f64,
    pub proportion: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The score test's Z; none for the exact and Agresti-Coull methods.
    pub statistic: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OneProportionOutput {
    pub samples: Vec<ProportionRow>,
}

/// Adjusted ("unimodal") Blaker acceptability of p for x events in n trials: the probability of
/// the observed tail and of the other tail's less probable outcomes, raised to its largest value
/// between p and the estimate's far side, so it never falls towards the estimate.
fn blaker_acceptability(x: f64, n: f64, p: f64) -> f64 {
    let (x, p) = if p > x / n { (n - x, 1.0 - p) } else { (x, p) };
    let p1 = binom_ge(x, n, p);
    // q1: the largest count below x whose lower tail is no more than the observed upper tail
    // (ties counted, as Blaker's acceptability P(γ(X) ≤ γ(x)) counts them).
    let below = |k: f64| binom_le(k, n, p) <= p1 * (1.0 + TIE);
    let (mut low, mut high) = (-1.0_f64, x);
    while high - low > 1.0 {
        let mid = ((low + high) / 2.0).floor();
        if below(mid) { low = mid } else { high = mid }
    }
    let q1 = low;
    let lower_tail = binom_le(q1, n, p);
    let mut acceptability = (p1 + lower_tail).min(1.0);
    // At a tie the two tails are equal at p itself, and the value there is already counted.
    if q1 >= 0.0 && p > 0.0 && lower_tail < p1 {
        // Left of p the lower tail keeps q1 down to where the two tails are equal, p*; the
        // acceptability's largest value to the left of p is the larger of its values at p and p*.
        let star = solve(|t| binom_ge(x, n, t) - binom_le(q1, n, t), 0.0, p);
        acceptability = acceptability.max((2.0 * binom_ge(x, n, star)).min(1.0));
    }
    acceptability
}

/// The lower end of the adjusted Blaker interval: the p where the acceptability rises past α,
/// between Clopper-Pearson's end and the estimate.
fn blaker_lower(x: f64, n: f64, alpha: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let (mut low, mut high) = (beta_quantile(alpha / 2.0, x, n - x + 1.0), x / n);
    loop {
        let mid = (low + high) / 2.0;
        if mid <= low || mid >= high {
            return mid;
        }
        if blaker_acceptability(x, n, mid) > alpha { high = mid } else { low = mid }
    }
}

fn one_proportion_row(x: f64, n: f64, input: &OneProportionInput) -> ProportionRow {
    let phat = x / n;
    let alpha = 1.0 - input.level;
    let gamma = tail_level(input.level, input.alternative);
    let p0 = input.hypothesized;
    let (mut statistic, mut p) = (None, None);
    let (lower, upper) = match input.method {
        ProportionMethod::Exact => {
            if input.alternative == Alternative::NotEqual {
                p = p0.map(|p0| blaker_acceptability(x, n, p0));
                (blaker_lower(x, n, alpha), 1.0 - blaker_lower(n - x, n, alpha))
            } else {
                p = p0.map(|p0| if input.alternative == Alternative::Greater { binom_ge(x, n, p0) } else { binom_le(x, n, p0) });
                let lower = if x == 0.0 { 0.0 } else { beta_quantile(alpha, x, n - x + 1.0) };
                let upper = if x == n { 1.0 } else { beta_quantile(1.0 - alpha, x + 1.0, n - x) };
                (lower, upper)
            }
        }
        method => {
            let ends = |z: f64| match method {
                ProportionMethod::Wilson => {
                    let centre = (phat + z * z / (2.0 * n)) / (1.0 + z * z / n);
                    let half = z * (phat * (1.0 - phat) / n + z * z / (4.0 * n * n)).sqrt() / (1.0 + z * z / n);
                    (centre - half, centre + half)
                }
                ProportionMethod::AgrestiCoull => {
                    let nt = n + z * z;
                    let pt = (x + z * z / 2.0) / nt;
                    let half = z * (pt * (1.0 - pt) / nt).sqrt();
                    ((pt - half).max(0.0), (pt + half).min(1.0))
                }
                _ => {
                    let half = z * (phat * (1.0 - phat) / n).sqrt();
                    ((phat - half).max(0.0), (phat + half).min(1.0))
                }
            };
            let (mut lower, mut upper) = ends(z_upper_quantile(gamma));
            if x == 0.0 {
                lower = 0.0;
            }
            if x == n {
                upper = 1.0;
            }
            if let Some(p0) = p0 {
                if method == ProportionMethod::AgrestiCoull {
                    let alpha_l = if p0 < phat { level_reaching(|g| ends(z_upper_quantile(g)).0 - p0, TINY) } else { 0.5 };
                    let alpha_u = if p0 > phat { level_reaching(|g| p0 - ends(z_upper_quantile(g)).1, TINY) } else { 0.5 };
                    p = Some(one_sided_pair(alpha_l, alpha_u, input.alternative));
                } else {
                    let z = (phat - p0) / (p0 * (1.0 - p0) / n).sqrt();
                    statistic = Some(z);
                    p = Some(normal_p(z, input.alternative));
                }
            }
            (lower, upper)
        }
    };
    let (lower, upper) = sided(lower, upper, input.alternative);
    ProportionRow { n, events: x, proportion: phat, lower, upper, statistic, p }
}

/// 1 Proportion.
pub fn one_proportion(input: &OneProportionInput) -> Result<OneProportionOutput, EngineError> {
    check_level(input.level)?;
    if input.hypothesized.is_some_and(|p0| !(p0 > 0.0 && p0 < 1.0)) {
        return Err(EngineError::new("The hypothesized proportion is not between 0 and 1."));
    }
    let samples =
        input.samples.iter().map(|sample| counts(sample).map(|(x, n)| one_proportion_row(x, n, input))).collect::<Result<_, _>>()?;
    Ok(OneProportionOutput { samples })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwoProportionsInput {
    pub first: ProportionSample,
    pub second: ProportionSample,
    pub hypothesized: f64,
    pub alternative: Alternative,
    pub level: f64,
    pub pooled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProportionCounts {
    #[serde(rename = "N")]
    pub n: f64,
    pub events: f64,
    pub proportion: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TwoProportionsOutput {
    pub first: ProportionCounts,
    pub second: ProportionCounts,
    pub difference: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The Z statistic and its p-value; none where the standard error is 0.
    pub statistic: Option<f64>,
    pub p: Option<f64>,
    /// Fisher's exact test, for a hypothesized difference of 0.
    pub fisher: Option<f64>,
}

/// Fisher's exact test of x1 events in n1 trials against x2 in n2, as common quality software's help describes
/// it: the hypergeometric distribution of x1 given the events' total, whose two-sided p-value adds
/// the other side of the mode from the first count no more probable than x1 (ties counted, as R
/// and SciPy count them). Each tail is summed outward from its first count until the terms
/// stop mattering, so the time grows with the distribution's spread rather than the counts.
pub(crate) fn fisher(x1: f64, n1: f64, x2: f64, n2: f64, alternative: Alternative) -> f64 {
    let (total, events) = (n1 + n2, x1 + x2);
    let (low, high) = ((events - n2).max(0.0), n1.min(events));
    let f = |k: f64| hypergeometric_pmf(k, n1, n2, events);
    // The mode: the first count of the largest probability.
    let mode = ((events + 1.0) * (n1 + 1.0) / (total + 2.0)).floor().clamp(low, high);
    let mode = if mode > low && f(mode - 1.0) >= f(mode) { mode - 1.0 } else { mode };
    // f summed from `from` away from the mode (step −1 or 1) to the end, the terms falling.
    // The sum is compensated (Neumaier's): at counts near 10¹⁰ it adds hundreds of thousands of
    // terms, whose plain sum would lose 1e-13.
    let outward = |from: f64, step: f64| {
        let (mut sum, mut carry, mut k) = (0.0f64, 0.0f64, from);
        while (low..=high).contains(&k) {
            let term = f(k);
            let next = sum + term;
            carry += if sum.abs() >= term { (sum - next) + term } else { (term - next) + sum };
            sum = next;
            if term <= sum * 1e-18 {
                break;
            }
            k += step;
        }
        sum + carry
    };
    let cdf = |k: f64| {
        if k < low {
            0.0
        } else if k < mode {
            outward(k, -1.0)
        } else {
            (1.0 - outward(k + 1.0, 1.0)).max(0.0)
        }
    };
    let sf = |k: f64| {
        if k > high {
            0.0
        } else if k > mode {
            outward(k, 1.0)
        } else {
            (1.0 - outward(k - 1.0, -1.0)).max(0.0)
        }
    };
    match alternative {
        Alternative::Less => cdf(x1).min(1.0),
        Alternative::Greater => sf(x1).min(1.0),
        Alternative::NotEqual => {
            let bound = f(x1) * (1.0 + TIE);
            if f(mode) <= bound {
                return 1.0;
            }
            // The first count past the mode, on the other side, no more probable than x1: the
            // probabilities fall away from the mode, so by halving.
            let (mut inside, mut outside) = (mode, if x1 < mode { high + 1.0 } else { low - 1.0 });
            while (outside - inside).abs() > 1.0 {
                let middle = ((inside + outside) / 2.0).floor();
                if f(middle) <= bound { outside = middle } else { inside = middle }
            }
            let other = if x1 < mode { sf(outside) } else { cdf(outside) };
            ((if x1 < mode { cdf(x1) } else { sf(x1) }) + other).min(1.0)
        }
    }
}

/// 2 Proportions: the first proportion minus the second.
pub fn two_proportions(input: &TwoProportionsInput) -> Result<TwoProportionsOutput, EngineError> {
    check_level(input.level)?;
    if input.pooled && input.hypothesized != 0.0 {
        return Err(EngineError::new("A pooled estimate tests a difference of 0 only."));
    }
    if !(input.hypothesized > -1.0 && input.hypothesized < 1.0) {
        return Err(EngineError::new("The hypothesized difference is not between -1 and 1."));
    }
    let ((x1, n1), (x2, n2)) = (counts(&input.first)?, counts(&input.second)?);
    let (p1, p2) = (x1 / n1, x2 / n2);
    let difference = p1 - p2;
    let se = (p1 * (1.0 - p1) / n1 + p2 * (1.0 - p2) / n2).sqrt();
    let half = z_upper_quantile(tail_level(input.level, input.alternative)) * se;
    let (lower, upper) = sided(difference - half, difference + half, input.alternative);
    let statistic = if input.pooled {
        let pool = (x1 + x2) / (n1 + n2);
        difference / (pool * (1.0 - pool) * (1.0 / n1 + 1.0 / n2)).sqrt()
    } else {
        (difference - input.hypothesized) / se
    };
    let statistic = statistic.is_finite().then_some(statistic);
    let p = statistic.map(|z| normal_p(z, input.alternative));
    let fisher = (input.hypothesized == 0.0).then(|| fisher(x1, n1, x2, n2, input.alternative));
    let counts = |n: f64, events: f64| ProportionCounts { n, events, proportion: events / n };
    Ok(TwoProportionsOutput { first: counts(n1, x1), second: counts(n2, x2), difference, lower, upper, statistic, p, fisher })
}

// ---- Poisson rates -----------------------------------------------------------------------------

/// A sample of counts: a column's values, or its total and size.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoissonSample {
    #[serde(default)]
    pub values: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub total: Option<f64>,
    #[serde(default)]
    pub n: Option<f64>,
}

/// A sample's total occurrences and size; every count is a whole number, 0 or more.
fn poisson_counts(sample: &PoissonSample) -> Result<(f64, f64), EngineError> {
    let (total, n) = match sample {
        PoissonSample { values: Some(values), total: None, n: None } => {
            let data = present(values);
            if data.iter().any(|&v| !whole(v)) {
                return Err(EngineError::new("A Poisson sample's counts are whole numbers, 0 or more."));
            }
            (data.iter().sum::<f64>(), data.len() as f64)
        }
        PoissonSample { values: None, total: Some(total), n: Some(n) } => (*total, *n),
        _ => return Err(EngineError::new("A sample takes either its values, or its total and size.")),
    };
    if !whole(total) || !whole(n) || n < 1.0 {
        return Err(EngineError::new("A sample needs at least one count, and a total of 0 or more, in whole numbers."));
    }
    Ok((total, n))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PoissonMethod {
    Exact,
    Normal,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnePoissonInput {
    pub samples: Vec<PoissonSample>,
    pub length: f64,
    pub hypothesized: Option<f64>,
    pub alternative: Alternative,
    pub level: f64,
    pub method: PoissonMethod,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PoissonRow {
    #[serde(rename = "N")]
    pub n: f64,
    pub total: f64,
    pub rate: f64,
    /// The mean occurrences per unit: the rate times the length.
    pub mean: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub statistic: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OnePoissonOutput {
    pub samples: Vec<PoissonRow>,
}

/// The exact two-sided p-value of s occurrences against a mean μ: the likelihood ratio's two tails,
/// G(y) = (y/(eμ))^y e^μ equal on both sides; one-sided above eμ.
fn poisson_two_sided(s: f64, mean: f64) -> f64 {
    let e = std::f64::consts::E;
    if s == mean {
        return 1.0;
    }
    if s > e * mean {
        return poisson_ge(s, mean);
    }
    // ln G(y) = y ln(y/(e·mean)) + mean = mean·((1 + d) ln(1 + d) − d) with d = y/mean − 1,
    // by its series near d = 0, where the closed form would cancel to mean·ε (whole counts at a
    // mean of 1e12).
    let log_g = |y: f64| {
        let d = (y - mean) / mean;
        if d <= -1.0 {
            return mean;
        }
        let shape = if d.abs() < 0.1 {
            let (mut sum, mut power, mut k) = (0.0, d, 1.0);
            loop {
                power *= -d;
                k += 1.0;
                let term = -power / (k * (k - 1.0));
                sum += term;
                if term.abs() <= f64::EPSILON * sum.abs() * 0.25 {
                    break sum;
                }
            }
        } else {
            (1.0 + d) * d.ln_1p() - d
        };
        mean * shape
    };
    let target = log_g(s);
    // The other side's first count at most as probable as s is settled on whole counts, not by
    // rounding the root: at a mean of 1e12 the root can fall a millionth of a count from one.
    let p = if s < mean {
        // With no occurrences the root is e·mean itself, the bracket's end, where rounding can
        // leave no change of sign: then the end is the root (M4 review: p = 1 in place of 7.7e-53).
        let root = solve(|y| log_g(y) - target, mean, e * mean);
        let mut y = if root.is_nan() { e * mean } else { root }.ceil();
        if log_g(y - 1.0) >= target && y - 1.0 > mean {
            y -= 1.0;
        } else if log_g(y) < target {
            y += 1.0;
        }
        poisson_le(s, mean) + poisson_ge(y, mean)
    } else {
        let root = solve(|y| target - log_g(y), 0.0, mean);
        let mut y = if root.is_nan() { 0.0 } else { root }.floor();
        if log_g(y + 1.0) >= target && y + 1.0 < mean {
            y += 1.0;
        } else if y >= 0.0 && log_g(y) < target {
            y -= 1.0;
        }
        poisson_le(y, mean) + poisson_ge(s, mean)
    };
    p.min(1.0)
}

fn one_poisson_row(s: f64, n: f64, input: &OnePoissonInput) -> PoissonRow {
    let t = input.length;
    let rate = s / (n * t);
    let gamma = tail_level(input.level, input.alternative);
    let (lower, upper) = match input.method {
        PoissonMethod::Exact => (
            if s == 0.0 { 0.0 } else { chi2_quantile(gamma, 2.0 * s) / (2.0 * n * t) },
            chi2_quantile(1.0 - gamma, 2.0 * s + 2.0) / (2.0 * n * t),
        ),
        PoissonMethod::Normal => {
            let half = z_upper_quantile(gamma) * (rate / (n * t)).sqrt();
            (rate - half, rate + half)
        }
    };
    let (mut statistic, mut p) = (None, None);
    if let Some(hypothesized) = input.hypothesized {
        let mean = n * hypothesized * t;
        match input.method {
            PoissonMethod::Exact => {
                p = Some(match input.alternative {
                    Alternative::Greater => poisson_ge(s, mean),
                    Alternative::Less => poisson_le(s, mean),
                    Alternative::NotEqual => poisson_two_sided(s, mean),
                });
            }
            PoissonMethod::Normal => {
                let z = (rate - hypothesized) / (hypothesized / (n * t)).sqrt();
                statistic = Some(z);
                p = Some(normal_p(z, input.alternative));
            }
        }
    }
    let (lower, upper) = sided(lower, upper, input.alternative);
    PoissonRow { n, total: s, rate, mean: s / n, lower, upper, statistic, p }
}

fn check_length(length: f64) -> Result<(), EngineError> {
    if length > 0.0 && length.is_finite() { Ok(()) } else { Err(EngineError::new("The length of observation is not above 0.")) }
}

/// 1-Sample Poisson Rate.
pub fn one_poisson(input: &OnePoissonInput) -> Result<OnePoissonOutput, EngineError> {
    check_level(input.level)?;
    check_length(input.length)?;
    if input.hypothesized.is_some_and(|rate| !(rate > 0.0 && rate.is_finite())) {
        return Err(EngineError::new("The hypothesized rate is not above 0."));
    }
    let samples =
        input.samples.iter().map(|sample| poisson_counts(sample).map(|(s, n)| one_poisson_row(s, n, input))).collect::<Result<_, _>>()?;
    Ok(OnePoissonOutput { samples })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwoPoissonInput {
    pub first: PoissonSample,
    pub second: PoissonSample,
    pub length: f64,
    pub hypothesized: f64,
    pub alternative: Alternative,
    pub level: f64,
    pub pooled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PoissonTotals {
    #[serde(rename = "N")]
    pub n: f64,
    pub total: f64,
    pub rate: f64,
    pub mean: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TwoPoissonOutput {
    pub first: PoissonTotals,
    pub second: PoissonTotals,
    pub difference: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The Z statistic and its p-value; none where the standard error is 0.
    pub statistic: Option<f64>,
    pub p: Option<f64>,
    /// The exact test of equal rates, for a hypothesized difference of 0.
    pub exact: Option<f64>,
}

/// 2-Sample Poisson Rate: the first rate minus the second.
pub fn two_poisson(input: &TwoPoissonInput) -> Result<TwoPoissonOutput, EngineError> {
    check_level(input.level)?;
    check_length(input.length)?;
    if input.pooled && input.hypothesized != 0.0 {
        return Err(EngineError::new("A pooled rate tests a difference of 0 only."));
    }
    let ((s, m), (u, n)) = (poisson_counts(&input.first)?, poisson_counts(&input.second)?);
    let t = input.length;
    let (rx, ry) = (s / (m * t), u / (n * t));
    let difference = rx - ry;
    let se = (rx / (m * t) + ry / (n * t)).sqrt();
    let half = z_upper_quantile(tail_level(input.level, input.alternative)) * se;
    let (lower, upper) = sided(difference - half, difference + half, input.alternative);
    let statistic = if input.pooled {
        let pool = (s + u) / ((m + n) * t);
        difference / (pool * (1.0 / (m * t) + 1.0 / (n * t))).sqrt()
    } else {
        (difference - input.hypothesized) / se
    };
    let statistic = statistic.is_finite().then_some(statistic);
    let p = statistic.map(|z| normal_p(z, input.alternative));
    let exact = (input.hypothesized == 0.0).then(|| {
        let (w, p0) = (s + u, m / (m + n));
        let (below, above) = (binom_le(s, w, p0), binom_ge(s, w, p0));
        match input.alternative {
            Alternative::Less => below,
            Alternative::Greater => above,
            Alternative::NotEqual if below.min(above) <= 0.5 => (2.0 * below.min(above)).min(1.0),
            Alternative::NotEqual => 1.0,
        }
    });
    let totals = |total: f64, size: f64, rate: f64| PoissonTotals { n: size, total, rate, mean: total / size };
    Ok(TwoPoissonOutput { first: totals(s, m, rx), second: totals(u, n, ry), difference, lower, upper, statistic, p, exact })
}

// ---- Variances ---------------------------------------------------------------------------------

/// A sample: a column's values, or its size and standard deviation.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VarianceSample {
    #[serde(default)]
    pub values: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub n: Option<f64>,
    #[serde(default)]
    pub stdev: Option<f64>,
}

/// A sample's values (none for summarized data), size and variance.
fn variance_sample(sample: &VarianceSample) -> Result<(Option<Vec<f64>>, f64, f64), EngineError> {
    let (data, n, variance) = match sample {
        VarianceSample { values: Some(values), n: None, stdev: None } => {
            let data = present(values);
            let (n, variance) = (data.len() as f64, variance_of(&data));
            (Some(data), n, variance)
        }
        VarianceSample { values: None, n: Some(n), stdev: Some(stdev) } => (None, *n, stdev * stdev),
        _ => return Err(EngineError::new("A sample takes either its values, or its size and standard deviation.")),
    };
    if n.is_nan() || n < 2.0 || !whole(n) || !(variance > 0.0 && variance.is_finite()) {
        return Err(EngineError::new("A sample needs at least two values, and a standard deviation above 0."));
    }
    Ok((data, n, variance))
}

fn mean_of(data: &[f64]) -> f64 {
    fsum(data.iter().copied()) / data.len() as f64
}

fn variance_of(data: &[f64]) -> f64 {
    let mean = mean_of(data);
    fsum(data.iter().map(|v| (v - mean) * (v - mean))) / (data.len() as f64 - 1.0)
}

fn sorted(data: &[f64]) -> Vec<f64> {
    let mut sorted = data.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted
}

/// The mean trimmed of g = n/(2√(n − 4)) values at each end, with the fraction of the last one;
/// the plain mean for 5 values or fewer.
fn trimmed_mean(data: &[f64]) -> f64 {
    let n = data.len() as f64;
    let xs = sorted(data);
    if n <= 5.0 {
        return mean_of(&xs);
    }
    let g = n / (2.0 * (n - 4.0).sqrt());
    let k = g.floor() as usize;
    let fraction = g - k as f64;
    let last = xs.len() - k - 1;
    let ends = [(1.0 - fraction) * xs[k], (1.0 - fraction) * xs[last]];
    fsum(xs[k + 1..last].iter().copied().chain(ends)) / (n - 2.0 * g)
}

/// Σ(x − m)⁴ about the trimmed mean m: about its rounded value, corrected once by the trimmed mean
/// of the deviations from it, which the rounding leaves (values near 1,670 with a spread of 1 would
/// otherwise lose 1e-13 of the sum).
pub(crate) fn fourth_moment(data: &[f64]) -> f64 {
    let rough = trimmed_mean(data);
    let deviations: Vec<f64> = data.iter().map(|v| v - rough).collect();
    let correction = trimmed_mean(&deviations);
    fsum(deviations.iter().map(|d| (d - correction).powi(4)))
}

pub(crate) fn median(data: &[f64]) -> f64 {
    let xs = sorted(data);
    let k = xs.len();
    if k % 2 == 1 { xs[k / 2] } else { (xs[k / 2 - 1] + xs[k / 2]) / 2.0 }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneVarianceInput {
    pub samples: Vec<VarianceSample>,
    /// The hypothesized standard deviation.
    pub hypothesized: Option<f64>,
    pub alternative: Alternative,
    pub level: f64,
}

/// An interval for σ and a p-value.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bonett {
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChiSquare {
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub statistic: Option<f64>,
    pub df: f64,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VarianceRow {
    #[serde(rename = "N")]
    pub n: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "Variance")]
    pub variance: f64,
    /// Bonett's method, from a column's values with more values than its z.
    pub bonett: Option<Bonett>,
    pub chisquare: ChiSquare,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OneVarianceOutput {
    pub samples: Vec<VarianceRow>,
}

/// Bonett's interval for σ and the p-value of σ = σ0; none when n is not above z.
fn bonett_one(data: &[f64], level: f64, alternative: Alternative, sigma0: Option<f64>) -> Option<Bonett> {
    let n = data.len() as f64;
    let s2 = variance_of(data);
    let kurtosis = n * fourth_moment(data) / ((n - 1.0) * s2).powi(2);
    let se = ((kurtosis - (n - 3.0) / n) / (n - 1.0)).sqrt();
    // The ends of the one-sided interval at level 1 − γ.
    let ends = |gamma: f64| {
        let z = z_upper_quantile(gamma);
        let c = n / (n - z);
        ((c * s2 * (-c * z * se).exp()).sqrt(), (c * s2 * (c * z * se).exp()).sqrt())
    };
    let gamma = tail_level(level, alternative);
    if n <= z_upper_quantile(gamma) || !se.is_finite() {
        return None;
    }
    let (lower, upper) = ends(gamma);
    let p = sigma0.map(|target| {
        let smallest = ndtr(-n) * (1.0 + 1e-9) + TINY;
        let s = s2.sqrt();
        let alpha_l = if target < s { level_reaching(|g| ends(g).0 - target, smallest) } else { 0.5 };
        let alpha_u = if target > s { level_reaching(|g| target - ends(g).1, smallest) } else { 0.5 };
        one_sided_pair(alpha_l, alpha_u, alternative)
    });
    let (lower, upper) = sided(lower, upper, alternative);
    Some(Bonett { lower, upper, p })
}

/// The chi-square interval for σ and the test of σ = σ0.
fn chi_square_one(n: f64, s2: f64, level: f64, alternative: Alternative, sigma0: Option<f64>) -> ChiSquare {
    let df = n - 1.0;
    let gamma = tail_level(level, alternative);
    let lower = (df * s2 / chi2_quantile(1.0 - gamma, df)).sqrt();
    let upper = (df * s2 / chi2_quantile(gamma, df)).sqrt();
    let statistic = sigma0.map(|sigma0| df * s2 / (sigma0 * sigma0));
    let p = statistic.map(|x| {
        let (below, above) = (chi2_le(x, df), chi2_ge(x, df));
        match alternative {
            Alternative::Less => below,
            Alternative::Greater => above,
            Alternative::NotEqual => (2.0 * below.min(above)).min(1.0),
        }
    });
    let (lower, upper) = sided(lower, upper, alternative);
    ChiSquare { lower, upper, statistic, df, p }
}

fn check_positive(value: Option<f64>, what: &str) -> Result<(), EngineError> {
    if value.is_some_and(|v| !(v > 0.0 && v.is_finite())) {
        return Err(EngineError::new(format!("The hypothesized {what} is not above 0.")));
    }
    Ok(())
}

/// 1 Variance, of the standard deviation.
/// The power of two the variance tests work in: the k that brings the largest deviation from a
/// sample's mean (or a summary's standard deviation) into [1, 2) when it lies outside
/// [2⁻¹²⁸, 2¹²⁸], else 0; or, when that would take a value past the largest double, the k that
/// brings the largest value there (`unit_shift`). Squares and fourth powers then stay clear of
/// overflow and of the subnormals, and since scaling by a power of two is exact, the results scaled
/// back are those of an exponent range wide enough (M4 review: Bonett's interval was off in its
/// 5th digit at 1e-80 and gone from 1e80 on).
fn variance_shift(samples: &[&VarianceSample]) -> i32 {
    let (mut spreads, mut values) = (Vec::new(), Vec::new());
    for sample in samples {
        if let Some(column) = &sample.values {
            let data = present(column);
            if !data.is_empty() {
                let mean = mean_of(&data);
                spreads.extend(data.iter().map(|v| v - mean));
            }
            values.extend(data);
        }
        if let Some(stdev) = sample.stdev {
            spreads.push(stdev);
        }
    }
    let k = deviation_shift(&spreads);
    if values.iter().any(|v| !ldexp(*v, k).is_finite()) { crate::anova::unit_shift(&values) } else { k }
}

/// A sample in units of 2^−k.
fn shifted_sample(sample: &VarianceSample, k: i32) -> VarianceSample {
    VarianceSample {
        values: sample.values.as_ref().map(|values| values.iter().map(|v| v.map(|v| ldexp(v, k))).collect()),
        n: sample.n,
        stdev: sample.stdev.map(|v| ldexp(v, k)),
    }
}

/// A standard deviation in units of 2^−k back in the data's own.
fn back(value: Option<f64>, k: i32) -> Option<f64> {
    value.map(|v| ldexp(v, -k))
}

pub fn one_variance(input: &OneVarianceInput) -> Result<OneVarianceOutput, EngineError> {
    check_level(input.level)?;
    check_positive(input.hypothesized, "standard deviation")?;
    let k = variance_shift(&input.samples.iter().collect::<Vec<_>>());
    if k == 0 {
        return one_variance_in_units(input);
    }
    let shifted = OneVarianceInput {
        samples: input.samples.iter().map(|sample| shifted_sample(sample, k)).collect(),
        hypothesized: input.hypothesized.map(|v| ldexp(v, k)),
        ..input.clone()
    };
    let mut output = one_variance_in_units(&shifted)?;
    for row in &mut output.samples {
        row.stdev = ldexp(row.stdev, -k);
        row.variance = ldexp(row.variance, -2 * k);
        if let Some(bonett) = &mut row.bonett {
            (bonett.lower, bonett.upper) = (back(bonett.lower, k), back(bonett.upper, k));
        }
        (row.chisquare.lower, row.chisquare.upper) = (back(row.chisquare.lower, k), back(row.chisquare.upper, k));
    }
    Ok(output)
}

fn one_variance_in_units(input: &OneVarianceInput) -> Result<OneVarianceOutput, EngineError> {
    let samples = input
        .samples
        .iter()
        .map(|sample| {
            let (data, n, s2) = variance_sample(sample)?;
            let bonett = data.and_then(|data| bonett_one(&data, input.level, input.alternative, input.hypothesized));
            let chisquare = chi_square_one(n, s2, input.level, input.alternative, input.hypothesized);
            Ok(VarianceRow { n, stdev: s2.sqrt(), variance: s2, bonett, chisquare })
        })
        .collect::<Result<_, EngineError>>()?;
    Ok(OneVarianceOutput { samples })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwoVariancesInput {
    pub first: VarianceSample,
    pub second: VarianceSample,
    /// The hypothesized ratio of the standard deviations.
    pub hypothesized: f64,
    pub alternative: Alternative,
    pub level: f64,
    /// The F test for normal data, rather than Bonett's and Levene's methods.
    pub normal: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VarianceSummary {
    #[serde(rename = "N")]
    pub n: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "Variance")]
    pub variance: f64,
    /// The interval for σ: Bonett's, or the chi-square one with the F test.
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// An interval for the ratio of standard deviations and a test of it; `df1` is none for a test
/// without degrees of freedom or a t statistic.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RatioTest {
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub statistic: Option<f64>,
    pub df1: Option<f64>,
    pub df2: Option<f64>,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TwoVariancesOutput {
    pub first: VarianceSummary,
    pub second: VarianceSummary,
    /// The first standard deviation over the second.
    pub ratio: f64,
    pub bonett: Option<RatioTest>,
    pub levene: Option<RatioTest>,
    pub f: Option<RatioTest>,
}

/// Bonett's interval and test of the ratio of standard deviations.
fn bonett_two(x1: &[f64], x2: &[f64], rho0: f64, level: f64, alternative: Alternative) -> RatioTest {
    let (n1, n2) = (x1.len() as f64, x2.len() as f64);
    let (v1, v2) = (variance_of(x1), variance_of(x2));
    let (q1, q2) = (fourth_moment(x1), fourth_moment(x2));
    let (r1, r2) = ((n1 - 3.0) / n1, (n2 - 3.0) / n2);
    let se = |rho: f64| {
        let kurtosis = (n1 + n2) * (q1 + rho.powi(4) * q2) / ((n1 - 1.0) * v1 + rho * rho * (n2 - 1.0) * v2).powi(2);
        ((kurtosis - r1) / (n1 - 1.0) + (kurtosis - r2) / (n2 - 1.0)).sqrt()
    };
    let z = z_upper_quantile(tail_level(level, alternative));
    // Bonett's small-sample factor needs more values than z in each sample: with fewer there is
    // no interval at this level.
    let (lower, upper) = if n1 > z && n2 > z {
        let equalizer = n1 / (n1 - z) * (n2 - z) / n2;
        let centre = (equalizer * v1 / v2).ln();
        let middle = centre / 2.0;
        let lower = solve(|log_rho| centre - 2.0 * log_rho - z * se(log_rho.exp()), middle - 50.0, middle).exp();
        let upper = solve(|log_rho| centre - 2.0 * log_rho + z * se(log_rho.exp()), middle, middle + 50.0).exp();
        (lower, upper)
    } else {
        (f64::NAN, f64::NAN)
    };
    let se0 = se(rho0);
    // α_L for the ratio of a to b: P(Z > z_L), z_L the smallest root of common quality software's L. With equal
    // sizes L is a line, whose root is Bonett's Z itself, however far out.
    let tail = |na: f64, nb: f64, va: f64, vb: f64, rho: f64| {
        if na == nb {
            return ndtr(-((va / vb).ln() - (rho * rho).ln()) / se0);
        }
        bonett_root(na, nb, (va / vb).ln() - (rho * rho).ln(), se0).map_or(0.0, |z| ndtr(-z))
    };
    let alpha_l = tail(n1, n2, v1, v2, rho0);
    let alpha_u = tail(n2, n1, v2, v1, 1.0 / rho0);
    let p = match alternative {
        Alternative::Greater => alpha_l,
        Alternative::Less => alpha_u,
        Alternative::NotEqual => (2.0 * alpha_l.min(alpha_u)).min(1.0),
    };
    let (statistic, df1) = if n1 == n2 {
        let zz = ((v1 / v2).ln() - (rho0 * rho0).ln()) / se0;
        if alternative == Alternative::NotEqual { (Some(zz * zz), Some(1.0)) } else { (Some(zz), None) }
    } else {
        (None, None)
    };
    let (lower, upper) = sided(lower, upper, alternative);
    RatioTest { lower, upper, statistic, df1, df2: None, p }
}

/// Levene's test of the ratio of standard deviations, on the absolute deviations from the medians
/// (the second's scaled by ρ0), with its interval.
fn levene_two(x1: &[f64], x2: &[f64], rho0: f64, level: f64, alternative: Alternative) -> RatioTest {
    let (n1, n2) = (x1.len() as f64, x2.len() as f64);
    let (e1, e2) = (median(x1), median(x2));
    let z1: Vec<f64> = x1.iter().map(|v| (v - e1).abs()).collect();
    let z2: Vec<f64> = x2.iter().map(|v| (v - e2).abs()).collect();
    let scaled: Vec<f64> = z2.iter().map(|v| rho0 * v).collect();
    let (ma, mb) = (mean_of(&z1), mean_of(&scaled));
    let df2 = n1 + n2 - 2.0;
    let pooled = (variance_of(&z1) * (n1 - 1.0) + variance_of(&scaled) * (n2 - 1.0)) / df2;
    let t = (ma - mb) / (pooled * (1.0 / n1 + 1.0 / n2)).sqrt();
    let (statistic, df1, p) = match alternative {
        Alternative::NotEqual => (t * t, Some(1.0), f_tails(t * t, 1.0, df2).1),
        Alternative::Greater => (t, None, if t >= 0.0 { t_upper_tail(t, df2) } else { 1.0 - t_upper_tail(-t, df2) }),
        Alternative::Less => (t, None, if t < 0.0 { t_upper_tail(-t, df2) } else { 1.0 - t_upper_tail(t, df2) }),
    };
    let (m1, m2) = (mean_of(&z1), mean_of(&z2));
    let share = (1.0 / n1 + 1.0 / n2) / df2;
    let (w1, w2) = ((n1 - 1.0) * share * variance_of(&z1), (n2 - 1.0) * share * variance_of(&z2));
    let tq = t_quantile(1.0 - tail_level(level, alternative), df2);
    let inner = w2 * m1 * m1 + w1 * m2 * m2 - tq * tq * w1 * w2;
    let root = (inner >= 0.0).then(|| inner.sqrt());
    let denominator = m2 * m2 - tq * tq * w2;
    // With no spread in either sample's deviations (two values each) there is no interval.
    let root = root.filter(|_| w1 > 0.0 || w2 > 0.0);
    let lower = root.filter(|_| tq < m1 / w1.sqrt()).map(|r| (m1 * m2 - tq * r) / denominator);
    let upper = root.filter(|_| tq < m2 / w2.sqrt()).map(|r| (m1 * m2 + tq * r) / denominator);
    let lower = lower.filter(|_| alternative != Alternative::Less);
    let upper = upper.filter(|_| alternative != Alternative::Greater);
    RatioTest { lower, upper, statistic: Some(statistic), df1, df2: Some(df2), p }
}

/// 2 Variances, of the ratio of the first standard deviation to the second.
pub fn two_variances(input: &TwoVariancesInput) -> Result<TwoVariancesOutput, EngineError> {
    check_level(input.level)?;
    check_positive(Some(input.hypothesized), "ratio")?;
    // Both samples in the same units, so every ratio and test is unchanged (`variance_shift`).
    let k = variance_shift(&[&input.first, &input.second]);
    if k == 0 {
        return two_variances_in_units(input);
    }
    let shifted = TwoVariancesInput { first: shifted_sample(&input.first, k), second: shifted_sample(&input.second, k), ..input.clone() };
    let mut output = two_variances_in_units(&shifted)?;
    for summary in [&mut output.first, &mut output.second] {
        summary.stdev = ldexp(summary.stdev, -k);
        summary.variance = ldexp(summary.variance, -2 * k);
        (summary.lower, summary.upper) = (back(summary.lower, k), back(summary.upper, k));
    }
    Ok(output)
}

fn two_variances_in_units(input: &TwoVariancesInput) -> Result<TwoVariancesOutput, EngineError> {
    let (d1, n1, v1) = variance_sample(&input.first)?;
    let (d2, n2, v2) = variance_sample(&input.second)?;
    let ratio = (v1 / v2).sqrt();
    let (level, alternative, rho0) = (input.level, input.alternative, input.hypothesized);
    let data = match (d1, d2) {
        (Some(d1), Some(d2)) if !input.normal => Some((d1, d2)),
        _ => None,
    };
    let summary = |n: f64, v: f64, data: Option<&Vec<f64>>| {
        let (lower, upper) = match data {
            Some(data) => bonett_one(data, level, alternative, None).map_or((None, None), |b| (b.lower, b.upper)),
            None => {
                let c = chi_square_one(n, v, level, alternative, None);
                (c.lower, c.upper)
            }
        };
        VarianceSummary { n, stdev: v.sqrt(), variance: v, lower, upper }
    };
    let first = summary(n1, v1, data.as_ref().map(|d| &d.0));
    let second = summary(n2, v2, data.as_ref().map(|d| &d.1));
    let (bonett, levene, f) = match &data {
        Some((d1, d2)) => (Some(bonett_two(d1, d2, rho0, level, alternative)), Some(levene_two(d1, d2, rho0, level, alternative)), None),
        None => {
            let statistic = (v1 / v2) / (rho0 * rho0);
            let (below, above) = f_tails(statistic, n1 - 1.0, n2 - 1.0);
            let p = match alternative {
                Alternative::Less => below,
                Alternative::Greater => above,
                Alternative::NotEqual => (2.0 * below.min(above)).min(1.0),
            };
            let gamma = tail_level(level, alternative);
            let lower = ratio / f_quantile(1.0 - gamma, n1 - 1.0, n2 - 1.0).sqrt();
            let upper = ratio / f_quantile(gamma, n1 - 1.0, n2 - 1.0).sqrt();
            let (lower, upper) = sided(lower, upper, alternative);
            (None, None, Some(RatioTest { lower, upper, statistic: Some(statistic), df1: Some(n1 - 1.0), df2: Some(n2 - 1.0), p }))
        }
    };
    Ok(TwoVariancesOutput { first, second, ratio, bonett, levene, f })
}
