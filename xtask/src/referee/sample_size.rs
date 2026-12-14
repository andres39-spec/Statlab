//! Stat › Power and Sample Size › Sample size for estimation and for tolerance intervals: the
//! Show-code Python (SciPy's inverse incomplete beta and gamma functions, the two-sided factor by
//! `quad`, noncentral t in logarithms, the nonparametric scan) against the Rust engine on the
//! reference cases, seeded random settings (every parameter, interval and level; two-sided and
//! one-sided tolerance intervals, solving for sizes or for margins and percentages) and the edges:
//! a tiny proportion, a margin out of reach, and settings both refuse.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::{Referee, Test, Verdict, none, reference, sheet};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("sample size: the reference cases", references),
    ("sample size: 60 seeded random settings", random_settings),
    ("sample size: edges and refusals", edges),
];

/// The settings of a command from the engine's input, as the reference file writes it.
fn settings(command: &str, input: &Value) -> Value {
    if command == "estimation" {
        json!({
            "parameter": input["parameter"],
            "planning": input["planning"],
            "known": input.get("known").cloned().unwrap_or(json!(false)),
            "length": input.get("length").cloned().unwrap_or(json!(1)),
            "margins": input["margins"],
            "sizes": input["sizes"],
            "interval": input["interval"],
            "level": input["level"],
        })
    } else {
        input.clone()
    }
}

/// A margin is a bound less the planning value: it agrees within 1e-12 of the two it is taken from,
/// since where the margin is a small share of the bound (a proportion of 0.5 from 10⁸ values, a
/// margin of 1e-4) a unit in the last place of the bound, which SciPy's incomplete beta function
/// and statlab-core's settle on differently, is 1e-12 of the margin.
fn margins_on_their_bounds(command: &str, input: &Value, found: Vec<super::Difference>) -> Vec<super::Difference> {
    let planning = input["planning"].as_f64().unwrap_or(0.0).abs();
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let margin = d.path.ends_with(".above") || d.path.ends_with(".below");
            !(command == "estimation" && margin && super::within(a, b, 1e-12 * (planning + a.abs())))
        })
        .collect()
}

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, input: &Value, label: &str) -> Result<bool> {
    let id = format!("stat.power.{command}");
    match referee.verdict(&id, &sheet(vec![]), &settings(command, input)).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&margins_on_their_bounds(command, input, found), label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("sample-size.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["label"].as_str().unwrap_or_default();
        if !same(referee, case["command"].as_str().unwrap_or_default(), &case["input"], label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn pick<'a, T>(random: &mut impl Random, items: &'a [T]) -> &'a T {
    &items[((random.next() * items.len() as f64) as usize).min(items.len() - 1)]
}

/// A number with a few significant digits, between `lo` and `hi`.
fn between(random: &mut impl Random, lo: f64, hi: f64) -> f64 {
    let x = lo + (hi - lo) * random.next();
    (x * 1000.0).round() / 1000.0
}

fn random_settings(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261215);
    for i in 0..40 {
        let parameter = ["mean", "proportion", "rate", "stdev", "variance"][i % 5];
        let interval = *pick(&mut random, &["two-sided", "lower", "upper"]);
        let level = *pick(&mut random, &[80.0, 90.0, 95.0, 99.0]);
        let planning = match parameter {
            "proportion" => between(&mut random, 0.02, 0.98),
            "rate" => between(&mut random, 0.1, 20.0),
            _ => between(&mut random, 0.2, 10.0),
        };
        let mut input = json!({ "parameter": parameter, "planning": planning, "interval": interval, "level": level });
        input["known"] = json!(random.next() < 0.5);
        input["length"] = json!(*pick(&mut random, &[1.0, 2.0, 0.5]));
        if i / 5 % 2 == 0 {
            let share = between(&mut random, 0.02, 0.3);
            input["margins"] = json!([planning * share, planning * share / 3.0]);
            input["sizes"] = json!([]);
        } else {
            input["margins"] = json!([]);
            input["sizes"] = json!([2.0 + between(&mut random, 0.0, 50.0).round(), between(&mut random, 60.0, 5000.0).round()]);
        }
        let label = format!("random {i}: estimation {input}");
        if !same(referee, "estimation", &input, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    for i in 0..20 {
        let interval = if i % 2 == 0 { "two-sided" } else { "one-sided" };
        let coverage = *pick(&mut random, &[80.0, 90.0, 95.0, 99.0]);
        let level = *pick(&mut random, &[90.0, 95.0, 99.0]);
        let probability = *pick(&mut random, &[0.01, 0.05, 0.1]);
        let mut input = json!({ "coverage": coverage, "interval": interval, "level": level, "probability": probability });
        if i / 2 % 2 == 0 {
            let gap = 100.0 - coverage;
            input["targets"] = json!([coverage + gap * between(&mut random, 0.2, 0.8)]);
            input["sizes"] = json!([]);
        } else {
            input["targets"] = json!([]);
            input["sizes"] = json!([between(&mut random, 30.0, 300.0).round(), between(&mut random, 300.0, 3000.0).round()]);
        }
        let label = format!("random {i}: tolerance intervals {input}");
        if !same(referee, "tolerance-intervals", &input, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let estimation = |parameter: &str, planning: f64, margins: Value, sizes: Value| json!({ "parameter": parameter, "planning": planning, "margins": margins, "sizes": sizes, "interval": "two-sided", "level": 95 });
    let ok = [
        ("estimation", estimation("proportion", 0.001, json!([0.0005]), json!([]))),
        ("estimation", estimation("proportion", 0.5, json!([]), json!([1, 1e8]))),
        // A billion values: SciPy's betaincinv put the lower bound above the planning value.
        ("estimation", estimation("proportion", 1e-6, json!([]), json!([1e9]))),
        ("estimation", estimation("proportion", 1e-4, json!([]), json!([1e7, 1e9]))),
        ("estimation", estimation("mean", 1.0, json!([1e-5]), json!([]))),
        ("estimation", estimation("variance", 4.0, json!([]), json!([2, 3]))),
        ("estimation", estimation("rate", 1e-3, json!([]), json!([1, 10]))),
        (
            "tolerance-intervals",
            json!({ "coverage": 99.9, "targets": [], "sizes": [2, 10, 20000], "interval": "two-sided", "level": 99, "probability": 0.01 }),
        ),
        (
            "tolerance-intervals",
            json!({ "coverage": 50, "targets": [], "sizes": [3, 50], "interval": "one-sided", "level": 60, "probability": 0.5 }),
        ),
    ];
    for (command, input) in ok {
        let label = format!("{command} {input}");
        if !same(referee, command, &input, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    let refused = [
        ("estimation", estimation("proportion", 1.5, json!([0.1]), json!([]))),
        ("estimation", estimation("mean", 1.0, json!([0.1]), json!([10]))),
        ("estimation", estimation("mean", 1.0, json!([]), json!([]))),
        // A bound at 50% has no margin: refused rather than 0.
        (
            "estimation",
            json!({ "parameter": "proportion", "planning": 0.3, "margins": [], "sizes": [10], "interval": "lower", "level": 50 }),
        ),
        (
            "tolerance-intervals",
            json!({ "coverage": 95, "targets": [94], "sizes": [], "interval": "two-sided", "level": 95, "probability": 0.05 }),
        ),
        (
            "tolerance-intervals",
            json!({ "coverage": 95, "targets": [97], "sizes": [], "interval": "two-sided", "level": 95, "probability": 0.96 }),
        ),
    ];
    for (command, input) in refused {
        let label = format!("{command} {input}");
        if same(referee, command, &input, &label)? {
            return Err(format!("{label}: both engines gave a result"));
        }
    }
    Ok(())
}
