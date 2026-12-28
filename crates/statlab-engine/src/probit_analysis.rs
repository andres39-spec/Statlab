//! Stat › Reliability/Survival › Probit analysis (P11): units tried at several stresses, each
//! giving way or holding, and the distribution of the stress a unit withstands.
//!
//! - P(give way at s) = C + (1 − C)F((y − μ)/σ), y = ln s for the Weibull, lognormal and
//!   loglogistic distributions and s itself for the normal, logistic and extreme value ones; each
//!   group has its own μ and all share σ, as the equation F⁻¹ = a + by with b = 1/σ. C, the share
//!   that gives way whatever the stress, is 0, given, or estimated.
//! - Maximum likelihood by `statlab-core`'s `probit`, with standard errors from the expected
//!   information, so with the same model it agrees with binary logistic regression by the normit
//!   and logit links.
//! - Percentiles with fiducial (Fieller's) intervals, chances of holding at given stresses, how
//!   much more one group withstands than another, Pearson's and the deviance goodness-of-fit
//!   tests, and the likelihood-ratio test that the groups share one slope.
//!
//! Held to Bliss's beetles, Finney's rotenone and Collett's budworms, the Learn article's glass
//! panels and mpmath at 50 digits (`scripts/references/probitAnalysis.py`).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::life::Family;
use statlab_core::probit::{Estimate as Core, Natural, ProbitError, ProbitFit, Tried, fit_probit};

use crate::EngineError;
use crate::life_shared::{ChiSquare, Estimate, family, finite, level, percents, two_sided};

/// The most groups.
pub const MOST_GROUPS: usize = 50;

/// The most stresses of a group in the table.
const MOST_ROWS: usize = 200;

/// The largest whole count, 2⁵³.
const MOST_COUNT: f64 = 9_007_199_254_740_992.0;

const GRID: usize = 81;

fn default_level() -> f64 {
    0.95
}

/// Each row's stress, units that gave way and units tried, its group if any, the distribution, the
/// natural response (a value from 0 to below 1; none to estimate it), the level, the percents to
/// give stresses for and the stresses to give chances at.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ProbitInput {
    pub family: String,
    pub stress: Vec<f64>,
    pub events: Vec<f64>,
    pub trials: Vec<f64>,
    #[serde(default)]
    pub groups: Vec<usize>,
    /// How many groups there are (1 with none).
    #[serde(default)]
    pub count: Option<usize>,
    pub natural: Option<f64>,
    #[serde(default = "default_level")]
    pub level: f64,
    #[serde(default)]
    pub percents: Vec<f64>,
    #[serde(default)]
    pub stresses: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ProbitCoefficient {
    /// The group a constant belongs to; none for the slope.
    pub group: Option<usize>,
    pub estimate: Option<f64>,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
}

/// A group's units at one stress against the fit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct AtStress {
    pub group: usize,
    pub stress: f64,
    pub trials: f64,
    pub events: f64,
    pub chance: Option<f64>,
    pub expected: Option<f64>,
    /// Pearson's residual (events − nP)/√(nPQ).
    pub residual: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupFit {
    /// "shape" and "scale", "location" and "scale": μ and σ as the family names them.
    pub location: Estimate,
    pub percentiles: Vec<Estimate>,
    /// The chance of holding at each stress asked for.
    pub survival: Vec<Estimate>,
    /// The curve: stresses with the chance of giving way and its interval.
    pub curve: Curve,
    /// The slope this group would have on its own, when the groups are compared.
    pub own_slope: Option<Estimate>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Curve {
    pub x: Vec<f64>,
    pub chance: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

/// How much more a group withstands than another: the ratio of their stresses for the families of
/// the logarithm, else the difference.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Strength {
    pub a: usize,
    pub b: usize,
    #[serde(flatten)]
    pub value: Estimate,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbitOutput {
    pub trials: f64,
    pub events: f64,
    pub coefficients: Vec<ProbitCoefficient>,
    /// The natural response: its value, with an interval when it was estimated above 0.
    pub natural: Estimate,
    pub natural_at_zero: bool,
    pub log_likelihood: Option<f64>,
    /// The Weibull's shape or the other families' scale.
    pub spread: Estimate,
    pub sigma: Option<f64>,
    pub groups: Vec<GroupFit>,
    pub strengths: Vec<Strength>,
    /// The groups against one line for all.
    pub group_test: Option<ChiSquare>,
    /// One slope for the groups against each its own.
    pub slopes: Option<ChiSquare>,
    pub pearson: ChiSquare,
    pub deviance: ChiSquare,
    /// How many stresses (of a group) an expected count below 5 falls at.
    pub thin: usize,
    pub cells: usize,
    /// z²V(b)/b²: at 1 or more Fieller's intervals have no end.
    pub g: Option<f64>,
    pub rows: Vec<AtStress>,
}

fn refused(error: ProbitError) -> EngineError {
    EngineError::new(match error {
        ProbitError::OneOutcome => {
            "Every unit gave way, or none did, so nothing says how the chance changes; try stresses where some give way and others hold."
        }
        ProbitError::GroupOneOutcome => {
            "In one of the groups every unit gave way, or none did, so its line cannot be placed; leave the group out or try it at other stresses."
        }
        ProbitError::OneStress => "The units were all tried at the same stress; try at least two stresses, five or more if you can.",
        ProbitError::Separated => {
            "Every unit held below some stress and gave way above it, so the spread cannot be estimated; try stresses in between, where some units give way and others hold."
        }
        ProbitError::NoTrend => {
            "The units do not give way more often as the stress rises, so no distribution of strength fits; check which outcome counts as giving way."
        }
        ProbitError::Step => {
            "A sudden step, from the share that gives way whatever the stress to every unit, fits these units better than any distribution of strength; try more units at the stresses where the outcome changes, or give that share yourself if you know it."
        }
        ProbitError::ResponseAtNothing => {
            "Some units gave way at no stress at all, so the natural response cannot be 0; give it or have it estimated."
        }
        ProbitError::NotConverged => {
            "The fit did not settle on an answer; look for a stress or a count typed wrong, one far from what its neighbors give."
        }
    })
}

fn whole(v: f64) -> bool {
    v.is_finite() && v.fract() == 0.0 && (0.0..=MOST_COUNT).contains(&v)
}

/// The estimate on the reader's own scale: e^y for the families of the logarithm.
fn own(family: Family, e: Core) -> Estimate {
    if !family.is_log() {
        return Estimate { estimate: finite(e.value), se: finite(e.se), lower: finite(e.lower), upper: finite(e.upper) };
    }
    let v = e.value.exp();
    // An interval without an end on the logarithm has none here either, not one at 0.
    let end = |y: f64| if y.is_finite() { finite(y.exp()) } else { None };
    Estimate { estimate: finite(v), se: finite(v * e.se), lower: end(e.lower), upper: end(e.upper) }
}

fn plain(e: Core) -> Estimate {
    Estimate { estimate: finite(e.value), se: finite(e.se), lower: finite(e.lower), upper: finite(e.upper) }
}

pub fn probit_analysis(input: &ProbitInput) -> Result<ProbitOutput, EngineError> {
    let family = family(&input.family)?;
    if family.is_exponential() {
        return Err(EngineError::new(
            "Probit analysis takes the Weibull, lognormal, loglogistic, normal, logistic or smallest or largest extreme value distribution.",
        ));
    }
    let base = family.base();
    let z = level(input.level)?;
    let percents = percents(&input.percents)?;
    if input.stresses.len() > 100 {
        return Err(EngineError::new("Ask for at most 100 percents and 100 stresses."));
    }
    let n = input.stress.len();
    if input.events.len() != n || input.trials.len() != n || !input.groups.is_empty() && input.groups.len() != n {
        return Err(EngineError::new("Each row needs a stress, the units that gave way and the units tried."));
    }
    let count = input.count.unwrap_or(1);
    if count == 0 || count > MOST_GROUPS || input.groups.iter().any(|&g| g >= count) || input.groups.is_empty() && count > 1 {
        return Err(EngineError::new(format!("Compare at most {MOST_GROUPS} groups.")));
    }
    if input.natural.is_some_and(|c| !(0.0..1.0).contains(&c)) {
        return Err(EngineError::new("The natural response must be from 0% to below 100%."));
    }
    if input.stress.iter().chain(&input.stresses).any(|s| !s.is_finite() || family.is_log() && *s < 0.0) {
        return Err(EngineError::new("Each stress must be a number, not below 0 for a distribution of stresses above 0."));
    }
    for i in 0..n {
        if !whole(input.events[i]) || !whole(input.trials[i]) || input.events[i] > input.trials[i] {
            return Err(EngineError::new(
                "The units that gave way and the units tried must be whole numbers, no more giving way than were tried.",
            ));
        }
    }
    let x_of = |s: f64| if family.is_log() { s.ln() } else { s };

    // The units of a group at one stress, together, from the lowest stress up.
    let mut index: HashMap<(usize, u64), usize> = HashMap::new();
    let mut cells: Vec<(f64, Tried)> = Vec::new();
    for i in 0..n {
        if input.trials[i] == 0.0 {
            continue;
        }
        let (g, s) = (input.groups.get(i).copied().unwrap_or(0), input.stress[i] + 0.0);
        let next = cells.len();
        let c = *index.entry((g, s.to_bits())).or_insert(next);
        if c == next {
            cells.push((s, Tried { x: x_of(s), group: g, events: 0.0, trials: 0.0 }));
        }
        cells[c].1.events += input.events[i];
        cells[c].1.trials += input.trials[i];
    }
    cells.sort_by(|a, b| a.1.group.cmp(&b.1.group).then(a.0.total_cmp(&b.0)));
    let tried: Vec<Tried> = cells.iter().map(|c| c.1).collect();
    // A share of one in 10¹² cannot be told from none, and its logarithm would swamp the rest.
    let natural = input.natural.map_or(Natural::Estimated, |c| Natural::Given(if c < 1e-12 { 0.0 } else { c }));
    let fit = fit_probit(base, &tried, count, false, natural).map_err(refused)?;

    let (raw, v) = fit.raw();
    let coefficients: Vec<ProbitCoefficient> = raw
        .iter()
        .enumerate()
        .map(|(j, &b)| {
            let se = v[j][j].max(0.0).sqrt();
            ProbitCoefficient {
                group: (j < count).then_some(j),
                estimate: finite(b),
                se: finite(se),
                z: finite(b / se),
                p: finite(two_sided(b / se)),
            }
        })
        .collect();

    // The tests between groups.
    let (mut slopes, mut group_test, mut own_slopes) = (None, None, vec![None; count]);
    if count > 1 {
        let lr = |more: &ProbitFit, less: &ProbitFit, df: usize| ChiSquare::new(2.0 * (more.log_likelihood - less.log_likelihood), df);
        if let Ok(apart) = fit_probit(base, &tried, count, true, natural) {
            slopes = Some(lr(&apart, &fit, count - 1));
            for (g, slot) in own_slopes.iter_mut().enumerate() {
                let b = apart.b[g] / apart.spread;
                let se = apart.covariance[count + g][count + g].max(0.0).sqrt() / apart.spread;
                *slot = Some(Estimate { estimate: finite(b), se: finite(se), lower: finite(b - z * se), upper: finite(b + z * se) });
            }
        }
        let together: Vec<Tried> = tried.iter().map(|t| Tried { group: 0, ..*t }).collect();
        group_test = fit_probit(base, &together, 1, false, natural).ok().map(|one| lr(&fit, &one, count - 1));
    }

    // Goodness of fit, by group and stress.
    let goodness = fit.goodness(&tried);
    let free = count + 1 + usize::from(fit.natural_free);
    let df = goodness.cells.saturating_sub(free);
    let rows: Vec<AtStress> = cells
        .iter()
        .map(|&(stress, t)| {
            let (p, q) = fit.fitted(t.x, t.group);
            let (er, em) = (t.trials * p, t.trials * q);
            let d = if p < q { t.events - er } else { em - (t.trials - t.events) };
            AtStress {
                group: t.group,
                stress,
                trials: t.trials,
                events: t.events,
                chance: finite(p),
                expected: finite(er),
                residual: finite(d / (er * q).sqrt()),
            }
        })
        .collect();
    let thin = rows.iter().filter(|r| r.expected.is_some_and(|e| e < 5.0 || r.trials - e < 5.0)).count();

    // Each group's line, drawn over the stresses tried and out to where 1% and 99% give way.
    let real: Vec<f64> = tried.iter().map(|t| t.x).filter(|x| x.is_finite()).collect();
    let mut ends = (real.iter().copied().fold(f64::INFINITY, f64::min), real.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    for g in 0..count {
        ends.0 = ends.0.min(fit.percentile(0.01, 0.99, g, z).value);
        ends.1 = ends.1.max(fit.percentile(0.99, 0.01, g, z).value);
    }
    let groups: Vec<GroupFit> = (0..count)
        .map(|g| {
            let mut curve = Curve { x: Vec::new(), chance: Vec::new(), lower: Vec::new(), upper: Vec::new() };
            for i in 0..GRID {
                let x = ends.0 + (ends.1 - ends.0) * i as f64 / (GRID - 1) as f64;
                let (p, _) = fit.chance(x, g, z);
                curve.x.push(if family.is_log() { x.exp() } else { x });
                curve.chance.push(finite(p.value));
                curve.lower.push(finite(p.lower));
                curve.upper.push(finite(p.upper));
            }
            let place = fit.location(g, z);
            GroupFit {
                location: if family.is_weibull() { own(family, place) } else { plain(place) },
                percentiles: percents.iter().map(|&(p, q)| own(family, fit.percentile(p, q, g, z))).collect(),
                survival: input.stresses.iter().map(|&s| plain(fit.chance(x_of(s), g, z).1)).collect(),
                curve,
                own_slope: own_slopes[g],
            }
        })
        .collect();
    let mut strengths = Vec::new();
    for a in 1..count {
        for b in 0..a {
            strengths.push(Strength { a, b, value: own(family, fit.shift(a, b, z)) });
        }
    }
    let scale = fit.scale(z);
    let spread = if family.is_weibull() {
        // The shape is the slope.
        let (b, relative) = (1.0 / scale.value, scale.se / scale.value);
        Estimate { estimate: finite(b), se: finite(b * relative), lower: finite(1.0 / scale.upper), upper: finite(1.0 / scale.lower) }
    } else {
        plain(scale)
    };
    Ok(ProbitOutput {
        trials: tried.iter().map(|t| t.trials).sum(),
        events: tried.iter().map(|t| t.events).sum(),
        coefficients,
        natural: plain(fit.natural_estimate(z)),
        natural_at_zero: fit.natural_at_zero,
        log_likelihood: finite(statlab_core::fsum(tried.iter().map(|t| {
            let (p, q) = fit.fitted(t.x, t.group);
            statlab_core::scipy::binomial_log_pmf(t.events, t.trials, p, q)
        }))),
        spread,
        sigma: finite(scale.value),
        groups,
        strengths,
        group_test,
        slopes,
        pearson: ChiSquare::new(goodness.pearson, df),
        deviance: ChiSquare::new(goodness.deviance, df),
        thin,
        cells: rows.len(),
        g: finite(fit.g(z)),
        rows: if rows.len() > MOST_ROWS { Vec::new() } else { rows },
    })
}
