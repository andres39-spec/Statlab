//! The G and T charts for rare events (P8c): the opportunities, or the time, between consecutive
//! events, against the probability limits of the geometric, exponential or Weibull distribution.
//!
//! - G chart: p̂ = 1/(ḡ + 1) from the baseline's gaps (the first m points, every point by default),
//!   or given; with a = Φ(−K) the tail on each side, the limits q(a) (at least 0) and q(1 − a) and
//!   the center line the median q(0.5), q(P) = ln(1 − P)/ln(1 − p) − 1, the continuous form of the
//!   geometric quantile that Benneyan (2001) and the Learn article give.
//! - T chart: exponential with θ̂ the baseline's mean time, q(P) = −θ ln(1 − P), or Weibull with the
//!   maximum likelihood shape β and scale η, q(P) = η(−ln(1 − P))^(1/β); either may be given.
//!
//! The tests are test 1, a point past either limit, and test 2, K points in a row on one side of the
//! center line; the others assume a symmetric distribution and do not apply.
//! Reference values: scripts/references/rareEvents.py, into src/analyses/references/rare-events.json.

use serde::{Deserialize, Serialize};
use statlab_core::scipy::ndtr;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::probability_plot::weibull_fit;

/// The most points a chart takes.
pub const MOST_POINTS: usize = 100_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RareEventInput {
    /// "g" or "t".
    pub chart: String,
    /// The gaps or times between events, in order; None where one is missing.
    pub values: Vec<Option<f64>>,
    /// How many of the first points set the parameters; None for every point.
    #[serde(default)]
    pub baseline: Option<usize>,
    /// The T chart's distribution: "weibull" (the default) or "exponential".
    #[serde(default)]
    pub distribution: Option<String>,
    /// The G chart's given chance of an event at each opportunity.
    #[serde(default)]
    pub p: Option<f64>,
    /// The T chart's given scale: the exponential's mean θ, or the Weibull's η.
    #[serde(default)]
    pub scale: Option<f64>,
    /// The T chart's given Weibull shape β.
    #[serde(default)]
    pub shape: Option<f64>,
    /// The limits' width in standard deviations of a normal chart; each tail is Φ(−K).
    #[serde(default)]
    pub k: Option<f64>,
    /// The chosen tests, each with its K (test 2's run length).
    #[serde(default)]
    pub tests: Vec<(u32, u32)>,
}

#[derive(Serialize)]
pub struct TestHits {
    pub test: u32,
    pub points: Vec<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RareEventOutput {
    pub chart: String,
    pub distribution: String,
    pub points: usize,
    pub observed: usize,
    pub missing: usize,
    /// The values the parameters come from.
    pub baseline: usize,
    /// Each tail's probability, Φ(−K).
    pub tail: f64,
    /// The baseline's mean gap or time.
    pub mean: f64,
    pub p: Option<f64>,
    pub scale: Option<f64>,
    pub shape: Option<f64>,
    pub given: bool,
    pub lower: f64,
    pub center: f64,
    pub upper: f64,
    pub values: Vec<Option<f64>>,
    pub tests: Vec<TestHits>,
}

/// The points failing each chosen test: test 1 past either limit, test 2 K in a row on one side of
/// the center line (a point on the line is on neither side); missing points are passed over.
fn tests_of(values: &[Option<f64>], lower: f64, upper: f64, center: f64, chosen: &[(u32, u32)]) -> Vec<TestHits> {
    let points: Vec<usize> = (0..values.len()).filter(|&i| values[i].is_some()).collect();
    let at = |i: usize| values[i].unwrap_or(f64::NAN);
    chosen
        .iter()
        .map(|&(test, k)| {
            let mut hits = Vec::new();
            for (n, &i) in points.iter().enumerate() {
                let hit = if test == 1 {
                    at(i) > upper || at(i) < lower
                } else {
                    let k = k as usize;
                    n + 1 >= k && {
                        let last = &points[n + 1 - k..=n];
                        last.iter().all(|&j| at(j) > center) || last.iter().all(|&j| at(j) < center)
                    }
                };
                if hit {
                    hits.push(i);
                }
            }
            TestHits { test, points: hits }
        })
        .collect()
}

pub fn rare_event_chart(input: &RareEventInput) -> Result<RareEventOutput, EngineError> {
    let g = match input.chart.as_str() {
        "g" => true,
        "t" => false,
        _ => return Err(EngineError::new("The chart is a G or a T chart.")),
    };
    let values = &input.values;
    if values.len() > MOST_POINTS {
        return Err(EngineError::new(format!("A chart takes at most {MOST_POINTS} points.")));
    }
    for &(test, k) in &input.tests {
        if !(test == 1 || test == 2) || (test == 2 && !(2..=100).contains(&k)) {
            return Err(EngineError::new("A G or T chart takes test 1 and test 2, its run of 2 to 100 points."));
        }
    }
    let k = input.k.unwrap_or(3.0);
    if !(k > 0.0 && k <= 10.0) {
        return Err(EngineError::new("The limits' width K is above 0 and at most 10."));
    }
    let tail = ndtr(-k);
    let present: Vec<usize> = (0..values.len()).filter(|&i| values[i].is_some()).collect();
    for &i in &present {
        let v = values[i].unwrap_or(f64::NAN);
        if !v.is_finite() {
            return Err(EngineError::new("A value is too large to chart."));
        }
        if v < 0.0 {
            return Err(EngineError::new(if g {
                "The opportunities between events are counts of 0 or more."
            } else {
                "The times between events are 0 or more."
            }));
        }
    }
    let m = match input.baseline {
        Some(m) if m < 2 || m > values.len() => {
            return Err(EngineError::new("The baseline is at least 2 points and at most every point."));
        }
        Some(m) => m,
        None => values.len(),
    };
    let base: Vec<f64> = present.iter().filter(|&&i| i < m).map(|&i| values[i].unwrap_or(0.0)).collect();
    if base.len() < 2 {
        return Err(EngineError::new("The parameters need at least two values in the baseline."));
    }
    let mean = fsum(base.iter().copied()) / base.len() as f64;
    let (distribution, p, scale, shape, given, quantile): (&str, _, _, _, bool, Box<dyn Fn(f64) -> f64>) = if g {
        let (p, given) = match input.p {
            Some(p) if p > 0.0 && p < 1.0 => (p, true),
            Some(_) => return Err(EngineError::new("The chance of an event is above 0 and below 1.")),
            None if mean > 0.0 => (1.0 / (mean + 1.0), false),
            None => return Err(EngineError::new("Every gap in the baseline is 0: there is no rate to chart.")),
        };
        // ln(1 − p) without cancelling: −ln(1 + 1/ḡ) when p comes from ḡ.
        let ln_q = if given { (-p).ln_1p() } else { -(1.0 / mean).ln_1p() };
        ("geometric", Some(p), None, None, given, Box::new(move |l: f64| l / ln_q - 1.0))
    } else {
        match input.distribution.as_deref().unwrap_or("weibull") {
            "exponential" => {
                let (theta, given) = match input.scale {
                    Some(s) if s > 0.0 && s.is_finite() => (s, true),
                    Some(_) => return Err(EngineError::new("The mean time between events is above 0.")),
                    None if mean > 0.0 => (mean, false),
                    None => return Err(EngineError::new("Every time in the baseline is 0: there is no rate to chart.")),
                };
                ("exponential", None, Some(theta), None, given, Box::new(move |l: f64| -theta * l))
            }
            "weibull" => {
                let (beta, eta, given) = match (input.shape, input.scale) {
                    (Some(b), Some(e)) if b > 0.0 && e > 0.0 && b.is_finite() && e.is_finite() => (b, e, true),
                    (Some(_), Some(_)) => return Err(EngineError::new("The Weibull shape and scale are above 0.")),
                    (Some(_), None) | (None, Some(_)) => {
                        return Err(EngineError::new("A given Weibull distribution needs both its shape and its scale."));
                    }
                    (None, None) => {
                        if base.iter().any(|&v| v <= 0.0) {
                            return Err(EngineError::new(
                                "A Weibull fit takes times above 0; a time of 0 needs the exponential distribution or a given shape and scale.",
                            ));
                        }
                        let mut sorted = base.clone();
                        sorted.sort_by(f64::total_cmp);
                        if sorted[0] == sorted[sorted.len() - 1] {
                            return Err(EngineError::new(
                                "The times do not vary, so no Weibull shape fits them; give the shape and scale.",
                            ));
                        }
                        let (b, e) = weibull_fit(&sorted)?;
                        (b, e, false)
                    }
                };
                ("weibull", None, Some(eta), Some(beta), given, Box::new(move |l: f64| eta * (-l).powf(1.0 / beta)))
            }
            _ => return Err(EngineError::new("The T chart's distribution is Weibull or exponential.")),
        }
    };
    // Each quantile from ln(1 − P), so the upper limit's ln(a) keeps its digits.
    let lower = quantile((-tail).ln_1p()).max(0.0);
    let center = quantile(0.5f64.ln());
    let upper = quantile(tail.ln());
    if !(lower.is_finite() && center.is_finite() && upper.is_finite()) {
        return Err(EngineError::new("The limits are too large to chart."));
    }
    let tests = tests_of(values, lower, upper, center, &input.tests);
    Ok(RareEventOutput {
        chart: input.chart.clone(),
        distribution: distribution.to_owned(),
        points: values.len(),
        observed: present.len(),
        missing: values.len() - present.len(),
        baseline: base.len(),
        tail,
        mean,
        p,
        scale,
        shape,
        given,
        lower,
        center,
        upper,
        values: values.clone(),
        tests,
    })
}
