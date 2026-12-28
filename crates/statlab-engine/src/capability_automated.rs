//! Stat › Quality Tools › Capability analysis › Automated (P11): a capability analysis that finds
//! the method its data call for, and says why.
//!
//! The rule. The methods are tried in a fixed order and the first whose Anderson-Darling p-value is
//! above α (0.05 unless given) is used:
//!
//! 1. the normal distribution; when its p-value is not above α, the normal recorded in the data's own
//!    steps (`recorded_in_steps`), since ties alone can fail every continuous distribution;
//! 2. the other distributions: Weibull, lognormal, smallest and largest extreme value, gamma,
//!    logistic, loglogistic, exponential, 3-parameter Weibull and 2-parameter exponential;
//! 3. the Box-Cox transformation (λ rounded to 0.5);
//! 4. Johnson's transformation;
//! 5. when none passes, the data's own percentiles (the nonparametric method).
//!
//! The first that fits rather than the one that fits best, since the best fit of a dozen follows
//! the sample's accidents: normal data often agree a little better with a gamma or a 3-parameter
//! curve. The distributions come before the transformations because their results stay in the
//! data's units, and Box-Cox, with one constant, before Johnson's curves, with four. The order is
//! that of common quality software's automated analysis, so both choose alike on the same data. The
//! 3-parameter lognormal, gamma and loglogistic have no published p-value, so the rule cannot pass
//! them; Individual distribution identification fits them.
//!
//! Each method's row gives its fit and the capability it would give; the chosen one's full result
//! is that of its own command: `capability.rs` for the normal, `capability_more.rs` for the six
//! distributions its Nonnormal analysis takes, Box-Cox and the nonparametric method, and the same
//! formulas on `distribution_id.rs`'s fit for the rest.
//!
//! Stability. The chart for the data's subgroups (Xbar-R up to 8 values, Xbar-S beyond) or for
//! single values (I-MR) with tests 1 (a point beyond the limits) and 2 (9 in a row on one side). An
//! I chart assumes normal values, so when another method is chosen it is drawn on the normal scores
//! Φ⁻¹(F(x)) of the chosen distribution or transformation, and a skewed but steady process does not
//! look unsteady; with the nonparametric method it is drawn on the values as they are.

use serde::Deserialize;
use serde_json::{Map, Value, json};
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::scipy::{log_ndtr, ndtr};

use crate::EngineError;
use crate::capability::{CapabilityInput, Known, SummaryInput, Tails, capability_analysis};
use crate::capability_more::{
    CapabilityMoreInput, bars, capability_more, check_limits, density_curve, mean, percentile_indices, sd, sides,
};
use crate::control_charts::summary_chart;
use crate::distribution_id::{Candidate, Fitter, MOST_VALUES, Shape, summary, z_of};
use crate::johnson::{shares, sorted_values};
use crate::quality_tools::increment_of;

/// The methods in the order they are tried.
pub const ORDER: [&str; 13] = [
    "normal",
    "weibull",
    "lognormal",
    "smallest-extreme",
    "largest-extreme",
    "gamma",
    "logistic",
    "loglogistic",
    "exponential",
    "weibull3",
    "exponential2",
    "box-cox",
    "johnson",
];
/// Those the Nonnormal capability analysis takes.
const NONNORMAL: [&str; 6] = ["weibull", "lognormal", "smallest-extreme", "largest-extreme", "gamma", "exponential"];

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomatedInput {
    /// The subgroups in time order (one value each for individual values); null for missing.
    pub subgroups: Vec<Vec<Option<f64>>>,
    #[serde(default)]
    pub lsl: Option<f64>,
    #[serde(default)]
    pub usl: Option<f64>,
    #[serde(default = "five_percent")]
    pub alpha: f64,
    /// The confidence of the normal method's intervals and of the nonparametric bound.
    #[serde(default = "ninety_five")]
    pub confidence: f64,
}

fn five_percent() -> f64 {
    0.05
}

fn ninety_five() -> f64 {
    0.95
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn smaller(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// Everything a method's capability needs of the data.
struct Study<'a> {
    x: &'a [f64],
    lsl: Option<f64>,
    usl: Option<f64>,
}

impl Study<'_> {
    fn observed(&self) -> (usize, usize) {
        (
            self.lsl.map_or(0, |l| self.x.iter().filter(|v| **v < l).count()),
            self.usl.map_or(0, |u| self.x.iter().filter(|v| **v > u).count()),
        )
    }

    fn more(&self, analysis: &str, distribution: Option<&str>, confidence: f64) -> Result<Value, EngineError> {
        let mut result = capability_more(&CapabilityMoreInput {
            analysis: analysis.to_owned(),
            values: self.x.iter().map(|v| Some(*v)).collect(),
            lsl: self.lsl,
            usl: self.usl,
            distribution: distribution.map(str::to_owned),
            confidence: Some(confidence),
            lambda_choice: Some("rounded".to_owned()),
            ..CapabilityMoreInput::default()
        })?;
        // The whole analysis gives its limits once.
        if let Some(fields) = result.as_object_mut() {
            for key in ["analysis", "lsl", "usl"] {
                fields.remove(key);
            }
        }
        Ok(result)
    }

    /// The Nonnormal analysis's result from a fitted distribution, by its own formulas.
    fn of_shape(&self, id: &str, candidate: &Candidate) -> Value {
        let shape = &candidate.shape;
        let tail = ndtr(-3.0);
        let at = |p: f64, q: f64| shape.percentile(p, q, 0.0)[0].unwrap_or(f64::NAN);
        let q = [at(tail, 1.0 - tail), at(0.5, 0.5), at(1.0 - tail, tail)];
        let below = self.lsl.map(|l| shape.ln_cdf(l).exp());
        let above = self.usl.map(|u| shape.ln_sf(u).exp());
        let z = |p: Option<f64>| p.map(|p| -normal_inv_cdf(p) / 3.0);
        let (zl, zu) = (z(below), z(above));
        let (observed_below, observed_above) = self.observed();
        let bins = bars(self.x, self.lsl, self.usl);
        let curve = density_curve(&bins, |v| shape.density(v), self.x.len());
        let mut out = json!({
            "n": self.x.len(), "mean": mean(self.x), "sd": sd(self.x), "distribution": id,
            "parameters": candidate.parameters.iter().map(|(name, v)| ((*name).to_owned(), json!(v))).collect::<Map<String, Value>>(),
            "percentiles": q, "below": below, "above": above, "zl": zl, "zu": zu, "zk": smaller(zl, zu),
            "zbench": -normal_inv_cdf(below.unwrap_or(0.0) + above.unwrap_or(0.0)),
            "observedBelow": observed_below, "observedAbove": observed_above,
            "ad": candidate.ad, "adP": candidate.p.map(crate::johnson::p_value), "bins": bins, "curve": curve,
        });
        if let (Some(target), Value::Object(indices)) =
            (out.as_object_mut(), percentile_indices(q[0], [0.0, q[1] - q[0], q[2] - q[0]], self.lsl, self.usl))
        {
            target.extend(indices);
        }
        out
    }

    /// The capability of Johnson's transformed values, by the normal's formulas when both limits lie
    /// within the curve's range, and otherwise by the percentiles that ȳ − 3s, ȳ and ȳ + 3s
    /// come from.
    fn of_johnson(&self, candidate: &Candidate) -> Option<Value> {
        let Shape::Johnson { johnson, mean: m, sd: s, .. } = &candidate.shape else { return None };
        let within = |limit: Option<f64>| limit.map(|l| johnson.transform(l));
        let (tl, tu) = (within(self.lsl), within(self.usl));
        let below = self.lsl.map(|l| candidate.shape.ln_cdf(l).exp());
        let above = self.usl.map(|u| candidate.shape.ln_sf(u).exp());
        let covered = !matches!(tl, Some(Err(_))) && !matches!(tu, Some(Err(_)));
        let (tl, tu) = (tl.and_then(Result::ok), tu.and_then(Result::ok));
        let (pp, ppl, ppu, ppk) = if covered {
            let sides = sides((tl.map(|t| m - t), tu.map(|t| t - m)), *s);
            (sides["spread"].clone(), sides["lower"].clone(), sides["upper"].clone(), sides["k"].clone())
        } else {
            // Differences from the sample's smallest value, so a billion off keeps its digits.
            let from = self.x[0];
            let q = [-3.0, 0.0, 3.0].map(|u| johnson.inverse_offset(m + u * s));
            let limits = (self.lsl.map(|l| l - from), self.usl.map(|u| u - from));
            let sides = percentile_indices(q[0], [0.0, q[1] - q[0], q[2] - q[0]], limits.0, limits.1);
            (sides["pp"].clone(), sides["ppl"].clone(), sides["ppu"].clone(), sides["ppk"].clone())
        };
        let (observed_below, observed_above) = self.observed();
        let bins = bars(self.x, self.lsl, self.usl);
        let curve = density_curve(&bins, |v| candidate.shape.density(v), self.x.len());
        let (low, high) = johnson.range();
        Some(json!({
            "n": self.x.len(), "curveId": johnson.curve.id(), "gamma": johnson.gamma_in_units(), "eta": johnson.eta,
            "epsilon": johnson.location(), "lambda": johnson.scale(), "low": low, "high": high,
            "mean": m, "sd": s, "ad": candidate.ad, "adP": candidate.p.map(crate::johnson::p_value),
            "tl": tl, "tu": tu, "covered": covered, "pp": pp, "ppl": ppl, "ppu": ppu, "ppk": ppk,
            "below": below, "above": above, "observedBelow": observed_below, "observedAbove": observed_above,
            "bins": bins, "curve": curve,
        }))
    }

    /// The chosen or considered method's own result.
    fn result(&self, id: &str, candidate: &Candidate, confidence: f64) -> Option<Value> {
        match id {
            "johnson" => self.of_johnson(candidate),
            "box-cox" => {
                let mut out = self.more("box-cox", None, confidence).ok()?;
                let bins = bars(self.x, self.lsl, self.usl);
                let curve = density_curve(&bins, |v| candidate.shape.density(v), self.x.len());
                let (below, above) = self.observed();
                let target = out.as_object_mut()?;
                target.insert("curve".to_owned(), curve);
                target.insert("observedBelow".to_owned(), json!(below));
                target.insert("observedAbove".to_owned(), json!(above));
                Some(out)
            }
            _ if NONNORMAL.contains(&id) => self.more("nonnormal", Some(id), confidence).ok(),
            _ => Some(self.of_shape(id, candidate)),
        }
    }
}

/// The normal score of x under a method, by the smaller of its two tails.
fn normal_score(shape: &Shape, x: f64) -> f64 {
    if let Ok(z) = shape.score(x) {
        return z;
    }
    let (f, s) = (shape.ln_cdf(x), shape.ln_sf(x));
    let z = if f <= s { normal_inv_cdf(f.exp()) } else { -normal_inv_cdf(s.exp()) };
    z.clamp(-38.0, 38.0)
}

/// The chart of the data in time order: its points with their limits, and the places the tests name.
fn stability(input: &AutomatedInput, chosen: Option<(&str, &Shape)>) -> Result<Value, EngineError> {
    let present = |g: &&Vec<Option<f64>>| g.iter().any(Option::is_some);
    let points = input.subgroups.iter().filter(present).count();
    let largest = input.subgroups.iter().map(|g| g.iter().flatten().count()).max().unwrap_or(0);
    if points < 2 {
        return Ok(Value::Null);
    }
    let single = largest <= 1;
    let scores = chosen.filter(|(id, _)| single && *id != "normal").map(|(_, shape)| shape);
    let chart = if single {
        "i-mr"
    } else if largest <= 8 {
        "xbar-r"
    } else {
        "xbar-s"
    };
    // Subgroups with no value stay as gaps, as in the capability summary.
    let values: Vec<Option<f64>> =
        input.subgroups.iter().map(|g| g.iter().flatten().next().map(|v| scores.map_or(*v, |shape| normal_score(shape, *v)))).collect();
    let (panels, _, _) = summary_chart(chart, &input.subgroups, &values, &[(1, 3), (2, 9)], None, None)?;
    let read = |name: &str| panels.0.iter().find(|(key, _)| key == name).map(|(_, panel)| panel);
    let Some(main) = panels.0.first().map(|(_, panel)| panel) else { return Ok(Value::Null) };
    let spread = read("mr").or_else(|| read("r")).or_else(|| read("s"));
    let failed = |panel: &crate::control_charts::PanelOutput, test: &str| {
        panel.tests.0.iter().find(|(key, _)| key == test).map(|(_, at)| at.clone()).unwrap_or_default()
    };
    let numbers = |values: &[f64]| values.iter().map(|v| finite(*v)).collect::<Vec<_>>();
    Ok(json!({
        "chart": chart, "scores": scores.is_some(), "points": points,
        "beyond": failed(main, "1"), "runs": failed(main, "2"), "spreadBeyond": spread.map(|panel| failed(panel, "1")).unwrap_or_default(),
        "values": numbers(&main.values), "center": numbers(&main.center), "upper": numbers(&main.ucl), "lower": numbers(&main.lcl),
    }))
}

/// The samples drawn to judge a normal recorded in steps.
const ROUNDED_SAMPLES: usize = 999;
/// The most steps between the ends of what is drawn; finer data are as good as continuous.
const MOST_STEPS: f64 = 4000.0;

/// The mean and standard deviation of counts on whole numbers from `first` on, and their A² against
/// the normal with that mean and spread; a sample all on one number is infinitely far from it.
fn on_steps(counts: &[u64], first: i64) -> (f64, f64, f64) {
    let (mut n, mut sum, mut squares) = (0i64, 0i64, 0i64);
    for (k, &count) in (first..).zip(counts) {
        let count = count as i64;
        n += count;
        sum += count * k;
        squares += count * k * k;
    }
    let (size, center) = (n as f64, sum as f64 / n as f64);
    let spread = ((n * squares - sum * sum) as f64 / (n * (n - 1)) as f64).sqrt();
    if spread == 0.0 {
        return (center, spread, f64::INFINITY);
    }
    let (mut below, mut total) = (0i64, 0.0);
    for (k, &count) in (first..).zip(counts) {
        if count > 0 {
            let (z, count) = ((k as f64 - center) / spread, count as i64);
            let above = n - below;
            total += (count * (2 * below + count)) as f64 * log_ndtr(z) + (count * (2 * above - count)) as f64 * log_ndtr(-z);
            below += count;
        }
    }
    (center, spread, -size - total / size)
}

/// Whether a normal recorded in the data's own steps explains them. Ties push A² up until every
/// continuous distribution fails, so its p-value comes from samples of that normal, rounded the same
/// way, each held against its own mean and spread: the share of them (and of the data) as far from
/// the normal as the data are. The normal's σ² is s² less the step²/12 that rounding adds.
fn recorded_in_steps(x: &[f64]) -> Option<(f64, f64)> {
    let step = increment_of(x).filter(|step| step.is_finite() && *step > 0.0)?;
    let places: Vec<f64> = x.iter().map(|v| (v - x[0]) / step).collect();
    let last = places.last()?.round();
    if last > MOST_STEPS || places.iter().any(|place| (place - place.round()).abs() > 0.01) {
        return None;
    }
    let mut counts = vec![0u64; last as usize + 1];
    for place in &places {
        counts[place.round() as usize] += 1;
    }
    let (center, spread, far) = on_steps(&counts, 0);
    // Under half a step the values say nothing of the shape.
    if spread < 0.5 {
        return None;
    }
    let sigma = (spread * spread - 1.0 / 12.0).sqrt();
    let (first, end) = ((center - 9.0 * sigma).floor().min(0.0), (center + 9.0 * sigma).ceil().max(last));
    if end - first > MOST_STEPS {
        return None;
    }
    let (first, cells) = (first as i64, (end - first) as usize + 1);
    let edges: Vec<f64> = (0..cells as i64 - 1).map(|j| ndtr(((first + j) as f64 + 0.5 - center) / sigma)).collect();
    let mut rng = NumpyRandom::new(1);
    let mut as_far = 1usize;
    let mut drawn = vec![0u64; cells];
    for _ in 0..ROUNDED_SAMPLES {
        drawn.fill(0);
        for _ in x {
            let share = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
            drawn[edges.partition_point(|&edge| edge < share)] += 1;
        }
        // Samples that are the data's own again count, whatever the last bit says.
        if on_steps(&drawn, first).2 >= far * (1.0 - 1e-9) {
            as_far += 1;
        }
    }
    Some((step, as_far as f64 / (ROUNDED_SAMPLES + 1) as f64))
}

pub fn automated(input: &AutomatedInput) -> Result<Value, EngineError> {
    check_limits(input.lsl, input.usl, true)?;
    if !(input.alpha >= 0.001 && input.alpha <= 0.5) {
        return Err(err("Give α between 0.001 and 0.5."));
    }
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(err("The confidence level is between 0 and 1."));
    }
    let all: Vec<Option<f64>> = input.subgroups.iter().flatten().copied().collect();
    let x = sorted_values(&all, 5, MOST_VALUES, err("A capability analysis that chooses its method needs at least five values."))?;
    let study = Study { x: &x, lsl: input.lsl, usl: input.usl };
    let fitter = Fitter::new(&x, "rounded", input.alpha);
    let mut methods = Vec::new();
    let mut chosen: Option<(&str, Candidate, Option<Value>)> = None;
    // The normal's probability plot, and the chosen method's.
    let z = z_of(input.confidence);
    let mut plots = Vec::new();
    let mut rounded = None;
    for id in ORDER {
        let limited = id == "box-cox" && [input.lsl, input.usl].into_iter().flatten().any(|v| v <= 0.0) && x[0] > 0.0;
        if limited {
            methods.push(json!({ "id": id, "left": "limit" }));
            continue;
        }
        match fitter.fit(id) {
            Err(left) => methods.push(json!({ "id": id, "left": left.id() })),
            Ok(candidate) => {
                let mut passes = candidate.p.is_some_and(|(p, _)| p > input.alpha);
                if id == "normal" && !passes {
                    rounded = recorded_in_steps(&x);
                    passes = rounded.is_some_and(|(_, p)| p > input.alpha);
                }
                let result = if id == "normal" { None } else { study.result(id, &candidate, input.confidence) };
                if id != "normal" && result.is_none() {
                    methods.push(json!({ "id": id, "left": "no-fit" }));
                    continue;
                }
                let mut row = summary(id, &candidate);
                row.insert("passes".to_owned(), json!(passes));
                if let Some(result) = &result {
                    for key in ["ppk", "below", "above", "zk"] {
                        row.insert(key.to_owned(), result.get(key).cloned().unwrap_or(Value::Null));
                    }
                } else {
                    let (m, s) = (mean(&x), sd(&x));
                    let sides = sides((input.lsl.map(|l| m - l), input.usl.map(|u| u - m)), s);
                    for (key, from) in [("ppk", "k"), ("below", "below"), ("above", "above"), ("zk", "k")] {
                        row.insert(key.to_owned(), sides[from].clone());
                    }
                }
                methods.push(Value::Object(row));
                if id == "normal" || (passes && chosen.is_none()) {
                    plots.push(json!({ "id": id, "plot": candidate.shape.plot(&x, z) }));
                }
                if passes && chosen.is_none() {
                    chosen = Some((id, candidate, result));
                }
            }
        }
    }
    let nonparametric = study.more("nonparametric", None, input.confidence)?;
    let n = x.len() as f64;
    methods.push(json!({
        "id": "nonparametric", "passes": chosen.is_none(), "ppk": nonparametric["ppk"], "parameters": [], "ad": null, "p": null,
        "below": input.lsl.map(|_| nonparametric["observedBelow"].as_f64().unwrap_or(0.0) / n),
        "above": input.usl.map(|_| nonparametric["observedAbove"].as_f64().unwrap_or(0.0) / n),
    }));
    let steady = stability(input, chosen.as_ref().map(|(id, candidate, _)| (*id, &candidate.shape)))?;
    let (id, kind, value) = match &mut chosen {
        None => ("nonparametric", "nonparametric", nonparametric),
        Some((id, candidate, result)) => match *id {
            "normal" => {
                let single = input.subgroups.iter().all(|g| g.iter().flatten().count() <= 1);
                let analysis = capability_analysis(&CapabilityInput {
                    name: String::new(),
                    subgroups: input.subgroups.clone(),
                    decimals: 0,
                    lsl: input.lsl,
                    usl: input.usl,
                    target: None,
                    method: if single { "average-mr" } else { "pooled" }.to_owned(),
                    unbiased: true,
                    historical: Known { mean: None, sigma: None },
                    tolerance: 6.0,
                    confidence: Some(input.confidence),
                    sides: "two".to_owned(),
                    summary: None::<SummaryInput>,
                })?;
                let bins = bars(&x, input.lsl, input.usl);
                let curve = density_curve(&bins, |v| candidate.shape.density(v), x.len());
                let (below, above) = study.observed();
                let (i, z) = (&analysis.indices, &analysis.z);
                let side = |spread: f64, lower: f64, upper: f64, k: f64, tails: &Tails, bench: f64| {
                    json!({
                        "spread": finite(spread), "lower": finite(lower), "upper": finite(upper), "k": finite(k),
                        "below": finite(tails.below / 1e6), "above": finite(tails.above / 1e6), "bench": finite(bench),
                    })
                };
                let ends = |pair: Option<[f64; 2]>| pair.map(|pair| pair.map(finite));
                let intervals = analysis.intervals.as_ref();
                let value = json!({
                    "n": analysis.n, "subgroups": analysis.subgroups, "individuals": analysis.individuals, "mean": analysis.mean,
                    "sigmaWithin": finite(analysis.sigma.within), "sigmaOverall": finite(analysis.sigma.overall),
                    "within": side(i.cp, i.cpl, i.cpu, i.cpk, &analysis.ppm.within, z.within.bench),
                    "overall": side(i.pp, i.ppl, i.ppu, i.ppk, &analysis.ppm.overall, z.overall.bench),
                    "intervals": {
                        "cp": ends(intervals.and_then(|i| i.cp)), "cpk": ends(intervals.and_then(|i| i.cpk)),
                        "pp": ends(intervals.and_then(|i| i.pp)), "ppk": ends(intervals.and_then(|i| i.ppk)),
                    },
                    "observedBelow": below, "observedAbove": above, "bins": bins, "curve": curve,
                });
                ("normal", "normal", value)
            }
            "box-cox" => ("box-cox", "box-cox", result.take().unwrap_or(Value::Null)),
            "johnson" => ("johnson", "johnson", result.take().unwrap_or(Value::Null)),
            id => (id, "nonnormal", result.take().unwrap_or(Value::Null)),
        },
    };
    Ok(json!({
        "n": x.len(), "missing": all.len() - x.len(), "mean": mean(&x), "sd": sd(&x), "lsl": input.lsl, "usl": input.usl,
        "alpha": input.alpha, "confidence": input.confidence, "stability": steady, "methods": methods, "plots": plots, "shares": shares(x.len()),
        "rounded": rounded.map(|(step, p)| json!({ "step": step, "p": p, "passes": p > input.alpha })), "chosen": id, "kind": kind,
        "result": value,
    }))
}
