//! Repairable systems (P11, Stat › Reliability/Survival › Repairable systems): how often machines
//! that fail, are repaired and go on need a repair, and whether that is getting worse. New code
//! rather than a translation, by the methods common quality software's help describes; where it
//! differs, the results say so.
//!
//! For each group of systems, watched from 0 to an age of their own:
//!
//! - The mean cumulative function of the repairs (or of their cost) with the robust variance of
//!   Lawless and Nadeau (1995) and limits on its logarithm, kept in running sums over the repairs in
//!   double-double arithmetic; for two groups, the difference and Cook and Lawless's pseudo-score
//!   test of equal functions.
//! - The power law process, u(t) = (β/θ)(t/θ)^(β − 1), by maximum likelihood (β the root of its
//!   profile score, by Newton's method within a bracket), by the estimate conditional on the number
//!   of repairs or by least squares, or a constant rate; the repairs expected, the intensity and the
//!   mean time between repairs at chosen ages, and the repairs to expect next, with limits from the
//!   information matrix, and exact ones where they are known.
//! - Tests of trend against a constant rate: MIL-HDBK-189's and Laplace's, pooled over the systems and
//!   on the total time on test, and Anderson and Darling's on the latter.
//! - Tests that the systems share one shape, or one constant rate.
//!
//! Every length is worked against the longest watch, so ages near 1e±150 keep their digits. Held to
//! the e-Handbook's reliability growth example and mpmath from the definitions
//! (`scripts/references/repairableSystems.py`).

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::incomplete::gamma_inc_inv;
use statlab_core::moments::deviation_shift;
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::recurrent::{anderson_darling_tail, failure_truncated_limits, time_truncated_limits};
use statlab_core::scipy::ndtr;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::basic_tests::chi2_ge;
use crate::cox::ChiSquare;

/// The most ages to give the estimates at.
const MOST_AGES: usize = 50;

/// The most groups.
const MOST_GROUPS: usize = 10;

/// The most Newton steps for the shape.
const MOST_STEPS: usize = 200;

const NO_REPAIRS: &str =
    "No system in one of the groups was repaired, so no pattern can be fitted: choose the constant rate, which needs none.";
const ALL_AT_THE_END: &str =
    "Every repair came at the very end of the longest watch, so the shape runs off to infinity: the power law needs repairs before it.";
const FEW_REPAIRS: &str = "The conditional estimate leaves out the last repair of each system watched only until it, and no repair is left before the end: choose maximum likelihood, or give each system's end of watch.";
const FEW_AGES: &str = "Least squares needs repairs at two ages or more.";

fn default_level() -> f64 {
    0.95
}

fn default_model() -> String {
    "power-law".to_owned()
}

fn default_method() -> String {
    "ml".to_owned()
}

/// One system: the ages at its repairs, what each cost, the age its watch ended, whether that was
/// its last repair, and its group.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct System {
    pub times: Vec<f64>,
    #[serde(default)]
    pub costs: Option<Vec<f64>>,
    pub end: f64,
    #[serde(default)]
    pub failure: bool,
    #[serde(default)]
    pub group: usize,
}

/// The systems, the model ("power-law" or "poisson"), its method ("ml", "conditional" or
/// "least-squares"), the level of the intervals, the ages to give the estimates at (none: the
/// group's longest watch) and how far ahead to expect repairs.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RepairableInput {
    pub systems: Vec<System>,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_method")]
    pub method: String,
    #[serde(default = "default_level")]
    pub level: f64,
    #[serde(default)]
    pub at: Vec<f64>,
    #[serde(default)]
    pub ahead: Option<f64>,
}

/// An estimate with its standard error and limits.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estimate {
    pub estimate: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// The mean cumulative function, a step at each age of repair.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeanCumulative {
    pub time: Vec<f64>,
    pub at_risk: Vec<usize>,
    pub repairs: Vec<usize>,
    pub mcf: Vec<Option<f64>>,
    pub se: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

/// The estimates at one age: the repairs expected by then, the rate then and one over it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AtAge {
    pub time: f64,
    pub expected: Estimate,
    pub intensity: Estimate,
    pub mtbf: Estimate,
}

/// A fitted model. The power law has a shape, a scale θ and λ = θ^−β; the constant rate a rate and
/// its mean time between repairs.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthFit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<Estimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Estimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lambda: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<Estimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtbf: Option<Estimate>,
    pub log_likelihood: Option<f64>,
    /// The shape's exact limits, by chi-square, and its estimate with the bias taken off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact_shape: Option<Limits>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unbiased: Option<f64>,
    /// One system's exact limits of the intensity at the end of its watch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<Limits>,
    pub at: Vec<AtAge>,
    /// The repairs to expect over all the systems of the group in the next stretch of use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ahead: Option<Estimate>,
    /// That the systems share one shape (power law) or one rate (constant rate).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equal: Option<ChiSquare>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct NormalTest {
    pub z: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct AndersonDarling {
    pub a2: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrendTests {
    pub mil: ChiSquare,
    pub laplace: NormalTest,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad: Option<AndersonDarling>,
}

/// The tests of trend, and each repair's share of the total time on test.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Trend {
    pub pooled: Option<TrendTests>,
    pub ttt: Option<TrendTests>,
    pub total_time: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairGroup {
    pub systems: usize,
    pub repairs: usize,
    /// The systems whose watch ended at their last repair.
    pub failure_truncated: usize,
    /// The ages of all the systems added up, and the longest.
    pub observed: Option<f64>,
    pub longest: f64,
    pub mcf: MeanCumulative,
    pub fit: GrowthFit,
    pub trend: Option<Trend>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Difference {
    pub time: Vec<f64>,
    pub difference: Vec<Option<f64>>,
    pub se: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
    pub test: Option<ChiSquare>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairableOutput {
    pub groups: Vec<RepairGroup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difference: Option<Difference>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn chi_square(df: usize, chi: f64) -> ChiSquare {
    let chi = finite(chi).map(|v| v.max(0.0)).filter(|_| df > 0);
    ChiSquare { df, chi, p: chi.map(|v| chi2_ge(v, df as f64)) }
}

/// ln(b/a) for a ≤ b, from their exact difference when they are close.
fn ln_ratio(b: f64, a: f64) -> f64 {
    if a >= b / 2.0 { ((b - a) / a).ln_1p() } else { (b / a).ln() }
}

fn check(input: &RepairableInput) -> Result<usize, EngineError> {
    let err = |message: &str| Err(EngineError::new(message));
    if input.systems.is_empty() {
        return err("There are no systems to follow.");
    }
    for s in &input.systems {
        if !s.end.is_finite() || s.end <= 0.0 {
            return err("Each system must be watched for some time: its last age must be above 0.");
        }
        if s.times.iter().any(|t| t.is_nan() || *t <= 0.0) {
            return err("The ages at repairs must be above 0.");
        }
        if s.times.iter().any(|&t| t > s.end) {
            return err("A repair comes after the end of its system's watch.");
        }
        if s.failure && !s.times.contains(&s.end) {
            return err("A system watched until its last repair must end at it.");
        }
        if s.costs.as_ref().is_some_and(|c| c.len() != s.times.len() || c.iter().any(|v| !v.is_finite() || *v < 0.0)) {
            return err("Each repair needs a cost of at least 0.");
        }
    }
    let groups = input.systems.iter().map(|s| s.group).max().unwrap_or(0) + 1;
    if groups > MOST_GROUPS || (0..groups).any(|g| input.systems.iter().all(|s| s.group != g)) {
        return Err(EngineError::new(format!("The groups must be numbered from 0, up to {MOST_GROUPS} of them, each with a system.")));
    }
    if input.level.is_nan() || input.level <= 0.0 || input.level >= 1.0 {
        return err("The confidence level must be above 0 and below 1.");
    }
    if input.at.len() > MOST_AGES || input.at.iter().any(|t| !t.is_finite() || *t <= 0.0) {
        return Err(EngineError::new(format!("The ages to give the estimates at must be up to {MOST_AGES} numbers above 0.")));
    }
    if input.ahead.is_some_and(|h| !h.is_finite() || h <= 0.0) {
        return err("The time ahead must be above 0.");
    }
    if !["power-law", "poisson"].contains(&input.model.as_str()) {
        return err("The model must be power-law or poisson.");
    }
    if !["ml", "conditional", "least-squares"].contains(&input.method.as_str()) {
        return err("The method must be ml, conditional or least-squares.");
    }
    Ok(groups)
}

/// A group's repairs in order of age: (age, its system's place in the group, cost), and the order
/// in which its systems leave.
struct Course {
    repairs: Vec<(f64, usize, f64)>,
    /// (End of watch, system), rising.
    ends: Vec<(f64, usize)>,
}

impl Course {
    fn of(systems: &[&System]) -> Course {
        let mut repairs: Vec<(f64, usize, f64)> = systems
            .iter()
            .enumerate()
            .flat_map(|(i, s)| s.times.iter().enumerate().map(move |(j, &t)| (t, i, s.costs.as_ref().map_or(1.0, |c| c[j]))))
            .collect();
        repairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut ends: Vec<(f64, usize)> = systems.iter().enumerate().map(|(i, s)| (s.end, i)).collect();
        ends.sort_by(|a, b| a.0.total_cmp(&b.0));
        Course { repairs, ends }
    }

    /// The repairs of one age at a time.
    fn ages(&self) -> impl Iterator<Item = &[(f64, usize, f64)]> {
        self.repairs.chunk_by(|a, b| a.0 == b.0)
    }
}

/// The mean cumulative function with its variance after each age, in double-double.
struct Steps {
    table: MeanCumulative,
    /// Age, M and its variance.
    exact: Vec<(f64, Dd, Dd)>,
}

/// Costs in units of a power of two near the largest, so that squares neither overflow nor vanish.
fn cost_shift(courses: &[Course]) -> i32 {
    let largest = courses.iter().flat_map(|c| &c.repairs).map(|r| r.2).fold(0.0, f64::max);
    if largest > 0.0 { -(largest.log2().round() as i32) } else { 0 }
}

fn mean_cumulative(course: &Course, shift: i32, z: f64) -> Steps {
    let n = course.ends.len();
    // Each system's part of the variance is own − A(t up to its end), A = Σ mean/at risk: the sum of
    // the squares over the systems still watched is Σ own² − 2AΣ own + at risk·A², and a system that
    // leaves takes its own square along.
    let mut own = vec![Dd::ZERO; n];
    let (mut squares, mut sums, mut a, mut left) = (Dd::ZERO, Dd::ZERO, Dd::ZERO, Dd::ZERO);
    let (mut total, mut gone) = (Dd::ZERO, 0);
    let mut steps = Steps { table: MeanCumulative::default(), exact: Vec::new() };
    let back = |v: Dd| finite(v.scale(-shift).to_f64());
    for repairs in course.ages() {
        let age = repairs[0].0;
        while course.ends[gone].0 < age {
            let i = course.ends[gone].1;
            let rest = own[i] - a;
            left = left + rest * rest;
            squares = squares - own[i] * own[i];
            sums = sums - own[i];
            gone += 1;
        }
        let at_risk = n - gone;
        let risk = Dd::new(at_risk as f64);
        let cost = repairs.iter().fold(Dd::ZERO, |acc, r| acc + Dd::new(r.2).scale(shift));
        let mean = cost / risk;
        total = total + mean;
        for r in repairs {
            let add = Dd::new(r.2).scale(shift) / risk;
            squares = squares + add * (own[r.1] + own[r.1] + add);
            sums = sums + add;
            own[r.1] = own[r.1] + add;
        }
        a = a + mean / risk;
        let mut variance = squares - a * (sums + sums) + risk * a * a + left;
        if variance.hi < 0.0 || variance.hi < 1e-28 * squares.hi {
            variance = Dd::ZERO;
        }
        let table = &mut steps.table;
        table.time.push(age);
        table.at_risk.push(at_risk);
        table.repairs.push(repairs.len());
        table.mcf.push(back(total));
        let se = (n > 1).then(|| variance.sqrt());
        table.se.push(se.and_then(back));
        let limit = |sign: f64| {
            let (m, se) = (total.to_f64(), se?.to_f64());
            if m > 0.0 { back(Dd::new(m * (sign * z * se / m).exp())) } else { None }
        };
        table.lower.push(limit(-1.0));
        table.upper.push(limit(1.0));
        steps.exact.push((age, total, variance));
    }
    steps
}

/// The first group's function less the second's while both have systems watched, with the test that
/// the two are one.
fn difference(courses: &[Course], steps: &[Steps], shift: i32, z: f64) -> Difference {
    let last = courses.iter().map(|c| c.ends[c.ends.len() - 1].0).fold(f64::INFINITY, f64::min);
    let mut ages: Vec<f64> = steps.iter().flat_map(|s| s.exact.iter().map(|e| e.0)).filter(|&t| t <= last).collect();
    ages.sort_by(f64::total_cmp);
    ages.dedup();
    let known = courses.iter().all(|c| c.ends.len() > 1);
    let mut out = Difference { time: Vec::new(), difference: Vec::new(), se: Vec::new(), lower: Vec::new(), upper: Vec::new(), test: None };
    let back = |v: f64| finite(Dd::new(v).scale(-shift).to_f64());
    let mut at = [0, 0];
    let mut now = [(Dd::ZERO, Dd::ZERO); 2];
    // The test: U = Σ w(mean₁ − mean₂) with w = n₁n₂/(n₁ + n₂), and each system's part of its variance
    // Σ (w/n_g)(own − mean) over its watch.
    let mut gone = [0, 0];
    let mut repair = [0, 0];
    let mut own: Vec<Vec<Dd>> = courses.iter().map(|c| vec![Dd::ZERO; c.ends.len()]).collect();
    let mut run = [Dd::ZERO; 2];
    let mut score = Dd::ZERO;
    let mut variance = Dd::ZERO;
    for &age in &ages {
        for g in 0..2 {
            while at[g] < steps[g].exact.len() && steps[g].exact[at[g]].0 <= age {
                now[g] = (steps[g].exact[at[g]].1, steps[g].exact[at[g]].2);
                at[g] += 1;
            }
            while courses[g].ends[gone[g]].0 < age {
                let rest = own[g][courses[g].ends[gone[g]].1] - run[g];
                variance = variance + rest * rest;
                gone[g] += 1;
            }
        }
        let risk = [0, 1].map(|g| Dd::new((courses[g].ends.len() - gone[g]) as f64));
        let w = risk[0] * risk[1] / (risk[0] + risk[1]);
        for g in 0..2 {
            let share = w / risk[g];
            let mut cost = Dd::ZERO;
            while repair[g] < courses[g].repairs.len() && courses[g].repairs[repair[g]].0 <= age {
                let (_, i, c) = courses[g].repairs[repair[g]];
                let c = Dd::new(c).scale(shift);
                cost = cost + c;
                own[g][i] = own[g][i] + share * c;
                repair[g] += 1;
            }
            let mean = cost / risk[g];
            run[g] = run[g] + share * mean;
            score = if g == 0 { score + w * mean } else { score - w * mean };
        }
        let d = (now[0].0 - now[1].0).to_f64();
        let se = (now[0].1 + now[1].1).sqrt().to_f64();
        out.time.push(age);
        out.difference.push(back(d));
        out.se.push(if known { back(se) } else { None });
        out.lower.push(if known { back(d - z * se) } else { None });
        out.upper.push(if known { back(d + z * se) } else { None });
    }
    for g in 0..2 {
        for &(_, i) in &courses[g].ends[gone[g]..] {
            let rest = own[g][i] - run[g];
            variance = variance + rest * rest;
        }
    }
    if known && variance.hi > 0.0 {
        out.test = Some(chi_square(1, (score * score / variance).to_f64()));
    }
    out
}

/// What the models need of a group, against its longest watch L: aᵢ = ln(L/Tᵢ) for each system and
/// the sum over the repairs of ln(L/t).
struct Lengths {
    longest: f64,
    a: Vec<f64>,
    /// Σ ln(L/tᵢⱼ) and Σ ln(Tᵢ/tᵢⱼ).
    from_longest: f64,
    from_own: f64,
    repairs: f64,
    /// The repairs that did not end a watch.
    before_end: f64,
}

impl Lengths {
    fn of(systems: &[&System]) -> Lengths {
        let longest = systems.iter().map(|s| s.end).fold(0.0, f64::max);
        let all = || systems.iter().flat_map(|s| s.times.iter().map(move |&t| (s.end, t)));
        let repairs = all().count() as f64;
        Lengths {
            longest,
            a: systems.iter().map(|s| ln_ratio(longest, s.end)).collect(),
            from_longest: fsum(all().map(|(_, t)| ln_ratio(longest, t))),
            from_own: fsum(all().map(|(end, t)| ln_ratio(end, t))),
            repairs,
            before_end: repairs - systems.iter().filter(|s| s.failure).count() as f64,
        }
    }

    /// Σ wᵢ, E[a] and Var[a] with the weights wᵢ = (Tᵢ/L)^β.
    fn weighed(&self, beta: f64) -> (f64, f64, f64) {
        let w: Vec<f64> = self.a.iter().map(|a| (-beta * a).exp()).collect();
        let total = fsum(w.iter().copied());
        let mean = fsum(w.iter().zip(&self.a).map(|(w, a)| w * a)) / total;
        let spread = fsum(w.iter().zip(&self.a).map(|(w, a)| w * (a - mean) * (a - mean))) / total;
        (total, mean, spread)
    }

    /// The shape of highest likelihood: where 1/β − s + E[a] is 0, s the mean of ln(L/t), which falls
    /// all the way from infinity at 0 to −s.
    fn shape(&self) -> Result<f64, EngineError> {
        let s = self.from_longest / self.repairs;
        let score = |beta: f64| {
            let (_, mean, spread) = self.weighed(beta);
            (1.0 / beta - (s - mean), 1.0 / (beta * beta) + spread)
        };
        if s.is_nan() || s <= 0.0 {
            return Err(EngineError::new(ALL_AT_THE_END));
        }
        // E[a] ≥ 0, so the root is at 1/s or above it.
        let (mut lo, mut hi) = (1.0 / s, 2.0 / s);
        let mut widenings = 0;
        while score(hi).0 > 0.0 {
            lo = hi;
            hi *= 2.0;
            widenings += 1;
            if widenings > 200 {
                return Err(EngineError::new(ALL_AT_THE_END));
            }
        }
        let mut beta = lo;
        for _ in 0..MOST_STEPS {
            let (value, slope) = score(beta);
            if value > 0.0 {
                lo = lo.max(beta);
            } else if value < 0.0 {
                hi = hi.min(beta);
            } else {
                return Ok(beta);
            }
            // Newton's on 1/β's own scale keeps a step from running past the bracket; else halve it.
            let mut next = beta + value / slope;
            if !(lo..=hi).contains(&next) {
                next = lo + (hi - lo) / 2.0;
            }
            if (next - beta).abs() <= 2.0 * f64::EPSILON * beta {
                return Ok(next);
            }
            beta = next;
        }
        Ok(beta)
    }
}

/// The variance of (β, φ) with φ the ln of the repairs expected by the longest watch's end.
#[derive(Clone, Copy)]
struct Covariance {
    beta: f64,
    both: f64,
    phi: f64,
}

/// exp(value) with its delta-method error, from the value's slopes on β and φ.
fn on_log(value: f64, slopes: (f64, f64), covariance: Option<Covariance>, z: f64) -> Estimate {
    let estimate = value.exp();
    let Some(c) = covariance else { return Estimate { estimate: finite(estimate), se: None, lower: None, upper: None } };
    let (b, p) = slopes;
    let se = (b * b * c.beta + 2.0 * b * p * c.both + p * p * c.phi).max(0.0).sqrt();
    Estimate {
        estimate: finite(estimate),
        se: finite(estimate * se),
        lower: finite((value - z * se).exp()),
        upper: finite((value + z * se).exp()),
    }
}

fn power_law(systems: &[&System], input: &RepairableInput, z: f64) -> Result<GrowthFit, EngineError> {
    let lengths = Lengths::of(systems);
    let n = lengths.repairs;
    if n == 0.0 {
        return Err(EngineError::new(NO_REPAIRS));
    }
    let m = lengths.before_end;
    let alpha = 1.0 - input.level;
    let unit = lengths.longest;
    let ln_unit = unit.ln();
    let mut fit = GrowthFit::default();
    let exact_shape = |s: f64| {
        let end = |upper: bool| finite(gamma_inc_inv(alpha / 2.0, m, upper) / s);
        Limits { lower: end(false), upper: end(true) }
    };
    let expected = |beta: f64| {
        let (total, mean, spread) = lengths.weighed(beta);
        ((n / total).ln(), mean, spread)
    };
    let (beta, phi, covariance) = match input.method.as_str() {
        "least-squares" => {
            let (beta, phi) = least_squares(systems, unit)?;
            (beta, phi, None)
        }
        "conditional" => {
            if m == 0.0 || lengths.from_own <= 0.0 {
                return Err(EngineError::new(FEW_REPAIRS));
            }
            let beta = m / lengths.from_own;
            let (phi, mean, _) = expected(beta);
            let spread = beta * beta / m;
            (beta, phi, Some(Covariance { beta: spread, both: mean * spread, phi: 1.0 / n + mean * mean * spread }))
        }
        _ => {
            let beta = lengths.shape()?;
            let (phi, mean, spread) = expected(beta);
            let variance = 1.0 / (n * (1.0 / (beta * beta) + spread));
            // Σ over the repairs of ln u(t), less the repairs expected, which are n at the maximum.
            let about = n * (beta.ln() + phi - ln_unit) - (beta - 1.0) * lengths.from_longest - n;
            fit.log_likelihood = finite(about);
            (beta, phi, Some(Covariance { beta: variance, both: mean * variance, phi: 1.0 / n + mean * mean * variance }))
        }
    };
    let point = |value: f64, slopes: (f64, f64)| on_log(value, slopes, covariance, z);
    let mut shape = point(beta.ln(), (1.0 / beta, 0.0));
    shape.estimate = finite(beta);
    if input.method != "least-squares" && m > 0.0 && lengths.from_own > 0.0 {
        let limits = exact_shape(lengths.from_own);
        if input.method == "conditional" {
            (shape.lower, shape.upper) = (limits.lower, limits.upper);
        }
        fit.exact_shape = Some(limits);
        fit.unbiased = (m > 1.0).then(|| (m - 1.0) / lengths.from_own);
        if let [system] = systems {
            let count = system.times.len();
            let ends =
                if system.failure { failure_truncated_limits(count, alpha / 2.0) } else { time_truncated_limits(count, alpha / 2.0) };
            fit.current = ends.map(|(lower, upper)| {
                let own = |v: f64| finite(v / lengths.from_own / system.end);
                Limits { lower: own(lower), upper: own(upper) }
            });
        }
    }
    fit.shape = Some(shape);
    fit.scale = Some(point(ln_unit - phi / beta, (phi / (beta * beta), -1.0 / beta)));
    fit.lambda = finite((phi - beta * ln_unit).exp());
    let ages = if input.at.is_empty() { vec![unit] } else { input.at.clone() };
    fit.at = ages
        .into_iter()
        .map(|time| {
            let ln = if time <= unit { -ln_ratio(unit, time) } else { ln_ratio(time, unit) };
            let rate = beta.ln() + phi + beta * ln - time.ln();
            AtAge {
                time,
                expected: point(phi + beta * ln, (ln, 1.0)),
                intensity: point(rate, (1.0 / beta + ln, 1.0)),
                mtbf: point(-rate, (-1.0 / beta - ln, -1.0)),
            }
        })
        .collect();
    fit.ahead = input.ahead.map(|h| {
        // Σ ((Tᵢ + h)/L)^β − (Tᵢ/L)^β, each from the logarithm of (Tᵢ + h)/Tᵢ.
        let (mut total, mut slope) = (Vec::new(), Vec::new());
        for (system, a) in systems.iter().zip(&lengths.a) {
            let (start, rise) = ((-beta * a).exp(), (h / system.end).ln_1p());
            let more = start * (beta * rise).exp_m1();
            total.push(more);
            slope.push((start + more) * (rise - a) + start * a);
        }
        let more = fsum(total);
        point(phi + more.ln(), (fsum(slope) / more, 1.0))
    });
    fit.equal = equal_shapes(systems);
    Ok(fit)
}

/// The line of ln(N(t)/t) on ln t over every repair, N(t) its system's repairs so far: β and φ.
fn least_squares(systems: &[&System], unit: f64) -> Result<(f64, f64), EngineError> {
    // y + ln L and x − ln L, so that the ages' size cancels.
    let points: Vec<(f64, f64)> = systems
        .iter()
        .flat_map(|s| {
            let mut own = s.times.clone();
            own.sort_by(f64::total_cmp);
            let counts: Vec<usize> = own.iter().map(|t| own.partition_point(|u| u <= t)).collect();
            own.into_iter().zip(counts).map(|(t, k)| (-ln_ratio(unit, t), (k as f64).ln() + ln_ratio(unit, t))).collect::<Vec<_>>()
        })
        .collect();
    let n = points.len() as f64;
    let mean = |pick: fn(&(f64, f64)) -> f64| fsum(points.iter().map(pick)) / n;
    let (mx, my) = (mean(|p| p.0), mean(|p| p.1));
    let sxx = fsum(points.iter().map(|p| (p.0 - mx) * (p.0 - mx)));
    let sxy = fsum(points.iter().map(|p| (p.0 - mx) * (p.1 - my)));
    if points.iter().all(|p| p.0 == points[0].0) || sxx <= 0.0 {
        return Err(EngineError::new(FEW_AGES));
    }
    let slope = sxy / sxx;
    // ln N = ln λL^β at t = L: the line's height at x = 0.
    Ok((1.0 + slope, my - slope * mx))
}

/// Bartlett's modified likelihood-ratio test that every system has the same shape, on each one's
/// conditional estimate.
fn equal_shapes(systems: &[&System]) -> Option<ChiSquare> {
    let own: Vec<(f64, f64)> = systems
        .iter()
        .map(|s| {
            let count = s.times.len() as f64 - if s.failure { 1.0 } else { 0.0 };
            (count, fsum(s.times.iter().map(|&t| ln_ratio(s.end, t))))
        })
        .filter(|&(m, s)| m > 0.0 && s > 0.0)
        .collect();
    if own.len() < 2 {
        return None;
    }
    let (m, s) = (own.iter().map(|o| o.0).sum::<f64>(), fsum(own.iter().map(|o| o.1)));
    // 2Σ mᵢ ln(β̂ᵢ/β̂), each ratio against the pooled estimate m/s.
    let lr = 2.0 * fsum(own.iter().map(|&(mi, si)| mi * (mi / m * (s / si)).ln()));
    let k = own.len() as f64;
    let correction = 1.0 + (own.iter().map(|o| 1.0 / o.0).sum::<f64>() - 1.0 / m) / (6.0 * (k - 1.0));
    Some(chi_square(own.len() - 1, lr / correction))
}

fn constant_rate(systems: &[&System], input: &RepairableInput) -> GrowthFit {
    let longest = systems.iter().map(|s| s.end).fold(0.0, f64::max);
    let repairs: usize = systems.iter().map(|s| s.times.len()).sum();
    let n = repairs as f64;
    // In longest watches, so that the sum never overflows.
    let observed = fsum(systems.iter().map(|s| s.end / longest));
    let alpha = 1.0 - input.level;
    let every = systems.iter().all(|s| s.failure);
    let low = if repairs > 0 { gamma_inc_inv(alpha / 2.0, n, false) } else { 0.0 };
    let high = gamma_inc_inv(alpha / 2.0, if every { n } else { n + 1.0 }, true);
    let scaled = |length: f64| {
        let of = |count: f64| finite(count / observed * (length / longest));
        Estimate { estimate: of(n), se: of(n.sqrt()), lower: of(low), upper: of(high) }
    };
    let rate = {
        let of = |count: f64| finite(count / observed / longest);
        Estimate { estimate: of(n), se: of(n.sqrt()), lower: of(low), upper: of(high) }
    };
    let mtbf = {
        let of = |count: f64| if count > 0.0 { finite(observed / count * longest) } else { None };
        Estimate { estimate: of(n), se: of(n * n.sqrt()), lower: of(high), upper: of(low) }
    };
    let equal = (systems.len() > 1 && repairs > 0).then(|| {
        let g = fsum(systems.iter().filter(|s| !s.times.is_empty()).map(|s| {
            let own = s.times.len() as f64;
            own * (own / n * (observed / (s.end / longest))).ln()
        }));
        chi_square(systems.len() - 1, 2.0 * g)
    });
    let ages = if input.at.is_empty() { vec![longest] } else { input.at.clone() };
    GrowthFit {
        rate: Some(rate),
        mtbf: Some(mtbf),
        log_likelihood: finite(if repairs > 0 { n * ((n / observed).ln() - longest.ln()) - n } else { 0.0 }),
        at: ages.into_iter().map(|time| AtAge { time, expected: scaled(time), intensity: rate, mtbf }).collect(),
        ahead: input.ahead.map(|h| {
            let each = scaled(h);
            let all = |v: Option<f64>| v.and_then(|v| finite(v * systems.len() as f64));
            Estimate { estimate: all(each.estimate), se: all(each.se), lower: all(each.lower), upper: all(each.upper) }
        }),
        equal,
        ..GrowthFit::default()
    }
}

/// MIL-HDBK-189's and Laplace's tests on shares of their spans: each share with its complement and
/// logarithm, and the squares of the spans' own shares.
fn trend_tests(shares: &[(f64, f64, f64)], scale: f64) -> TrendTests {
    let df = 2 * shares.len();
    let chi = 2.0 * fsum(shares.iter().map(|s| s.1));
    let (le, ge) = (1.0 - chi2_ge(chi, df as f64), chi2_ge(chi, df as f64));
    // The lower tail on its own, so that a small one keeps its digits.
    let le = if le < 0.5 { statlab_core::incomplete::gamma_inc(df as f64 / 2.0, chi / 2.0, false) } else { le };
    let z = fsum(shares.iter().map(|s| (s.0 - 0.5) * s.2)) / (scale / 12.0).sqrt();
    TrendTests {
        mil: ChiSquare { df, chi: finite(chi), p: finite((2.0 * le.min(ge)).min(1.0)) },
        laplace: NormalTest { z: finite(z), p: finite((2.0 * ndtr(-z.abs())).min(1.0)) },
        ad: None,
    }
}

fn trend(systems: &[&System]) -> Option<Trend> {
    if systems.iter().all(|s| s.times.is_empty()) {
        return None;
    }
    let longest = systems.iter().map(|s| s.end).fold(0.0, f64::max);
    // Pooled: each repair as a share of its system's watch, weighed by the watch's length.
    let mut pooled = Vec::new();
    for s in systems {
        let mut own = s.times.clone();
        own.sort_by(f64::total_cmp);
        if s.failure {
            own.pop();
        }
        pooled.extend(own.into_iter().map(|t| (t / s.end, ln_ratio(s.end, t), s.end / longest)));
    }
    let squares = fsum(pooled.iter().map(|s| s.2 * s.2));
    let pooled_tests = (!pooled.is_empty()).then(|| trend_tests(&pooled, squares));
    // The total time on test at each repair: Σ min(t, Tᵢ) over every system, on ages moved by a power
    // of two when their sums would leave the doubles, which keeps every digit of them.
    let shift = deviation_shift(&[longest]);
    let mut ends: Vec<f64> = systems.iter().map(|s| ldexp(s.end, shift)).collect();
    ends.sort_by(f64::total_cmp);
    let total = fsum(ends.iter().copied());
    let mut before = Vec::with_capacity(ends.len() + 1);
    before.push(Dd::ZERO);
    for &end in &ends {
        before.push(before[before.len() - 1] + Dd::new(end));
    }
    // What is left after t too, Σ max(Tᵢ − t, 0), so that a share near 1 keeps its complement.
    let mut after = vec![Dd::ZERO; ends.len() + 1];
    for i in (0..ends.len()).rev() {
        after[i] = after[i + 1] + Dd::new(ends[i]);
    }
    let mut times: Vec<f64> = systems.iter().flat_map(|s| s.times.iter().map(|&t| ldexp(t, shift))).collect();
    times.sort_by(f64::total_cmp);
    let shares: Vec<(f64, f64)> = times
        .iter()
        .map(|&t| {
            let k = ends.partition_point(|&end| end <= t);
            let running = Dd::new((ends.len() - k) as f64);
            let so_far = (before[k] + running * Dd::new(t)).to_f64() / total;
            let left = (after[k] - running * Dd::new(t)).to_f64() / total;
            (so_far.min(1.0), left.max(0.0))
        })
        .collect();
    let mut counted = shares.clone();
    if systems.iter().any(|s| s.failure && s.end == longest) {
        counted.pop();
    }
    let ttt = (!counted.is_empty()).then(|| {
        let ln_inverse = |&(u, left): &(f64, f64)| if left < 0.5 { -(-left).ln_1p() } else { -u.ln() };
        let logs: Vec<(f64, f64, f64)> = counted.iter().map(|s| (s.0, ln_inverse(s), 1.0)).collect();
        let mut tests = trend_tests(&logs, counted.len() as f64);
        let n = counted.len();
        if counted[n - 1].1 > 0.0 {
            let sum = fsum((0..n).map(|k| {
                let (u, left) = counted[n - 1 - k];
                let ln_left = if left < 0.5 { left.ln() } else { (-u).ln_1p() };
                (2 * k + 1) as f64 * (ln_left - logs[k].1)
            }));
            let a2 = -(n as f64) - sum / n as f64;
            tests.ad = Some(AndersonDarling { a2: finite(a2), p: finite(anderson_darling_tail(a2)) });
        }
        tests
    });
    Some(Trend { pooled: pooled_tests, ttt, total_time: shares.into_iter().map(|s| s.0).collect() })
}

/// Follows the repairs of one or more groups of systems.
pub fn repairable_systems(input: &RepairableInput) -> Result<RepairableOutput, EngineError> {
    let count = check(input)?;
    let z = -normal_inv_cdf((1.0 - input.level) / 2.0);
    let groups: Vec<Vec<&System>> = (0..count).map(|g| input.systems.iter().filter(|s| s.group == g).collect()).collect();
    let courses: Vec<Course> = groups.iter().map(|g| Course::of(g)).collect();
    let shift = cost_shift(&courses);
    let steps: Vec<Steps> = courses.iter().map(|c| mean_cumulative(c, shift, z)).collect();
    let difference = (count == 2).then(|| difference(&courses, &steps, shift, z));
    let groups = groups
        .iter()
        .zip(steps)
        .map(|(systems, steps)| {
            let longest = systems.iter().map(|s| s.end).fold(0.0, f64::max);
            Ok(RepairGroup {
                systems: systems.len(),
                repairs: systems.iter().map(|s| s.times.len()).sum(),
                failure_truncated: systems.iter().filter(|s| s.failure).count(),
                observed: finite(fsum(systems.iter().map(|s| s.end / longest)) * longest),
                longest,
                mcf: steps.table,
                fit: if input.model == "poisson" { constant_rate(systems, input) } else { power_law(systems, input, z)? },
                trend: trend(systems),
            })
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    Ok(RepairableOutput { groups, difference })
}
