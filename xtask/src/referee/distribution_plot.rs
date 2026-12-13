//! Graph › Distribution plot: the Show-code Python against the Rust engine, for every distribution
//! with its textbook parameters, every way of shading, overlays, edge cases and seeded random
//! settings, agreeing to 12 significant digits or both refusing them (v1's
//! `distributionPlot.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::distribution_catalog::{DistributionId, valid_parameters};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::json::from_serde;
use statlab_data::results::distribution::{DISTRIBUTION_IDS, SHADE_AREAS};
use statlab_data::settings::valid;

use super::{Difference, Referee, Test, check, differences, none, sheet};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("distribution plot: every distribution, alone and with every shading", every_distribution),
    ("distribution plot: overlays of up to four distributions", overlays),
    ("distribution plot: infinite densities, degenerate counts, heavy tails", edges),
    ("distribution plot: 100 seeded random plots", random_plots),
    ("distribution plot: refuses what Python refuses", refusals),
];

/// 2,048 units of the smallest subnormal, 2^−1074, about 1e-320 (see `tolerated`).
const SUBNORMAL: f64 = 2048.0 * f64::from_bits(1);

fn spec(name: &str) -> Option<&'static statlab_core::distribution_catalog::DistributionSpec> {
    DistributionId::parse(name).map(DistributionId::spec)
}

fn numbers_of(value: &Value) -> Vec<f64> {
    value.as_array().map(|items| items.iter().filter_map(Value::as_f64).collect()).unwrap_or_default()
}

/// `result.curves[i].x[j]` or `.y[j]`: the curve, the axis and the point.
fn point(path: &str) -> Option<(usize, char, usize)> {
    let rest = path.strip_prefix("result.curves[")?;
    let (curve, rest) = rest.split_once("].")?;
    let axis = rest.chars().next().filter(|axis| *axis == 'x' || *axis == 'y')?;
    let index = rest[1..].strip_prefix('[')?.strip_suffix(']')?;
    Some((curve.parse().ok()?, axis, index.parse().ok()?))
}

/// The tolerances the comparison allows, each with its reason; everything else agrees within
/// 1e-12.
///
/// Grid points: the 401 points from lo to hi are i·step + lo, as np.linspace makes them; where lo
/// and hi part by an ulp or two between the engines (their inverses do, see `merge_near_cuts`), a
/// point keeps that difference of lo's size, not its own: it agrees within 1e-12 of the larger end
/// rather than of itself. The density there then moves with x: on a wide overlay, with a
/// heavy-tailed t setting lo at −10⁴, a chi-square's density far down its tail, or near 0 where it
/// grows as x^(k/2 − 1), takes the two engines' Δx with it, so it agrees within 1e-12 of itself
/// plus twice what StatLab's own density (statlab-core's distribution catalog) changes by between
/// the two x values.
///
/// Subnormal densities (below 2^−1022, far down a tail of a wide overlay) keep fewer digits than
/// 12, and so do those worked out from a subnormal: the Weibull density is
/// c·z^(c − 1)·exp(−z^c)/scale, whose exp(−z^c) can be a subnormal a few hundred times smaller than
/// the density. A density may also part by 2,048 units of 2^−1074 (about 1e-320), which is within
/// 1e-12 of any density above 1e-308.
///
/// Poisson probabilities: SciPy's are exp(k ln μ − ln Γ(k + 1) − μ), whose terms, near 5,000 at
/// k = 1,000, cancel to a few hundred far down the tail; its gammaln and CPython's lgamma (the
/// Rust's) each round them within an ulp or two, so the two agree within 4ε of the terms' size,
/// about 1e-12 there.
fn tolerated(found: Vec<Difference>, python: &Value, rust: &Value) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            let Some((i, axis, j)) = point(&d.path) else { return true };
            let (curve, other) = (&python["curves"][i], &rust["curves"][i]);
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            if !curve.is_object() || !other.is_object() {
                return true;
            }
            let x = numbers_of(&curve["x"]);
            let parameters = numbers_of(&curve["parameters"]);
            let name = curve["name"].as_str().unwrap_or_default();
            if curve["discrete"].as_bool() == Some(true) {
                if axis != 'y' || name != "poisson" {
                    return true;
                }
                let (k, mu) = (x[j], parameters[0]);
                let terms = k * mu.ln().abs() + (k + 1.0) * (k + 1.0).ln() + mu;
                return !super::within(a, b, a.abs() * (1e-12 + 4.0 * f64::EPSILON * terms));
            }
            if axis == 'x' {
                let ends = x.first().copied().unwrap_or(0.0).abs().max(x.last().copied().unwrap_or(0.0).abs());
                return !super::within(a, b, 1e-12 * ends);
            }
            let Some(spec) = spec(name) else { return true };
            let there_x = other["x"][j].as_f64().unwrap_or(f64::NAN);
            let (Some(here), Some(there)) = (spec.pdf(x[j], &parameters), spec.pdf(there_x, &parameters)) else { return true };
            !super::within(a, b, 1e-12 * a.abs() + SUBNORMAL + 2.0 * (here - there).abs())
        })
        .collect()
}

/// A cut by probability that lands within a few ulps of a point of the 401-point grid. SciPy's
/// inverses (Boost's and Cephes') and statlab-core's can part by an ulp, so one engine adds the cut
/// as a point of its own and the other finds it already there (np.unique): beta(1, 1)'s 95% point
/// is 0.95 in SciPy and 0.9500000000000001, the grid's 380th point, in Rust, and its 50% point 0.5,
/// the grid's 200th, and 0.5000000000000009 (8 ulps, as statlab-core's incomplete beta is not exact
/// at whole shapes). A point within 16 ulps of both a cut and its neighbour that the other engine's
/// grid lacks is dropped, with its density, before the comparison (which still holds the cuts to
/// 12 digits).
fn merge_near_cuts(plot: &Value, other: &Value) -> Value {
    let near = |a: f64, b: f64| (a - b).abs() <= 16.0 * f64::EPSILON * a.abs().max(b.abs());
    let mut merged = plot.clone();
    let Some(cuts) = plot["shade"]["cuts"].as_array().map(|cuts| cuts.iter().filter_map(Value::as_f64).collect::<Vec<_>>()) else {
        return merged;
    };
    let Some(curves) = merged["curves"].as_array_mut() else { return merged };
    for (i, curve) in curves.iter_mut().enumerate() {
        if curve["discrete"].as_bool() == Some(true) || !other["curves"][i].is_object() {
            continue;
        }
        let theirs = numbers_of(&other["curves"][i]["x"]);
        let x = curve["x"].as_array().cloned().unwrap_or_default();
        let y = curve["y"].as_array().cloned().unwrap_or_default();
        let keep: Vec<bool> = (0..x.len())
            .map(|j| {
                let v = x[j].as_f64().unwrap_or(f64::NAN);
                let neighbours = [j.checked_sub(1).map(|k| &x[k]), x.get(j + 1)];
                theirs.contains(&v)
                    || !neighbours.iter().flatten().filter_map(|w| w.as_f64()).any(|w| near(v, w) && cuts.iter().any(|&cut| near(cut, v)))
            })
            .collect();
        curve["x"] = Value::Array(x.into_iter().zip(&keep).filter(|(_, keep)| **keep).map(|(v, _)| v).collect());
        curve["y"] = Value::Array(y.into_iter().zip(&keep).filter(|(_, keep)| **keep).map(|(v, _)| v).collect());
    }
    merged
}

/// What the two engines did: where they disagree beyond the tolerances, or none when both refused.
fn verdict(referee: &mut Referee, settings: &Value) -> Result<Option<Vec<Difference>>> {
    let (python, rust) = referee.both("graph.distribution", &sheet(vec![]), settings)?;
    Ok(match (python, rust) {
        (Err(_), Err(_)) => None,
        (Err(error), Ok(_)) => Some(vec![Difference { path: "error".to_owned(), python: json!(error), rust: json!("a result") }]),
        (Ok(_), Err(error)) => Some(vec![Difference { path: "error".to_owned(), python: json!("a result"), rust: json!(error) }]),
        (Ok(python), Ok(rust)) => {
            let (a, b) = (merge_near_cuts(&python, &rust), merge_near_cuts(&rust, &python));
            Some(tolerated(differences(&a, &b, 12), &a, &b))
        }
    })
}

fn agree(referee: &mut Referee, settings: &Value) -> Result<()> {
    match verdict(referee, settings)? {
        Some(found) => none(&found, &settings.to_string()),
        None => Err(format!("{settings}: both refused")),
    }
}

fn plot(id: &str, values: &[f64], shade: Value) -> Value {
    json!({ "distributions": [{ "id": id, "values": values }], "shade": shade })
}

/// Each distribution with everyday parameters (those of v1's distributionPlot.python.test.ts).
const CASES: [(&str, &[f64]); 13] = [
    ("normal", &[10.0, 0.2]),
    ("lognormal", &[1.0, 0.5, 2.0]),
    ("exponential", &[3.0, 1.0]),
    ("weibull", &[2.0, 100.0, 0.0]),
    ("gamma", &[3.0, 2.0, 0.0]),
    ("beta", &[2.0, 5.0]),
    ("uniform", &[2.0, 6.0]),
    ("t", &[2.0]),
    ("chisquare", &[4.0]),
    ("f", &[5.0, 10.0]),
    ("binomial", &[10.0, 0.3]),
    ("poisson", &[4.0]),
    ("integer", &[1.0, 6.0]),
];

/// The inverse of a distribution's cumulative probability.
fn inv(id: &str, p: f64, values: &[f64]) -> Result<f64> {
    spec(id).and_then(|spec| spec.inv(p, values)).ok_or_else(|| format!("no inverse of {id} at {p}"))
}

/// Every way of shading one distribution: by x about its middle, and by these probabilities.
fn shadings(id: &str, values: &[f64]) -> Result<Vec<Value>> {
    let (q1, q2, q3) = (inv(id, 0.2, values)?, inv(id, 0.5, values)?, inv(id, 0.9, values)?);
    let mut out = Vec::new();
    for area in SHADE_AREAS {
        let two = *area == "both" || *area == "middle";
        let at = if two { json!([q1, q3 + if q3 == q1 { 1.0 } else { 0.0 }]) } else { json!([q2]) };
        out.push(json!({ "by": "x", "area": area, "values": at }));
        for p in [0.05, 0.5, 0.9] {
            out.push(json!({ "by": "probability", "area": area, "values": [p] }));
        }
    }
    Ok(out)
}

/// The plot is one the dialog makes.
fn valid_plot(settings: &Value) -> Result<()> {
    check(valid("graph.distribution", &from_serde(settings)), || format!("{settings} is not a valid plot"))
}

fn every_distribution(referee: &mut Referee) -> Result<()> {
    let mut ids: Vec<&str> = CASES.iter().map(|(id, _)| *id).collect();
    ids.sort_unstable();
    let mut all: Vec<&str> = DISTRIBUTION_IDS.to_vec();
    all.sort_unstable();
    check(ids == all, || "the cases are not every distribution".to_owned())?;
    for (id, values) in CASES {
        agree(referee, &plot(id, values, Value::Null))?;
        for shade in shadings(id, values)? {
            let settings = plot(id, values, shade);
            valid_plot(&settings)?;
            agree(referee, &settings)?;
        }
    }
    Ok(())
}

fn overlays(referee: &mut Referee) -> Result<()> {
    let overlays = [
        json!([{ "id": "poisson", "values": [4] }, { "id": "normal", "values": [4, 2] }]),
        json!([{ "id": "binomial", "values": [20, 0.5] }, { "id": "normal", "values": [10, 5f64.sqrt()] }, { "id": "t", "values": [3] }]),
        json!([
            { "id": "beta", "values": [1, 0.5] },
            { "id": "uniform", "values": [0, 1] },
            { "id": "gamma", "values": [0.5, 1, 0] },
            { "id": "integer", "values": [-2, 3] },
        ]),
        json!([
            { "id": "chisquare", "values": [3] },
            { "id": "f", "values": [3, 30] },
            { "id": "exponential", "values": [1, 0] },
            { "id": "weibull", "values": [0.7, 2, 1] },
        ]),
    ];
    for distributions in overlays {
        agree(referee, &json!({ "distributions": distributions, "shade": null }))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let edges: [(&str, &[f64]); 31] = [
        ("gamma", &[0.5, 1.0, 0.0]),
        ("gamma", &[1.0, 2.0, -3.0]),
        ("weibull", &[0.5, 1.0, 0.0]),
        ("weibull", &[1.0, 3.0, 2.0]),
        ("weibull", &[8.0, 1.0, 0.0]),
        ("chisquare", &[1.0]),
        ("chisquare", &[2.0]),
        ("f", &[1.0, 1.0]),
        ("f", &[2.0, 5.0]),
        ("f", &[4.0, 4.0]),
        ("beta", &[0.5, 0.5]),
        ("beta", &[1.0, 1.0]),
        ("beta", &[1.0, 3.0]),
        ("beta", &[30.0, 0.7]),
        ("t", &[1.0]),
        ("t", &[0.8]),
        ("t", &[100.0]),
        ("lognormal", &[0.0, 2.0, 0.0]),
        ("lognormal", &[-3.0, 0.1, -1.0]),
        ("exponential", &[1e-3, 5.0]),
        ("normal", &[-1e6, 1e3]),
        ("uniform", &[-1.0, 1.0]),
        ("binomial", &[0.0, 0.5]),
        ("binomial", &[1.0, 0.5]),
        ("binomial", &[10.0, 0.0]),
        ("binomial", &[10.0, 1.0]),
        ("binomial", &[1000.0, 0.01]),
        ("poisson", &[0.01]),
        ("poisson", &[500.0]),
        ("integer", &[5.0, 5.0]),
        ("integer", &[-1000.0, 5000.0]),
    ];
    for (id, values) in edges {
        check(spec(id).is_some_and(|spec| valid_parameters(spec, values)), || format!("{id} {values:?} are not valid parameters"))?;
        agree(referee, &plot(id, values, Value::Null))?;
        for shade in shadings(id, values)? {
            agree(referee, &plot(id, values, shade))?;
        }
    }
    Ok(())
}

/// A value from lo to hi, on a log scale when asked.
fn between(random: &mut SeededRandom, lo: f64, hi: f64, log: bool) -> f64 {
    if log { (lo.ln() + random.next() * (hi.ln() - lo.ln())).exp() } else { lo + random.next() * (hi - lo) }
}

fn whole(random: &mut SeededRandom, lo: f64, hi: f64) -> f64 {
    between(random, lo, hi + 1.0, false).floor()
}

/// Parameters of everyday size for each distribution, where SciPy's special functions and the
/// Rust's both keep 12 digits.
fn random_parameters(random: &mut SeededRandom, id: &str) -> Vec<f64> {
    let r = random;
    match id {
        "normal" => vec![between(r, -100.0, 100.0, false), between(r, 0.01, 50.0, true)],
        "lognormal" => vec![between(r, -3.0, 3.0, false), between(r, 0.05, 2.0, true), between(r, -5.0, 5.0, false)],
        "exponential" => vec![between(r, 0.01, 100.0, true), between(r, -5.0, 5.0, false)],
        "weibull" => vec![between(r, 0.3, 10.0, true), between(r, 0.1, 100.0, true), between(r, -5.0, 5.0, false)],
        "gamma" => vec![between(r, 0.3, 50.0, true), between(r, 0.1, 10.0, true), between(r, -5.0, 5.0, false)],
        "beta" => vec![between(r, 0.3, 30.0, true), between(r, 0.3, 30.0, true)],
        "uniform" => {
            let lower = between(r, -50.0, 50.0, false);
            vec![lower, lower + between(r, 0.01, 100.0, true)]
        }
        "t" => vec![between(r, 0.5, 200.0, true)],
        "chisquare" => vec![between(r, 0.5, 100.0, true)],
        "f" => vec![between(r, 0.5, 60.0, true), between(r, 0.5, 60.0, true)],
        "binomial" => {
            let n = whole(r, 0.0, 200.0);
            let p = if r.next() < 0.1 { whole(r, 0.0, 1.0) } else { between(r, 0.01, 0.99, false) };
            vec![n, p]
        }
        "poisson" => vec![between(r, 0.05, 200.0, true)],
        _ => {
            let minimum = whole(r, -50.0, 50.0);
            vec![minimum, minimum + whole(r, 0.0, 100.0)]
        }
    }
}

fn random_settings(random: &mut SeededRandom) -> Result<Value> {
    let count = if random.next() < 0.6 { 1 } else { whole(random, 2.0, 4.0) as usize };
    let distributions: Vec<(&str, Vec<f64>)> = (0..count)
        .map(|_| {
            let id = DISTRIBUTION_IDS[whole(random, 0.0, (DISTRIBUTION_IDS.len() - 1) as f64) as usize];
            (id, random_parameters(random, id))
        })
        .collect();
    let list: Vec<Value> = distributions.iter().map(|(id, values)| json!({ "id": id, "values": values })).collect();
    if count > 1 || random.next() < 0.3 {
        return Ok(json!({ "distributions": list, "shade": null }));
    }
    let (id, values) = &distributions[0];
    let area = SHADE_AREAS[whole(random, 0.0, (SHADE_AREAS.len() - 1) as f64) as usize];
    if random.next() < 0.5 {
        let p = between(random, 0.001, 0.999, false);
        return Ok(json!({ "distributions": list, "shade": { "by": "probability", "area": area, "values": [p] } }));
    }
    let (pa, pb) = (between(random, 0.01, 0.5, false), between(random, 0.5, 0.99, false));
    let (a, b) = (inv(id, pa, values)?, inv(id, pb, values)?);
    let two = area == "both" || area == "middle";
    let at = if two { json!([a, b + if b == a { 1.0 } else { 0.0 }]) } else { json!([a]) };
    Ok(json!({ "distributions": list, "shade": { "by": "x", "area": area, "values": at } }))
}

fn random_plots(referee: &mut Referee) -> Result<()> {
    let seed = std::env::var("SEED").ok().and_then(|seed| seed.parse().ok()).unwrap_or(20261207);
    let plots = std::env::var("PLOTS").ok().and_then(|plots| plots.parse().ok()).unwrap_or(100);
    let mut random = create_random(seed);
    // Both refuse an overlay where a beta's first shape is below 1 and another distribution reaches
    // below 0 (see `refusals`); that should stay rare among these.
    let mut refused = 0;
    for i in 0..plots {
        let settings = random_settings(&mut random)?;
        valid_plot(&settings)?;
        match verdict(referee, &settings)? {
            None => refused += 1,
            Some(found) => none(&found, &format!("random plot {i}: {settings}"))?,
        }
    }
    check(refused < plots / 10, || format!("{refused} refused"))
}

fn refusals(referee: &mut Referee) -> Result<()> {
    // An empty list (min() of nothing), an unknown name, too few parameters, and a beta density
    // with its first shape below 1 at the subnormal point beside 0 that an overlay below 0 adds
    // (Boost's overflow error, see density_raises in distribution_plot.rs).
    for settings in [
        json!({ "distributions": [], "shade": null }),
        json!({ "distributions": [{ "id": "cauchy", "values": [0, 1] }], "shade": null }),
        json!({ "distributions": [{ "id": "normal", "values": [0] }], "shade": null }),
        json!({ "distributions": [{ "id": "beta", "values": [0.5, 2] }, { "id": "normal", "values": [0, 1] }], "shade": null }),
    ] {
        let outcome = referee.both("graph.distribution", &sheet(vec![]), &settings)?;
        check(matches!(outcome, (Err(_), Err(_))), || format!("{settings}: not both refused"))?;
    }
    Ok(())
}
