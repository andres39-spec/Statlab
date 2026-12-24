//! Stat › Equivalence Tests: 1-sample, 2-sample, paired and 2×2 crossover, each by TOST,
//! Schuirmann's two one-sided t tests: the lower test of H₀: D ≤ δ₁ and the upper of H₀: D ≥ δ₂.
//! "between" (δ₁ < D < δ₂) takes the larger p-value, "greater" (D > δ₁) the lower test's and
//! "less" (D < δ₂) the upper's. The interval for equivalence at 100(1 − α)% is Berger and Hsu's
//! [min(C, D_L), max(C, D_U)], C being 0 (1 for a ratio) or the nearer limit when the limits do
//! not hold it, as common quality software's help gives it; "between" also gives the 100(1 − 2α)% interval
//! [D_L, D_U]. A ratio of means (2-sample and paired) is tested at each limit ρ by the t of
//! x̄_T − ρ·x̄_R, and its bounds are Fieller's, the ρ where the one-sided test just rejects; a ratio
//! by log transformation runs the difference test on ln y. The Show-code Python (statlab-report's
//! `scripts/equivalence.rs`) computes the same with NumPy and SciPy, and
//! scripts/references/equivalenceTests.py holds both to mpmath and the Learn articles' examples.

use serde::{Deserialize, Serialize};
use statlab_core::moments::{deviation_shift, mean_sd};
use statlab_core::pymath::ldexp;
use statlab_core::roots::brentq;
use statlab_core::scipy::{t_quantile, t_upper_tail};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::descriptive::present;
use crate::factor_plots::Factor;
use crate::means_tests::{Sample, SampleStatistics, centered, statistics_of, welch_df};

/// What equivalence means: the difference between the limits, above the lower one, or below the
/// upper one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hypothesis {
    Between,
    Greater,
    Less,
}

/// What is tested: the difference of the means, their ratio (Fieller), or their ratio by log
/// transformation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    #[default]
    Difference,
    Ratio,
    Log,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneSampleInput {
    pub sample: Sample,
    pub target: f64,
    /// Whether the limits are multiples of the target.
    #[serde(default)]
    pub multiply: bool,
    pub hypothesis: Hypothesis,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub level: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwoSampleInput {
    pub test: Sample,
    pub reference: Sample,
    #[serde(default)]
    pub form: Form,
    #[serde(default)]
    pub pooled: bool,
    pub hypothesis: Hypothesis,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub level: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedInput {
    pub test: Vec<Option<f64>>,
    pub reference: Vec<Option<f64>>,
    #[serde(default)]
    pub form: Form,
    pub hypothesis: Hypothesis,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub level: f64,
}

/// A 2×2 crossover in stacked columns: the response, and each row's subject, period and
/// treatment; `test` is the test treatment's level.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossoverInput {
    pub response: Vec<Option<f64>>,
    pub subject: Factor,
    pub period: Factor,
    pub treatment: Factor,
    pub test: usize,
    #[serde(default)]
    pub form: Form,
    pub hypothesis: Hypothesis,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub level: f64,
}

/// One of the two one-sided tests: at a limit, its t, degrees of freedom and p-value.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LimitTest {
    pub limit: f64,
    pub t: f64,
    pub df: f64,
    pub p: f64,
}

/// A crossover's period effect or carryover: its estimate and two-sided t test.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Effect {
    pub estimate: f64,
    pub se: f64,
    pub t: f64,
    pub df: f64,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquivalenceOutput {
    /// The sample (1-sample), test and reference (2-sample; paired with their differences).
    pub samples: Vec<SampleStatistics>,
    /// The difference, or the ratio.
    pub estimate: f64,
    /// Its standard error (on the log scale for a ratio by logs); none for Fieller's ratio.
    pub se: Option<f64>,
    /// Its degrees of freedom; none for Fieller's ratio by Welch's, each test having its own.
    pub df: Option<f64>,
    /// The pooled standard deviation (2-sample with equal variances; crossover, s_pd).
    pub pooled: Option<f64>,
    pub lower_limit: Option<f64>,
    pub upper_limit: Option<f64>,
    pub tests: Vec<LimitTest>,
    pub p: f64,
    /// The 100(1 − α)% interval for equivalence, or its one bound.
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The 100(1 − 2α)% interval ("between" only).
    pub lower2: Option<f64>,
    pub upper2: Option<f64>,
    /// Paired: the rows missing either value; crossover: the rows missing anything.
    pub missing: Option<usize>,
    /// Crossover: each sequence's half differences (reference first, test first), the period
    /// effect, the carryover test and the subjects left out for missing a period.
    pub sequences: Option<Vec<SampleStatistics>>,
    pub period: Option<Effect>,
    pub carryover: Option<Effect>,
    pub dropped: Option<usize>,
}

/// The limits, checked against the hypothesis and form.
#[derive(Clone, Copy)]
struct Limits {
    hypothesis: Hypothesis,
    lower: Option<f64>,
    upper: Option<f64>,
    alpha: f64,
}

fn limits(hypothesis: Hypothesis, lower: Option<f64>, upper: Option<f64>, level: f64, ratio: bool) -> Result<Limits, EngineError> {
    if !(level > 0.5 && level < 1.0) {
        return Err(EngineError::new("The confidence level must be between 50% and 100%."));
    }
    let lower = (hypothesis != Hypothesis::Less).then_some(lower).flatten();
    let upper = (hypothesis != Hypothesis::Greater).then_some(upper).flatten();
    let needed = match hypothesis {
        Hypothesis::Between => lower.is_some() && upper.is_some(),
        Hypothesis::Greater => lower.is_some(),
        Hypothesis::Less => upper.is_some(),
    };
    if !needed || lower.into_iter().chain(upper).any(|v| !v.is_finite()) {
        return Err(EngineError::new("The hypothesis needs its equivalence limits."));
    }
    if let (Some(a), Some(b)) = (lower, upper)
        && a >= b
    {
        return Err(EngineError::new("The lower limit must be below the upper limit."));
    }
    if ratio && lower.into_iter().chain(upper).any(|v| v <= 0.0) {
        return Err(EngineError::new("The limits of a ratio must be above 0."));
    }
    Ok(Limits { hypothesis, lower, upper, alpha: 1.0 - level })
}

/// P(T > t) and P(T <= t) for Student's t.
fn sf(t: f64, nu: f64) -> f64 {
    if t.is_nan() || nu.is_nan() {
        f64::NAN
    } else if t >= 0.0 {
        t_upper_tail(t, nu)
    } else {
        1.0 - t_upper_tail(-t, nu)
    }
}

fn cdf(t: f64, nu: f64) -> f64 {
    if t.is_nan() || nu.is_nan() {
        f64::NAN
    } else if t < 0.0 {
        t_upper_tail(-t, nu)
    } else {
        1.0 - t_upper_tail(t, nu)
    }
}

/// The larger p-value, NaN if either is.
fn largest(ps: &[f64]) -> f64 {
    ps.iter().fold(f64::NEG_INFINITY, |most, &p| if most.is_nan() || p.is_nan() { f64::NAN } else { most.max(p) })
}

/// The tests and intervals, with the bounds D_L and D_U already worked out (on the reported scale).
struct Tost {
    tests: Vec<LimitTest>,
    p: f64,
    lower: Option<f64>,
    upper: Option<f64>,
    lower2: Option<f64>,
    upper2: Option<f64>,
}

/// Berger and Hsu's interval from D_L and D_U, `one` the point of no difference.
fn intervals(limits: Limits, tests: Vec<LimitTest>, bounds: (f64, f64), one: f64) -> Tost {
    let p = largest(&tests.iter().map(|test| test.p).collect::<Vec<_>>());
    let (d_l, d_u) = bounds;
    let (lower, upper, lower2, upper2) = match (limits.hypothesis, limits.lower, limits.upper) {
        (Hypothesis::Between, Some(a), Some(b)) => {
            let c = one.max(a).min(b);
            let low = if d_l.is_nan() { f64::NAN } else { c.min(d_l) };
            let high = if d_u.is_nan() { f64::NAN } else { c.max(d_u) };
            (Some(low), Some(high), Some(d_l), Some(d_u))
        }
        (Hypothesis::Greater, ..) => (Some(d_l), None, None, None),
        _ => (None, Some(d_u), None, None),
    };
    Tost { tests, p, lower, upper, lower2, upper2 }
}

/// TOST of a difference `d` with standard error `se` and `df` degrees of freedom; with `log`, d is
/// a log ratio, the limits ratios, and the bounds are given back as ratios.
fn tost(d: f64, se: f64, df: f64, limits: Limits, log: bool) -> Tost {
    let enough = se > 0.0 && se.is_finite() && df > 0.0;
    let scale = |limit: f64| if log { limit.ln() } else { limit };
    let back = |x: f64| if log { x.exp() } else { x };
    let mut tests = Vec::new();
    if let Some(limit) = limits.lower {
        let t = if enough { (d - scale(limit)) / se } else { f64::NAN };
        tests.push(LimitTest { limit, t, df, p: sf(t, df) });
    }
    if let Some(limit) = limits.upper {
        let t = if enough { (d - scale(limit)) / se } else { f64::NAN };
        tests.push(LimitTest { limit, t, df, p: cdf(t, df) });
    }
    let half = if enough { t_quantile(1.0 - limits.alpha, df) * se } else { f64::NAN };
    intervals(limits, tests, (back(d - half), back(d + half)), if log { 1.0 } else { 0.0 })
}

/// Brent's method as SciPy's brentq with its default relative tolerance, to the last bits.
fn root(f: impl FnMut(f64) -> f64, a: f64, b: f64) -> f64 {
    brentq(f, a, b, 1e-300, 4.0 * f64::EPSILON, 200).map_or(f64::NAN, |found| found.root)
}

/// TOST of a ratio of positive means by Fieller's method: `t_of(ρ)` is the t of x̄_T − ρ·x̄_R and
/// `df_of(ρ)` its degrees of freedom. The lower bound is the ρ in (0, estimate) where the lower
/// one-sided test just rejects at α (none if it rejects at no ρ above 0); the upper, the ρ past
/// the estimate where the upper test just does, searched by doubling (none where the reference
/// mean is too uncertain for one).
fn fieller(t_of: impl Fn(f64) -> f64, df_of: impl Fn(f64) -> f64, estimate: f64, limits: Limits) -> Tost {
    let mut tests = Vec::new();
    if let Some(limit) = limits.lower {
        let (t, df) = (t_of(limit), df_of(limit));
        tests.push(LimitTest { limit, t, df, p: sf(t, df) });
    }
    if let Some(limit) = limits.upper {
        let (t, df) = (t_of(limit), df_of(limit));
        tests.push(LimitTest { limit, t, df, p: cdf(t, df) });
    }
    let q = |r: f64| t_quantile(1.0 - limits.alpha, df_of(r));
    let below = |r: f64| t_of(r) - q(r);
    let above = |r: f64| t_of(r) + q(r);
    let usable = estimate.is_finite() && estimate > 0.0 && !below(0.0).is_nan();
    let d_l = if usable && below(0.0) > 0.0 { root(below, 0.0, estimate) } else { f64::NAN };
    let mut d_u = f64::NAN;
    if usable {
        let mut high = estimate;
        for _ in 0..64 {
            high *= 2.0;
            if above(high) < 0.0 {
                d_u = root(above, estimate, high);
                break;
            }
        }
    }
    intervals(limits, tests, (d_l, d_u), 1.0)
}

/// An output with only what every test fills in.
fn output(
    samples: Vec<SampleStatistics>,
    estimate: f64,
    se: Option<f64>,
    df: Option<f64>,
    limits: Limits,
    tost: Tost,
) -> EquivalenceOutput {
    EquivalenceOutput {
        samples,
        estimate,
        se,
        df,
        pooled: None,
        lower_limit: limits.lower,
        upper_limit: limits.upper,
        tests: tost.tests,
        p: tost.p,
        lower: tost.lower,
        upper: tost.upper,
        lower2: tost.lower2,
        upper2: tost.upper2,
        missing: None,
        sequences: None,
        period: None,
        carryover: None,
        dropped: None,
    }
}

/// 1-sample: the mean against a target.
pub fn one_sample(input: &OneSampleInput) -> Result<EquivalenceOutput, EngineError> {
    let mut limits = limits(input.hypothesis, input.lower, input.upper, input.level, false)?;
    if !input.target.is_finite() {
        return Err(EngineError::new("The target must be a number."));
    }
    if input.multiply {
        if input.target <= 0.0 {
            return Err(EngineError::new("Limits as multiples of the target need a target above 0."));
        }
        limits.lower = limits.lower.map(|v| v * input.target);
        limits.upper = limits.upper.map(|v| v * input.target);
    }
    let statistics = statistics_of(&input.sample)?;
    let d = centered(&input.sample, statistics.mean, input.target);
    let df = statistics.n - 1.0;
    let se = statistics.se;
    let tost = tost(d, se, df, limits, false);
    Ok(output(vec![statistics], d, Some(se), Some(df), limits, tost))
}

/// The statistics of a column's values, or NaN where it has none, from `values` (the log of each
/// when the test takes them).
fn stats_of(values: &[f64], missing: Option<f64>) -> SampleStatistics {
    let (mean, stdev) = mean_sd(values);
    let n = values.len() as f64;
    SampleStatistics { n, missing, mean, stdev, se: stdev / n.sqrt() }
}

/// Every value above 0, as a ratio by logs needs; the logs.
fn logs(values: &[f64]) -> Result<Vec<f64>, EngineError> {
    if values.iter().any(|&v| v <= 0.0 || v.is_infinite()) {
        return Err(EngineError::new("A ratio by log transformation needs every value above 0."));
    }
    Ok(values.iter().map(|v| v.ln()).collect())
}

/// 2-sample: the test mean against the reference mean.
pub fn two_sample(input: &TwoSampleInput) -> Result<EquivalenceOutput, EngineError> {
    let limits = limits(input.hypothesis, input.lower, input.upper, input.level, input.form != Form::Difference)?;
    let (shown_a, shown_b) = (statistics_of(&input.test)?, statistics_of(&input.reference)?);
    let (a, b) = if input.form == Form::Log {
        let (Some(test), Some(reference)) = (&input.test.values, &input.reference.values) else {
            return Err(EngineError::new("A ratio by log transformation needs the data, not their summary."));
        };
        (stats_of(&logs(&present(test))?, None), stats_of(&logs(&present(reference))?, None))
    } else {
        (shown_a.clone(), shown_b.clone())
    };
    // Standard errors and the pooled standard deviation by `hypot`, so that no standard deviation
    // is squared: squares past 1e154 overflow, and below 1e-162 underflow.
    let (se_a, se_b) = (a.stdev / a.n.sqrt(), b.stdev / b.n.sqrt());
    let df_pooled = a.n + b.n - 2.0;
    let sp = if input.pooled {
        let term = |s: &SampleStatistics| if s.n > 1.0 { (s.n - 1.0).sqrt() * s.stdev } else { 0.0 };
        Some(term(&a).hypot(term(&b)) / df_pooled.sqrt())
    } else {
        None
    };
    let enough = a.n >= 2.0 && b.n >= 2.0;
    let mut result = match input.form {
        Form::Ratio => {
            if !(a.mean > 0.0 && b.mean > 0.0) {
                return Err(EngineError::new("A ratio needs both means above 0."));
            }
            let estimate = a.mean / b.mean;
            let t_of = |r: f64| {
                let se = match sp {
                    Some(sp) => sp * (1.0 / a.n + r * r / b.n).sqrt(),
                    None => se_a.hypot(r * se_b),
                };
                if enough && se > 0.0 { (a.mean - r * b.mean) / se } else { f64::NAN }
            };
            let df_of = |r: f64| if sp.is_some() { df_pooled } else { welch_df(se_a, r * se_b, a.n, b.n) };
            let tost = fieller(t_of, df_of, estimate, limits);
            output(vec![shown_a, shown_b], estimate, None, sp.map(|_| df_pooled), limits, tost)
        }
        form => {
            let d = a.mean - b.mean;
            let (se, df) = match sp {
                Some(sp) => (sp * (1.0 / a.n + 1.0 / b.n).sqrt(), df_pooled),
                None => (se_a.hypot(se_b), welch_df(se_a, se_b, a.n, b.n)),
            };
            let se = if enough { se } else { f64::NAN };
            let log = form == Form::Log;
            let tost = tost(d, se, df, limits, log);
            output(vec![shown_a, shown_b], if log { d.exp() } else { d }, Some(se), Some(df), limits, tost)
        }
    };
    result.pooled = sp;
    Ok(result)
}

/// Paired: each row's test value against its reference value.
pub fn paired(input: &PairedInput) -> Result<EquivalenceOutput, EngineError> {
    let limits = limits(input.hypothesis, input.lower, input.upper, input.level, input.form != Form::Difference)?;
    let rows = input.test.len().max(input.reference.len());
    let (mut test, mut reference) = (Vec::new(), Vec::new());
    for row in 0..rows {
        let (t, r) = (input.test.get(row).copied().flatten(), input.reference.get(row).copied().flatten());
        if let (Some(t), Some(r)) = (t.filter(|v| !v.is_nan()), r.filter(|v| !v.is_nan())) {
            test.push(t);
            reference.push(r);
        }
    }
    let (shown_t, shown_r) = (stats_of(&test, None), stats_of(&reference, None));
    let n = test.len() as f64;
    let df = n - 1.0;
    let mut result = match input.form {
        Form::Ratio => {
            if !(shown_t.mean > 0.0 && shown_r.mean > 0.0) {
                return Err(EngineError::new("A ratio needs both means above 0."));
            }
            let estimate = shown_t.mean / shown_r.mean;
            let t_of = |r: f64| {
                let (mean, sd) = mean_sd(&test.iter().zip(&reference).map(|(t, x)| t - r * x).collect::<Vec<_>>());
                let se = sd / n.sqrt();
                if n >= 2.0 && se > 0.0 { mean / se } else { f64::NAN }
            };
            let differences = stats_of(&test.iter().zip(&reference).map(|(t, r)| t - r).collect::<Vec<_>>(), None);
            let tost = fieller(t_of, |_| df, estimate, limits);
            output(vec![shown_t, shown_r, differences], estimate, None, Some(df), limits, tost)
        }
        form => {
            let log = form == Form::Log;
            let differences: Vec<f64> = if log {
                logs(&test)?.iter().zip(&logs(&reference)?).map(|(t, r)| t - r).collect()
            } else {
                test.iter().zip(&reference).map(|(t, r)| t - r).collect()
            };
            let mut d = stats_of(&differences, None);
            // Differences the same in decimal part in binary by a few units in the last place of
            // the values; a spread no larger than that is rounding, not variation, as in the
            // paired t.
            let scale = test.iter().chain(&reference).fold(0.0_f64, |most, v| most.max(v.abs()));
            if !log && d.stdev <= 4.0 * f64::EPSILON * scale {
                d.stdev = 0.0;
                d.se = 0.0;
            }
            let se = if n >= 2.0 { d.se } else { f64::NAN };
            let tost = tost(d.mean, se, df, limits, log);
            let estimate = if log { d.mean.exp() } else { d.mean };
            output(vec![shown_t, shown_r, d], estimate, Some(se), Some(df), limits, tost)
        }
    };
    result.missing = Some(rows - test.len());
    Ok(result)
}

/// √(Σ(v − mean)²/df) over sets of values with their means, in one compensated sum; deviations
/// past 2¹²⁸ or below 2⁻¹²⁸ in size are squared in units of a power of two, which is exact.
fn root_squares(sets: [(&[f64], f64); 2], df: f64) -> f64 {
    let deviations: Vec<f64> = sets.iter().flat_map(|(values, mean)| values.iter().map(move |v| v - mean)).collect();
    let k = deviation_shift(&deviations);
    ldexp((fsum(deviations.iter().map(|d| ldexp(*d, k) * ldexp(*d, k))) / df).sqrt(), -k)
}

/// A two-sided t test of an estimate.
fn effect(estimate: f64, se: f64, df: f64) -> Effect {
    let t = if se > 0.0 && se.is_finite() { estimate / se } else { f64::NAN };
    Effect { estimate, se, t, df, p: if t.is_nan() { f64::NAN } else { 2.0 * t_upper_tail(t.abs(), df) } }
}

/// 2×2 crossover: the test treatment against the reference from each subject's two periods.
pub fn crossover(input: &CrossoverInput) -> Result<EquivalenceOutput, EngineError> {
    let limits = limits(input.hypothesis, input.lower, input.upper, input.level, input.form == Form::Log)?;
    if input.form == Form::Ratio {
        return Err(EngineError::new("A crossover tests a difference or a ratio by log transformation."));
    }
    if input.period.levels != 2 || input.treatment.levels != 2 || input.test >= 2 {
        return Err(EngineError::new("A 2×2 crossover needs a period column with two values and a treatment column with two."));
    }
    let log = input.form == Form::Log;
    // Each subject's (treatment, value) in each period.
    let mut cells: Vec<[Option<(usize, f64)>; 2]> = vec![[None; 2]; input.subject.levels];
    let mut lost = 0;
    let rows = input.response.len().max(input.subject.of.len()).max(input.period.of.len()).max(input.treatment.of.len());
    for i in 0..rows {
        let value = input.response.get(i).copied().flatten().filter(|v| !v.is_nan());
        let at = |factor: &Factor| factor.of.get(i).copied().flatten();
        let (Some(value), Some(s), Some(p), Some(t)) = (value, at(&input.subject), at(&input.period), at(&input.treatment)) else {
            lost += 1;
            continue;
        };
        if s >= input.subject.levels || p >= 2 || t >= 2 {
            return Err(EngineError::new("A row names a level its column does not have."));
        }
        if value.is_infinite() || (log && value <= 0.0) {
            return Err(EngineError::new(if log {
                "A ratio by log transformation needs every value above 0."
            } else {
                "Every value must be finite."
            }));
        }
        if cells[s][p].replace((t, value)).is_some() {
            return Err(EngineError::new("Each subject may have only one value in each period."));
        }
    }
    let f = |y: f64| if log { y.ln() } else { y };
    // Reference first (RT) and test first (TR): each subject's half difference and total.
    let (mut pd, mut totals) = ([Vec::new(), Vec::new()], [Vec::new(), Vec::new()]);
    let mut dropped = 0;
    for subject in &cells {
        match subject {
            [Some((t1, y1)), Some((t2, y2))] => {
                if t1 == t2 {
                    return Err(EngineError::new("Each subject must receive both treatments, one in each period."));
                }
                let sequence = usize::from(*t1 == input.test);
                pd[sequence].push((f(*y1) - f(*y2)) / 2.0);
                totals[sequence].push(f(*y1) + f(*y2));
            }
            [None, None] => {}
            _ => dropped += 1,
        }
    }
    let (n1, n2) = (pd[0].len(), pd[1].len());
    if n1 == 0 || n2 == 0 || n1 + n2 < 3 {
        return Err(EngineError::new("A crossover needs subjects in both sequences, and at least three in all."));
    }
    let sequences = [stats_of(&pd[0], None), stats_of(&pd[1], None)];
    let df = (n1 + n2 - 2) as f64;
    let root_n = (1.0 / n1 as f64 + 1.0 / n2 as f64).sqrt();
    let s_pd = root_squares([(&pd[0], sequences[0].mean), (&pd[1], sequences[1].mean)], df);
    let se = s_pd * root_n;
    let d = sequences[1].mean - sequences[0].mean;
    let tost = tost(d, se, df, limits, log);
    let mut result = output(Vec::new(), if log { d.exp() } else { d }, Some(se), Some(df), limits, tost);
    result.pooled = Some(s_pd);
    result.period = Some(effect(-(sequences[0].mean + sequences[1].mean), se, df));
    let (a, b) = (mean_sd(&totals[0]).0, mean_sd(&totals[1]).0);
    let s_total = root_squares([(&totals[0], a), (&totals[1], b)], df);
    result.carryover = Some(effect(a - b, s_total * root_n, df));
    result.sequences = Some(sequences.to_vec());
    result.missing = Some(lost);
    result.dropped = Some(dropped);
    Ok(result)
}
